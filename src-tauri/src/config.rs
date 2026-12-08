use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub protected_paths: Vec<String>,
    pub protected_keywords: Vec<String>,
    pub protected_extensions: Vec<String>,
    pub nvidia_min_age_days: i64,
    pub temp_min_age_days: i64,
    pub dup_min_size_mb: f64,
    pub use_everything: bool,
}

impl Default for Config {
    fn default() -> Self {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        Config {
            protected_paths: s(&[
                "%USERPROFILE%\\Music",
                "%USERPROFILE%\\Pictures",
                "%USERPROFILE%\\Videos",
                "%USERPROFILE%\\OneDrive\\Música*",
                "%USERPROFILE%\\OneDrive\\Music*",
                "%USERPROFILE%\\OneDrive\\Imágenes*",
                "%USERPROFILE%\\OneDrive\\Pictures*",
            ]),
            protected_keywords: s(&[
                "música", "musica", "music", "canciones", "canción", "cancion", "composiciones",
                "reaper", "arte", "art", "artwork", "ilustraciones", "dibujos", "photoshop",
            ]),
            protected_extensions: s(&[
                ".wav", ".mp3", ".flac", ".aif", ".aiff", ".ogg", ".m4a", ".wma", ".opus", ".mid", ".midi",
                ".rpp", ".rpp-bak", ".als", ".flp", ".ptx", ".logicx", ".gp", ".gp3", ".gp4", ".gp5", ".gpx",
                ".gp8", ".psd", ".psb", ".kra", ".ai", ".clip", ".procreate", ".xcf", ".blend", ".svg",
            ]),
            nvidia_min_age_days: 365,
            temp_min_age_days: 2,
            dup_min_size_mb: 1.0,
            use_everything: true,
        }
    }
}

pub fn config_path(dir: &Path) -> PathBuf {
    dir.join("config.json")
}

pub fn load(dir: &Path) -> Config {
    let p = config_path(dir);
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(c) = serde_json::from_str::<Config>(&txt) {
            return c;
        }
    }
    let cfg = Config::default();
    let _ = save(dir, &cfg);
    cfg
}

pub fn save(dir: &Path, cfg: &Config) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(config_path(dir), serde_json::to_string_pretty(cfg).unwrap_or_default())
}
