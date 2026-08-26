mod initials;
mod score_entry;

pub use initials::Initials;
pub use score_entry::ScoreEntry;

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io};
#[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
use std::{env, fs, path::Path, path::PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HighScores {
    pub modes: HashMap<String, Vec<ScoreEntry>>,
}

impl HighScores {
    pub const TOP_LIMIT: usize = 5;

    #[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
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

    #[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
    pub fn load() -> Self {
        let path = Self::storage_path();
        if let Ok(content) = fs::read_to_string(&path) {
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    #[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
    pub fn load() -> Self {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(content)) = storage.get_item("scores_json") {
                    return serde_json::from_str(&content).unwrap_or_default();
                }
            }
        }
        Self::default()
    }

    #[cfg(feature = "vhs")]
    pub fn load() -> Self {
        Self::fake_vhs_data()
    }

    #[cfg(feature = "vhs")]
    pub fn fake_vhs_data() -> Self {
        let mut modes = HashMap::new();
        modes.insert(
            "endless".to_string(),
            vec![
                ScoreEntry {
                    initials: Initials::from_str("CZSMIL"),
                    score: 4_300,
                    lines: 48,
                    level: 5,
                },
                ScoreEntry {
                    initials: Initials::from_str("DOREMY"),
                    score: 3_120,
                    lines: 32,
                    level: 4,
                },
                ScoreEntry {
                    initials: Initials::from_str("PROZ"),
                    score: 1_000,
                    lines: 22,
                    level: 3,
                },
                ScoreEntry {
                    initials: Initials::from_str("GARBO"),
                    score: 200,
                    lines: 15,
                    level: 2,
                },
            ],
        );
        Self { modes }
    }

    #[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
    pub fn save(&self) -> io::Result<()> {
        let path = Self::storage_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    #[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
    pub fn save(&self) -> io::Result<()> {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item("scores_json", &json);
                }
            }
        }
        Ok(())
    }

    #[cfg(feature = "vhs")]
    pub fn save(&self) -> io::Result<()> {
        Ok(())
    }

    pub fn check_qualification(&self, mode: &str, score: usize) -> Option<usize> {
        if score == 0 {
            return None;
        }

        let entries = self.modes.get(mode);
        match entries {
            None => Some(1),
            Some(list) => {
                if list.is_empty() {
                    Some(1)
                } else if list.len() < Self::TOP_LIMIT {
                    let rank = list.iter().filter(|e| e.score > score).count() + 1;
                    Some(rank)
                } else if score > list.last().map(|e| e.score).unwrap_or(0) {
                    let rank = list.iter().filter(|e| e.score > score).count() + 1;
                    Some(rank)
                } else {
                    None
                }
            }
        }
    }

    pub fn insert(&mut self, mode: &str, entry: ScoreEntry) -> usize {
        let entries = self.modes.entry(mode.to_string()).or_default();
        let target_entry = entry.clone();
        entries.push(entry);
        entries.sort_by(|a, b| b.score.cmp(&a.score));

        let rank = entries
            .iter()
            .position(|e| e == &target_entry)
            .map(|pos| pos + 1)
            .unwrap_or(1);

        entries.truncate(Self::TOP_LIMIT);
        let _ = self.save();
        rank
    }

    pub fn get_top_5(&self, mode: &str) -> &[ScoreEntry] {
        self.modes.get(mode).map(|v| v.as_slice()).unwrap_or(&[])
    }
}
