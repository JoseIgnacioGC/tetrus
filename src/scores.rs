mod initials;
mod score_entry;
mod storage;

pub use initials::Initials;
pub use score_entry::ScoreEntry;

#[cfg(feature = "vhs")]
use storage::vhs as storage_backend;

#[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
use storage::fs as storage_backend;

#[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
use storage::web as storage_backend;

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HighScores {
    pub modes: HashMap<String, Vec<ScoreEntry>>,
}

impl HighScores {
    pub const TOP_LIMIT: usize = 5;

    pub fn load() -> Self {
        storage_backend::load()
    }

    pub fn save(&self) -> io::Result<()> {
        storage_backend::save(self)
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
