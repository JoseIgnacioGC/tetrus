use crate::scores::HighScores;
use std::io;

pub fn load() -> HighScores {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(content)) = storage.get_item("scores_json") {
                return serde_json::from_str(&content).unwrap_or_default();
            }
        }
    }
    HighScores::default()
}

pub fn save(scores: &HighScores) -> io::Result<()> {
    if let Ok(json) = serde_json::to_string_pretty(scores) {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("scores_json", &json);
            }
        }
    }
    Ok(())
}
