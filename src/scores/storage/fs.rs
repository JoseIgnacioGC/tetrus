use crate::scores::HighScores;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub fn storage_path() -> PathBuf {
    if let Ok(appdata) = env::var("APPDATA") {
        Path::new(&appdata).join("tetrus").join("scores.json")
    } else if let Ok(xdg_data) = env::var("XDG_DATA_HOME") {
        Path::new(&xdg_data).join("tetrus").join("scores.json")
    } else if let Ok(home) = env::var("HOME").or_else(|_| env::var("USERPROFILE")) {
        Path::new(&home)
            .join(".local")
            .join("share")
            .join("tetrus")
            .join("scores.json")
    } else {
        PathBuf::from("scores.json")
    }
}

pub fn load() -> HighScores {
    let path = storage_path();
    if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        HighScores::default()
    }
}

pub fn save(scores: &HighScores) -> io::Result<()> {
    let path = storage_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(scores)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}
