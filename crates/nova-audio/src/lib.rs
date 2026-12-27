use anyhow::{Result, ensure};
use std::time::Duration;
use tokio::process::Command;
async fn run(app: &str, args: &[&str]) -> Result<String> {
    let r = tokio::time::timeout(
        Duration::from_secs(5),
        Command::new(app)
            .args(args)
            .env("LC_ALL", "C")
            .kill_on_drop(true)
            .output(),
    )
    .await??;
    ensure!(
        r.status.success(),
        "{app}: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    Ok(String::from_utf8_lossy(&r.stdout).into())
}
pub async fn sinks() -> Result<Vec<(u32, String)>> {
    let s = run("wpctl", &["status"]).await?;
    Ok(s.split_once("Sinks:")
        .map(|(_, a)| a)
        .unwrap_or_default()
        .split("Sources:")
        .next()
        .unwrap_or_default()
        .lines()
        .filter_map(|s| {
            let (n, name) = s
                .trim_start_matches(|c: char| !c.is_ascii_digit())
                .split_once(". ")?;
            Some((n.parse().ok()?, name.trim().into()))
        })
        .collect())
}
pub async fn control(op: &str, id: u32) -> Result<()> {
    match op {
        "vol+" | "vol-" => {
            run(
                "wpctl",
                &[
                    "set-volume",
                    "-l",
                    "1",
                    "@DEFAULT_AUDIO_SINK@",
                    if op == "vol+" { "5%+" } else { "5%-" },
                ],
            )
            .await?
        }
        "mic" | "mute" => {
            run(
                "wpctl",
                &[
                    "set-mute",
                    if op == "mic" {
                        "@DEFAULT_AUDIO_SOURCE@"
                    } else {
                        "@DEFAULT_AUDIO_SINK@"
                    },
                    "toggle",
                ],
            )
            .await?
        }
        "sink" => run("wpctl", &["set-default", &id.to_string()]).await?,
        "wifi" => {
            let s = run("nmcli", &["radio", "wifi"]).await?;
            run(
                "nmcli",
                &[
                    "radio",
                    "wifi",
                    if s.trim() == "enabled" { "off" } else { "on" },
                ],
            )
            .await?
        }
        "bt" => {
            let s = run("bluetoothctl", &["show"]).await?;
            ensure!(s.contains("Powered:"), "No Bluetooth adapter");
            run(
                "bluetoothctl",
                &[
                    "power",
                    if s.contains("Powered: yes") {
                        "off"
                    } else {
                        "on"
                    },
                ],
            )
            .await?
        }
        "balanced" | "power-saver" | "performance" => run("powerprofilesctl", &["set", op]).await?,
        _ => return Ok(()),
    };
    Ok(())
}
