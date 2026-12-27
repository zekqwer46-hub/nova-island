use anyhow::Result;
use futures_util::StreamExt;
use nova_core::*;
use nova_network::rate;
use std::{fs, time::Instant};
use zbus::{Connection, Proxy};
fn read(p: &str) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
fn num(p: &str) -> Option<f64> {
    read(p).trim().parse().ok()
}
fn dirs(p: &str) -> impl Iterator<Item = String> {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path().display().to_string())
}
type Counters = (Instant, u64, u64, Option<u64>, Option<u64>);
#[derive(Default)]
pub struct Monitor {
    last: Option<Counters>,
}
impl Monitor {
    pub fn sample(&mut self) -> Stats {
        let mut s = Stats::default();
        let cpu: Vec<u64> = read("/proc/stat")
            .lines()
            .next()
            .unwrap_or("")
            .split_whitespace()
            .skip(1)
            .take(8)
            .filter_map(|s| s.parse().ok())
            .collect();
        let mem = read("/proc/meminfo");
        let val = |name: &str| {
            mem.lines()
                .find(|l| l.starts_with(name))?
                .split_whitespace()
                .nth(1)?
                .parse::<f64>()
                .ok()
        };
        s.ram = val("MemAvailable:")
            .zip(val("MemTotal:"))
            .map(|(a, t)| 100. - 100. * a / t);
        let net = nova_network::received();
        let disk = read("/proc/diskstats")
            .lines()
            .filter_map(|l| {
                let f: Vec<_> = l.split_whitespace().collect();
                let name = *f.get(2)?;
                if !std::path::Path::new(&format!("/sys/block/{name}/device")).exists() {
                    return None;
                }
                Some((f.get(5)?.parse::<u64>().ok()? + f.get(9)?.parse::<u64>().ok()?) * 512)
            })
            .reduce(u64::saturating_add);
        if cpu.len() >= 5 {
            let total = cpu.iter().sum::<u64>();
            let idle = cpu[3] + cpu[4];
            if let Some((t, a, b, n, d)) =
                self.last.replace((Instant::now(), total, idle, net, disk))
            {
                let dt = t.elapsed().as_secs_f64();
                if total > a {
                    s.cpu = Some(
                        (100. - 100. * idle.saturating_sub(b) as f64 / (total - a) as f64)
                            .clamp(0., 100.),
                    )
                }
                s.net = rate(net, n, dt);
                s.disk = rate(disk, d, dt);
            }
        }
        for p in dirs("/sys/class/hwmon") {
            let v = num(&format!("{p}/temp1_input")).map(|x| x / 1000.);
            match read(&format!("{p}/name")).trim() {
                "coretemp" | "k10temp" | "zenpower" => s.temp = v,
                "amdgpu" | "nouveau" | "i915" | "xe" => s.gpu_temp = v,
                _ => (),
            }
        }
        s.gpu = dirs("/sys/class/drm").find_map(|p| num(&format!("{p}/device/gpu_busy_percent")));
        for p in dirs("/sys/class/power_supply") {
            if read(&format!("{p}/type")).trim() == "Battery" {
                s.battery = num(&format!("{p}/capacity"));
                if read(&format!("{p}/status")).trim() == "Discharging" {
                    s.minutes = num(&format!("{p}/energy_now"))
                        .zip(num(&format!("{p}/power_now")))
                        .filter(|(_, w)| *w > 0.)
                        .map(|(e, w)| (60. * e / w) as u64)
                }
                break;
            }
        }
        s
    }
}
pub async fn brightness(step: i32) -> Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(
        &c,
        "org.kde.org_kde_powerdevil",
        "/org/kde/Solid/PowerManagement/Actions/BrightnessControl",
        "org.kde.Solid.PowerManagement.Actions.BrightnessControl",
    )
    .await?;
    let max: i32 = p.call("brightnessMax", &()).await?;
    let now: i32 = p.call("brightness", &()).await?;
    if max > 0 {
        p.call_method(
            "setBrightness",
            &((now + step * (max / 20).max(1)).clamp(1, max),),
        )
        .await?;
    }
    Ok(())
}
pub async fn lock(send: SendEvent) -> Result<()> {
    let c = Connection::session().await?;
    let p = Proxy::new(
        &c,
        "org.freedesktop.ScreenSaver",
        "/ScreenSaver",
        "org.freedesktop.ScreenSaver",
    )
    .await?;
    let mut changes = p.receive_signal("ActiveChanged").await?;
    send(Event::Lock(p.call("GetActive", &()).await?));
    while let Some(m) = changes.next().await {
        send(Event::Lock(m.body().deserialize()?))
    }
    Ok(())
}
