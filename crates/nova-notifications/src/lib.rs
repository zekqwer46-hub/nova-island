use anyhow::Result;
use futures_util::StreamExt;
use nova_core::*;
use zbus::{Connection, MatchRule, MessageStream, Proxy};
const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const IF: &str = "org.kde.NotificationManager";
type Payload = (
    u32,
    String,
    u32,
    String,
    String,
    String,
    Vec<String>,
    std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
    i32,
);
pub async fn watch(send: SendEvent, private: bool) -> Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(&c, SERVICE, PATH, IF).await?;
    let mut messages = MessageStream::for_match_rule(
        MatchRule::builder()
            .msg_type(zbus::message::Type::MethodCall)
            .interface("org.kde.NotificationWatcher")?
            .path("/NotificationWatcher")?
            .build(),
        &c,
        None,
    )
    .await?;
    let db = zbus::fdo::DBusProxy::new(&c).await?;
    let mut owners = db
        .receive_name_owner_changed_with_args(&[(0, SERVICE)])
        .await?;
    p.call_method("RegisterWatcher", &()).await?;
    loop {
        tokio::select! {
        Some(ch)=owners.next()=>{if ch.args()?.new_owner().is_some(){p.call_method("RegisterWatcher",&()).await?;}},
        Some(m)=messages.next()=>{let m=m?;let h=m.header();if h.sender()!=Some(&db.get_name_owner(SERVICE.try_into()?).await?.into()){continue}
        match h.member().map(|n|n.as_str()){
        Some("Notify")=>{let (id,app,_,icon,title,body,a,_,_):Payload=m.body().deserialize()?;
        let actions=a.as_chunks::<2>().0.iter().filter(|v|!v[1].is_empty()).take(3).map(|v|(v[0].clone(),v[1].clone())).collect();
        send(Event::Notification(Notice{id,app,icon,title:if private{String::new()}else{title},body:if private{String::new()}else{body},actions:if private{vec![]}else{actions}}))},
        Some("CloseNotification")=>send(Event::Close(m.body().deserialize()?)),_=>continue}
        if !h.primary().flags().contains(zbus::message::Flags::NoReplyExpected){c.reply(&h,&()).await?;}
        },else=>break}
    }
    Ok(())
}
pub async fn action(id: u32, key: String) -> Result<()> {
    let c = Connection::session().await?;
    Proxy::new(&c, SERVICE, PATH, IF)
        .await?
        .call_method("InvokeAction", &(id, key))
        .await?;
    Ok(())
}
pub async fn inhibit(send: SendEvent, mut toggle: tokio::sync::mpsc::Receiver<()>) -> Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(&c, SERVICE, PATH, SERVICE).await?;
    let mut cookie = None;
    while toggle.recv().await.is_some() {
        if let Some(id) = cookie.take() {
            p.call_method("UnInhibit", &(id,)).await?;
        } else {
            cookie = Some(
                p.call::<_, _, u32>(
                    "Inhibit",
                    &(
                        "nova-island",
                        "Focus",
                        std::collections::HashMap::<String, zbus::zvariant::OwnedValue>::new(),
                    ),
                )
                .await?,
            )
        }
        send(Event::Inhibited(cookie.is_some()))
    }
    Ok(())
}
