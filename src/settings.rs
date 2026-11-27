use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub games_directory: PathBuf,
    pub input_device: Option<String>,
    pub resolution: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            games_directory: crate::scanner::default_games_directory(),
            input_device: None,
            resolution: "1280x720".to_string(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        fs::write(path, json)
    }
}

pub fn settings_path() -> PathBuf {
    if let Some(mut config) = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    {
        config.push("coetus-pi");
        config.push("settings.json");
        config
    } else {
        PathBuf::from("settings.json")
    }
}

pub fn enumerate_input_devices() -> Vec<String> {
    let mut devices = Vec::new();

    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = fs::read_dir("/dev/input") {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.starts_with("event") {
                    devices.push(format!("/dev/input/{name}"));
                }
            }
        }
        if let Ok(entries) = fs::read_dir("/dev/input/by-id") {
            for entry in entries.flatten() {
                devices.push(entry.path().to_string_lossy().to_string());
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    devices.push("Keyboard / Mouse (desktop fallback)".to_string());

    devices.sort();
    devices.dedup();
    devices
}

pub const COMMON_RESOLUTIONS: &[&str] = &[
    "1920x1080", "1680x1050", "1600x900", "1440x900", "1366x768",
    "1280x720", "1024x768", "800x600", "640x480",
];

pub fn parse_resolution(value: &str) -> Option<(f32, f32)> {
    let (width, height) = value.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}
