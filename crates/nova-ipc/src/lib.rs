use anyhow::{Result, ensure};
use nova_core::*;
use std::{
    env, fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::PathBuf,
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    time::timeout,
};
pub fn path() -> Result<PathBuf> {
    let dir = PathBuf::from(env::var("XDG_RUNTIME_DIR")?);
    let m = dir.metadata()?;
    ensure!(
        m.uid() == unsafe { libc::geteuid() } && m.mode() & 0o077 == 0,
        "unsafe runtime dir"
    );
    Ok(dir.join("nova-island.sock"))
}
pub fn validate(r: &Request) -> Result<()> {
    match r {
        Request::Timer { seconds, label } => ensure!(
            (1..=604800).contains(seconds) && label.len() <= 128,
            "timer bounds"
        ),
        Request::Activity {
            id,
            label,
            progress,
            ..
        }
        | Request::Download {
            id,
            label,
            progress,
            ..
        } => ensure!(
            !id.is_empty() && id.len() <= 96 && label.len() <= 512 && progress.unwrap_or(0) <= 100,
            "activity bounds"
        ),
        Request::Game { fps: Some(f), .. } => ensure!((0.0..=10000.).contains(f), "fps bounds"),
        _ => (),
    }
    Ok(())
}
pub async fn listen() -> Result<UnixListener> {
    let p = path()?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.with_extension("lock"))?;
    lock.try_lock()?;
    std::mem::forget(lock);
    if p.exists() {
        fs::remove_file(&p)?
    }
    let l = UnixListener::bind(&p)?;
    fs::set_permissions(p, fs::Permissions::from_mode(0o600))?;
    Ok(l)
}
pub async fn serve(
    l: UnixListener,
    send: SendEvent,
    state: std::sync::Arc<std::sync::Mutex<String>>,
) {
    while let Ok((mut s, _)) = l.accept().await {
        if s.peer_cred().map(|c| c.uid()).ok() != Some(unsafe { libc::geteuid() }) {
            continue;
        }
        let _ = timeout(Duration::from_secs(2), async {
            let mut line = String::new();
            BufReader::new((&mut s).take(8193))
                .read_line(&mut line)
                .await?;
            let response = match serde_json::from_str::<Request>(&line) {
                Ok(r) if line.len() <= 8192 && validate(&r).is_ok() => {
                    if matches!(r, Request::Status {}) {
                        state.lock().unwrap().clone()
                    } else {
                        send(Event::Input(r));
                        "ok".into()
                    }
                }
                _ => "invalid".into(),
            };
            s.write_all(response.as_bytes()).await
        })
        .await;
    }
}
pub async fn client(r: Request) -> Result<String> {
    validate(&r)?;
    let mut s = UnixStream::connect(path()?).await?;
    s.write_all(format!("{}\n", serde_json::to_string(&r)?).as_bytes())
        .await?;
    let mut result = String::new();
    s.read_to_string(&mut result).await?;
    Ok(result)
}
#[test]
fn input() {
    assert!(
        validate(&Request::Timer {
            seconds: 0,
            label: "".into()
        })
        .is_err()
    );
    assert!(serde_json::from_str::<Request>(r#"{"type":"quit","bad":1}"#).is_err())
}
