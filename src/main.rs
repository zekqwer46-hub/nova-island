use anyhow::Result;
use nova_animation::Spring;
use nova_core::*;
use nova_renderer::format_time;
use nova_settings::Settings;
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char},
    io::{Read, Write},
    os::fd::AsRawFd,
    os::unix::net::UnixStream,
    sync::{Arc, Mutex, mpsc},
    time::Instant,
};
use tokio::task::JoinHandle;
unsafe extern "C" {
    fn ui_run(app: *mut std::ffi::c_void, fd: i32) -> i32;
}
#[unsafe(no_mangle)]
unsafe extern "C" fn spring(s: *mut Spring, target: f64, dt: f64) -> bool {
    unsafe { (*s).tick(target, dt) }
}
fn now() -> f64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 / 1e9
}
struct Timer {
    name: String,
    start: f64,
    seconds: u32,
    paused: Option<f64>,
}
impl Timer {
    fn elapsed(&self) -> f64 {
        self.paused.unwrap_or_else(now) - self.start
    }
    fn view(&self) -> Value {
        let e = self.elapsed();
        let d = self.seconds as f64;
        json!({"name":self.name,"time":format_time(if d>0.{(d-e).ceil()}else{e}as u64),"progress":if d>0.{e/d}else{e%60./60.},"paused":self.paused.is_some()})
    }
}
type Shared = Arc<Mutex<String>>;
struct App {
    config: Settings,
    rx: mpsc::Receiver<Event>,
    send: SendEvent,
    reader: UnixStream,
    out: CString,
    status: Shared,
    open: bool,
    settings: bool,
    quit: bool,
    locked: bool,
    tab: i32,
    timers: Vec<Timer>,
    agents: nova_ai::Tasks,
    downloads: nova_ai::Tasks,
    track: Track,
    updated: Instant,
    notice: Option<(Notice, f64)>,
    stats: Vec<Stats>,
    sample_at: f64,
    monitor: nova_system::Monitor,
    game: bool,
    gamemode: bool,
    steam: bool,
    fullscreen: bool,
    full: bool,
    fps: Option<f32>,
    sinks: Vec<(u32, String)>,
    dnd: bool,
    toggle: tokio::sync::mpsc::Sender<()>,
    jobs: Vec<JoinHandle<()>>,
}
fn task(send: SendEvent, f: impl Future<Output = Result<()>> + Send + 'static) -> JoinHandle<()> {
    tokio::spawn(async move {
        if let Err(e) = f.await {
            eprintln!("NOVA: {e}");
            send(Event::Error(e.to_string()))
        }
    })
}
impl App {
    fn subscribe(&mut self) {
        for j in self.jobs.drain(..) {
            j.abort()
        }
        let s = self.send.clone();
        if self.config.music {
            self.jobs
                .push(task(s.clone(), nova_media::watch(s.clone())))
        }
        if self.config.notifications {
            self.jobs.push(task(
                s.clone(),
                nova_notifications::watch(s.clone(), self.config.private),
            ))
        }
        if self.config.gaming && nova_gaming::available() {
            self.jobs.push(task(s.clone(), nova_gaming::watch(s)))
        }
    }
    fn message(&mut self, t: String) {
        if !self.locked {
            self.notice = Some((
                Notice {
                    app: "NOVA".into(),
                    title: t,
                    ..Default::default()
                },
                now() + 5.,
            ));
        }
    }
    fn add(&mut self, seconds: u32, name: String) {
        if self.config.timers && self.timers.len() < 32 {
            self.timers.push(Timer {
                name,
                start: now(),
                seconds,
                paused: None,
            });
        }
    }
    fn handle(&mut self, e: Event) {
        match e {
            Event::Lock(l) => {
                self.locked = l;
                if l {
                    self.notice = None;
                    self.open = false
                }
            }
            Event::Input(r) => match r {
                Request::Toggle {} => self.open = !self.open,
                Request::Quit {} => self.quit = true,
                Request::Status {} => (),
                Request::Settings {} => self.settings = true,
                Request::Timer { seconds, label } => self.add(seconds, label),
                Request::Activity {
                    id,
                    label,
                    progress,
                    done,
                } if self.config.agents => {
                    if done {
                        self.message(format!("✓ {label}"))
                    }
                    self.agents.update(id, label, progress, done, None, None)
                }
                Request::Download {
                    id,
                    label,
                    progress,
                    done,
                    bytes_sec,
                    eta,
                } if self.config.downloads => {
                    if done {
                        self.message(format!("✓ {label}"))
                    }
                    self.downloads
                        .update(id, label, progress, done, bytes_sec, eta)
                }
                Request::Game {
                    active,
                    fps,
                    fullscreen,
                } if self.config.gaming => {
                    self.game = active;
                    self.full = fullscreen.unwrap_or(false);
                    self.fps = fps
                }
                _ => (),
            },
            Event::Window(f, g) => {
                self.fullscreen = f;
                self.steam = g
            }
            Event::GameMode(b) => self.gamemode = b,
            Event::Audio(a) => self.sinks = a,
            Event::Media(t) => {
                self.track = t;
                self.updated = Instant::now()
            }
            Event::Error(s) => self.message(s),
            Event::Notification(n) if !self.locked && !self.dnd && self.config.notifications => {
                self.notice = Some((n, now() + 6.))
            }
            Event::Close(i) if self.notice.as_ref().is_some_and(|(n, _)| n.id == i) => {
                self.notice = None
            }
            Event::Inhibited(b) => self.dnd = b,
            Event::Sample(v) => {
                if self.stats.len() >= 48 {
                    self.stats.remove(0);
                }
                self.stats.push(v)
            }
            _ => (),
        }
    }
    fn command(&mut self, cmd: &str, v: f64) {
        let idx = v as usize;
        let s = self.send.clone();
        match cmd {
            "toggle" => self.open = !self.open,
            "settings" => self.settings = true,
            "quit" => self.quit = true,
            "tab" => {
                self.tab = v as i32;
                if self.tab == 2 {
                    self.stats.clear();
                    self.sample_at = 0.;
                    self.monitor = Default::default();
                }
                if self.tab == 3 && self.config.audio {
                    let out = s.clone();
                    task(s, async move {
                        out(Event::Audio(nova_audio::sinks().await?));
                        Ok(())
                    });
                }
            }
            "timer" => self.add(
                v as u32,
                match idx {
                    0 => {
                        if self.config.lang == "ru" {
                            "Секундомер"
                        } else {
                            "Stopwatch"
                        }
                    }
                    1500 => "Pomodoro",
                    _ => {
                        if self.config.lang == "ru" {
                            "Таймер"
                        } else {
                            "Timer"
                        }
                    }
                }
                .into(),
            ),
            "cancel" if idx < self.timers.len() => {
                self.timers.remove(idx);
            }
            "pause" => {
                if let Some(t) = self.timers.get_mut(idx) {
                    if let Some(p) = t.paused.take() {
                        t.start += now() - p
                    } else {
                        t.paused = Some(now())
                    }
                }
            }
            "dnd" => {
                let _ = self.toggle.try_send(());
            }
            "bright" => {
                task(s, nova_system::brightness(v as i32));
            }
            "Previous" | "Next" | "PlayPause" | "Seek" => {
                task(
                    s,
                    nova_media::control(self.track.player.clone(), cmd.into(), v),
                );
            }
            "action" => {
                if let Some((n, _)) = self.notice.take()
                    && let Some((key, _)) = n.actions.get(idx)
                {
                    task(s, nova_notifications::action(n.id, key.clone()));
                }
            }
            "close" => self.notice = None,
            "vol+" | "vol-" | "mic" | "mute" | "sink" | "bt" | "wifi" | "balanced"
            | "power-saver" | "performance" => {
                let op = cmd.to_string();
                task(s, async move { nova_audio::control(&op, idx as u32).await });
            }
            _ if cmd.starts_with('{') => match Settings::parse(cmd)
                .and_then(|c| c.save().map_err(|e| e.to_string()).map(|_| c))
            {
                Ok(c) => {
                    self.config = c;
                    self.tab = 0;
                    if !self.config.timers {
                        self.timers.clear()
                    }
                    if !self.config.agents {
                        self.agents = Default::default()
                    }
                    if !self.config.downloads {
                        self.downloads = Default::default()
                    }
                    if !self.config.gaming {
                        self.game = false;
                        self.full = false;
                    }
                    self.track = Track::default();
                    self.notice = None;
                    self.gamemode = false;
                    self.subscribe();
                }
                Err(e) => self.message(e),
            },
            _ => (),
        }
    }
    fn snapshot(&mut self) -> Value {
        let t = now();
        if self.notice.as_ref().is_some_and(|(_, d)| *d < t) {
            self.notice = None
        }
        let mut done = vec![];
        self.timers.retain(|a| {
            if a.seconds > 0 && a.elapsed() >= a.seconds as f64 {
                done.push(a.name.clone());
                false
            } else {
                true
            }
        });
        if !done.is_empty() {
            for label in &done {
                if label == "Pomodoro" {
                    self.add(
                        300,
                        if self.config.lang == "ru" {
                            "Перерыв"
                        } else {
                            "Break"
                        }
                        .into(),
                    )
                }
            }
            self.message(format!("✓ {}", done.join(" · ")))
        }
        let c = &self.config;
        let game = c.gaming && (self.game || self.gamemode || self.steam);
        let monitoring = self.open && self.tab == 2 && c.system && !self.locked;
        if monitoring && t >= self.sample_at {
            self.sample_at = t + if game || c.power == "eco" {
                3.
            } else if c.power == "performance" {
                0.5
            } else {
                1.
            };
            let sample = self.monitor.sample();
            self.handle(Event::Sample(sample))
        }
        let c = &self.config;
        let mut a = vec![];
        if c.timers {
            for (i, timer) in self.timers.iter().enumerate() {
                let mut v = timer.view();
                v["index"] = json!(i);
                v["kind"] = json!("timer");
                a.push(v)
            }
        }
        for (enabled, kind, list) in [
            (c.agents, "AI", self.agents.list()),
            (c.downloads, "↓", self.downloads.list()),
        ] {
            if enabled {
                for item in &list {
                    let mut x = (*item).clone();
                    x["kind"] = json!(kind);
                    x["count"] = json!(list.len());
                    a.push(x)
                }
            }
        }
        let mut track = self.track.clone();
        if track.playing {
            track.pos += self.updated.elapsed().as_micros() as i64
        }
        if c.music && !track.title.is_empty() && (track.playing || self.open) {
            a.push(json!({"kind":"media","name":track.title}))
        }
        if game {
            a.push(json!({"kind":"game","name":if self.gamemode{"GameMode"}else if c.lang=="ru"{"Игра"}else{"Game"},"fps":self.fps}))
        }
        let visible = nova_wayland::visible(self.locked, game, self.full || self.fullscreen);
        let mode = nova_renderer::mode(self.open, self.notice.is_some(), a.len());
        let show = std::mem::take(&mut self.settings);
        let tick = if self.notice.is_some()
            || self.timers.iter().any(|t| t.paused.is_none())
            || monitoring
            || self.open && track.playing
        {
            if !game
                && c.power != "eco"
                && (self.open && track.playing || monitoring && c.power == "performance")
            {
                500
            } else {
                1000
            }
        } else {
            0
        };
        let state = json!({"mode":mode,"visible":visible,"activities":a.len(),"samples":self.stats.len(),"playing":track.playing,"game":game,"notification":self.notice.is_some()});
        *self.status.lock().unwrap() = state.to_string();
        json!({"config":c,"colors":nova_themes::palette(c.theme=="light"),"visible":visible,"mode":mode,"activities":a,"notice":self.notice.as_ref().map(|x|&x.0),"track":track,"game":game,"stats":if monitoring{self.stats.as_slice()}else{&[]},"tick":tick,"tab":self.tab,"sinks":self.sinks,"dnd":self.dnd,"settings":show,"quit":self.quit})
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn update_state(app: *mut App, command: *const c_char, v: f64) -> *const c_char {
    let a = unsafe { &mut *app };
    let cmd = unsafe { CStr::from_ptr(command) }.to_str().unwrap_or("");
    let mut buf = [0; 512];
    while let Ok(n) = a.reader.read(&mut buf) {
        if n < 512 {
            break;
        }
    }
    while let Ok(e) = a.rx.try_recv() {
        a.handle(e)
    }
    a.command(cmd, v);
    a.out = CString::new(a.snapshot().to_string()).unwrap();
    a.out.as_ptr()
}
fn main() -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = rt.enter();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let first = args.first().map(String::as_str);
    let request = match first {
        Some("--settings") => Request::Settings {},
        Some("--quit") => Request::Quit {},
        Some("--status") => Request::Status {},
        Some("--send") => serde_json::from_str(
            args.get(1)
                .ok_or_else(|| anyhow::anyhow!("JSON required"))?,
        )?,
        Some("--toggle") | None => Request::Toggle {},
        _ => {
            println!("nova-island [--settings | --toggle | --status | --quit | --send JSON]");
            return Ok(());
        }
    };
    if first.is_some() || nova_ipc::path()?.exists() {
        match rt.block_on(nova_ipc::client(request)) {
            Ok(s) => {
                println!("{s}");
                return Ok(());
            }
            Err(e) if !matches!(first, None | Some("--settings")) => return Err(e),
            _ => (),
        }
    }
    nova_wayland::check().map_err(anyhow::Error::msg)?;
    let l = rt.block_on(nova_ipc::listen())?;
    let (reader, writer) = UnixStream::pair()?;
    reader.set_nonblocking(true)?;
    writer.set_nonblocking(true)?;
    let (tx, rx) = mpsc::sync_channel(256);
    let send: SendEvent = Arc::new(move |e| {
        if tx.try_send(e).is_ok() {
            let _ = (&writer).write(&[1]);
        }
    });
    let status = Shared::default();
    tokio::spawn(nova_ipc::serve(l, send.clone(), status.clone()));
    let (toggle, receive) = tokio::sync::mpsc::channel(4);
    task(
        send.clone(),
        nova_notifications::inhibit(send.clone(), receive),
    );
    task(send.clone(), nova_system::lock(send.clone()));
    let fd = reader.as_raw_fd();
    let mut app = App {
        config: Settings::load(),
        reader,
        rx,
        send,
        status,
        out: CString::default(),
        locked: true,
        open: false,
        settings: first.is_some(),
        quit: false,
        tab: 0,
        timers: vec![],
        agents: Default::default(),
        downloads: Default::default(),
        track: Default::default(),
        updated: Instant::now(),
        notice: None,
        stats: vec![],
        sample_at: 0.,
        monitor: Default::default(),
        game: false,
        gamemode: false,
        steam: false,
        fullscreen: false,
        full: false,
        fps: None,
        sinks: vec![],
        dnd: false,
        toggle,
        jobs: vec![],
    };
    task(app.send.clone(), nova_gaming::windows(app.send.clone()));
    app.subscribe();
    let code = unsafe { ui_run(std::ptr::from_mut(&mut app).cast(), fd) };
    std::fs::remove_file(nova_ipc::path()?)?;
    anyhow::ensure!(code == 0, "Qt exited with {code}");
    Ok(())
}
