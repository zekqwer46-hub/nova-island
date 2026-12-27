use anyhow::Result;
use futures_util::StreamExt;
use nova_core::*;
use std::{collections::HashMap, time::Duration};
use zbus::{
    Connection, MatchRule, MessageStream, Proxy,
    zvariant::{OwnedObjectPath, OwnedValue},
};
const PATH: &str = "/org/mpris/MediaPlayer2";
const IF: &str = "org.mpris.MediaPlayer2.Player";
type Map = HashMap<String, OwnedValue>;
fn field<T: TryFrom<OwnedValue>>(m: &Map, k: &str) -> Option<T> {
    m.get(k)?.try_clone().ok()?.try_into().ok()
}
async fn track(c: &Connection, n: &str) -> Result<Track> {
    let p = Proxy::new(c, n, PATH, IF).await?;
    let m: Map = p.get_property("Metadata").await?;
    let playing = p.get_property::<String>("PlaybackStatus").await? == "Playing";
    Ok(Track {
        player: n.into(),
        playing,
        title: field(&m, "xesam:title").unwrap_or_default(),
        artist: field::<Vec<String>>(&m, "xesam:artist")
            .unwrap_or_default()
            .join(", "),
        art: field(&m, "mpris:artUrl").unwrap_or_default(),
        pos: p.get_property("Position").await.unwrap_or_default(),
        len: field(&m, "mpris:length").unwrap_or_default(),
        seek: p.get_property("CanSeek").await.unwrap_or_default(),
    })
}
async fn current(c: &Connection) -> Result<Track> {
    let p = zbus::fdo::DBusProxy::new(c).await?;
    let mut best = Track::default();
    for n in p
        .list_names()
        .await?
        .iter()
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
    {
        if let Ok(Ok(t)) = tokio::time::timeout(Duration::from_secs(2), track(c, n.as_str())).await
            && !t.title.is_empty()
        {
            best = t;
            if best.playing {
                break;
            }
        }
    }
    Ok(best)
}
pub async fn watch(send: SendEvent) -> Result<()> {
    let c = Connection::session().await?;
    let mut changes = MessageStream::for_match_rule(
        MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .path(PATH)?
            .build(),
        &c,
        Some(64),
    )
    .await?;
    let mut owners = MessageStream::for_match_rule(
        MatchRule::builder()
            .interface("org.freedesktop.DBus")?
            .member("NameOwnerChanged")?
            .arg0ns("org.mpris.MediaPlayer2")?
            .build(),
        &c,
        None,
    )
    .await?;
    loop {
        send(Event::Media(current(&c).await?));
        tokio::select! {Some(_)=changes.next()=>(),Some(_)=owners.next()=>(),else=>break}
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Ok(())
}
pub async fn control(n: String, op: String, fraction: f64) -> Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(&c, n, PATH, IF).await?;
    if op == "Seek" {
        let m: Map = p.get_property("Metadata").await?;
        if let (Some(id), Some(len)) = (
            field::<OwnedObjectPath>(&m, "mpris:trackid"),
            field::<i64>(&m, "mpris:length"),
        ) {
            p.call_method(
                "SetPosition",
                &(id, (len as f64 * fraction.clamp(0., 1.)) as i64),
            )
            .await?;
        }
    } else if matches!(op.as_str(), "Previous" | "Next" | "PlayPause") {
        p.call_method(op.as_str(), &()).await?;
    }
    Ok(())
}
