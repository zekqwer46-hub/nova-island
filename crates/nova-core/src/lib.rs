use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Toggle {},
    Settings {},
    Quit {},
    Status {},
    Timer {
        seconds: u32,
        label: String,
    },
    Activity {
        id: String,
        label: String,
        #[serde(default)]
        progress: Option<u8>,
        #[serde(default)]
        done: bool,
    },
    Download {
        id: String,
        label: String,
        #[serde(default)]
        progress: Option<u8>,
        #[serde(default)]
        done: bool,
        #[serde(default)]
        bytes_sec: Option<u64>,
        #[serde(default)]
        eta: Option<u32>,
    },
    Game {
        active: bool,
        fps: Option<f32>,
        fullscreen: Option<bool>,
    },
}
#[derive(Default, Serialize, Clone, Debug)]
pub struct Track {
    pub player: String,
    pub title: String,
    pub artist: String,
    pub art: String,
    pub playing: bool,
    pub pos: i64,
    pub len: i64,
    pub seek: bool,
}
#[derive(Default, Serialize, Debug)]
pub struct Notice {
    pub id: u32,
    pub app: String,
    pub icon: String,
    pub title: String,
    pub body: String,
    pub actions: Vec<(String, String)>,
}
#[derive(Default, Serialize, Debug)]
pub struct Stats {
    pub cpu: Option<f64>,
    pub ram: Option<f64>,
    pub gpu: Option<f64>,
    pub temp: Option<f64>,
    pub gpu_temp: Option<f64>,
    pub battery: Option<f64>,
    pub minutes: Option<u64>,
    pub net: Option<f64>,
    pub disk: Option<f64>,
}
#[derive(Debug)]
pub enum Event {
    Input(Request),
    Media(Track),
    Notification(Notice),
    Close(u32),
    Sample(Stats),
    Lock(bool),
    GameMode(bool),
    Window(bool, bool),
    Error(String),
    Audio(Vec<(u32, String)>),
    Inhibited(bool),
}
pub type SendEvent = std::sync::Arc<dyn Fn(Event) + Send + Sync>;
