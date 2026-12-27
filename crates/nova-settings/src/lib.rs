use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub lang: String,
    pub theme: String,
    pub accent: String,
    pub screen: String,
    pub bottom: bool,
    pub margin: u32,
    pub scale: u32,
    pub opacity: u32,
    pub blur: bool,
    pub speed: u32,
    pub private: bool,
    pub notifications: bool,
    pub music: bool,
    pub system: bool,
    pub audio: bool,
    pub timers: bool,
    pub agents: bool,
    pub downloads: bool,
    pub gaming: bool,
    pub power: String,
    pub shortcut: String,
    pub autostart: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: if env::var("LANG").unwrap_or_default().starts_with("ru") {
                "ru"
            } else {
                "en"
            }
            .into(),
            theme: "dark".into(),
            accent: "#73edd0".into(),
            screen: String::new(),
            bottom: false,
            margin: 10,
            scale: 100,
            opacity: 92,
            blur: true,
            speed: 100,
            private: true,
            notifications: false,
            music: true,
            system: true,
            audio: true,
            timers: true,
            agents: true,
            downloads: true,
            gaming: true,
            power: "balanced".into(),
            shortcut: String::new(),
            autostart: false,
        }
    }
}
fn base() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap()).join(".config"))
}
impl Settings {
    pub fn parse(s: &str) -> Result<Self, String> {
        let x: Self = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if !(70..=160).contains(&x.scale)
            || !(50..=100).contains(&x.opacity)
            || !(40..=200).contains(&x.speed)
            || x.margin > 300
            || x.accent.len() != 7
            || !x.accent.starts_with('#')
            || !x.accent[1..].bytes().all(|v| v.is_ascii_hexdigit())
            || !matches!(x.lang.as_str(), "ru" | "en")
            || !matches!(x.theme.as_str(), "light" | "dark")
            || !matches!(x.power.as_str(), "eco" | "balanced" | "performance")
        {
            return Err("Invalid settings".into());
        }
        Ok(x)
    }
    pub fn load() -> Self {
        fs::read_to_string(base().join("nova-island/config.json"))
            .ok()
            .and_then(|s| Self::parse(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        let dir = base().join("nova-island");
        fs::create_dir_all(&dir)?;
        let auto = base().join("autostart/nova-island.desktop");
        if self.autostart {
            fs::create_dir_all(auto.parent().unwrap())?;
            let exe = env::current_exe()?.display().to_string();
            if exe.contains(['\n', '"', '%', '`', '$', '\\']) {
                return Err(std::io::Error::other("Unsupported executable path"));
            }
            fs::write(
                auto,
                format!(
                    "[Desktop Entry]\nType=Application\nName=NOVA Island\nExec=\"{exe}\"\nIcon=nova-island\n"
                ),
            )?
        } else if auto.exists() {
            fs::remove_file(auto)?
        }
        let tmp = dir.join("config.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, dir.join("config.json"))
    }
}
#[test]
fn bounds() {
    assert!(Settings::parse(r#"{"scale":0}"#).is_err());
    assert!(Settings::parse("{}").is_ok())
}
