use futures_util::StreamExt;
use nova_core::*;
use zbus::{Connection, Proxy};
pub async fn watch(send: SendEvent) -> anyhow::Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(
        &c,
        "com.feralinteractive.GameMode",
        "/com/feralinteractive/GameMode",
        "com.feralinteractive.GameMode",
    )
    .await?;
    let mut stream = p.receive_property_changed::<i32>("ClientCount").await;
    while let Some(v) = stream.next().await {
        send(Event::GameMode(v.get().await? > 0))
    }
    Ok(())
}
pub fn available() -> bool {
    std::path::Path::new("/usr/bin/gamemoded").exists()
}
struct WindowObserver(SendEvent);
#[zbus::interface(name = "org.novaisland.Panel")]
impl WindowObserver {
    fn window_state(&self, fullscreen: bool, steam: bool) {
        (self.0)(Event::Window(fullscreen, steam))
    }
}
pub async fn windows(send: SendEvent) -> anyhow::Result<()> {
    let _connection = zbus::connection::Builder::session()?
        .name("org.novaisland.Panel")?
        .serve_at("/Panel", WindowObserver(send))?
        .build()
        .await?;
    std::future::pending().await
}
