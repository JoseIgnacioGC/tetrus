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

#[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
pub fn set_web_scores_json(json: &str) -> bool {
    storage_backend::set_scores_json(json)
}

#[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
pub fn take_web_saved_score_json() -> Option<String> {
    storage_backend::take_saved_entry_json()
}

use crate::modes::LeaderboardType;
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

    pub fn check_qualification(
        &self,
        mode: &str,
        leaderboard_type: LeaderboardType,
        score: usize,
        duration_millis: u64,
    ) -> Option<usize> {
        let entries = self.modes.get(mode);
        match leaderboard_type {
            LeaderboardType::HighestScore => {
                if score == 0 {
                    return None;
                }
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
            LeaderboardType::LowestTime => {
                if duration_millis == 0 {
                    return None;
                }
                match entries {
                    None => Some(1),
                    Some(list) => {
                        if list.is_empty() {
                            Some(1)
                        } else if list.len() < Self::TOP_LIMIT {
                            let rank = list
                                .iter()
                                .filter(|e| {
                                    e.duration_millis > 0 && e.duration_millis < duration_millis
                                })
                                .count()
                                + 1;
                            Some(rank)
                        } else if let Some(last) = list.last() {
                            if last.duration_millis == 0 || duration_millis < last.duration_millis {
                                let rank = list
                                    .iter()
                                    .filter(|e| {
                                        e.duration_millis > 0 && e.duration_millis < duration_millis
                                    })
                                    .count()
                                    + 1;
                                Some(rank)
                            } else {
                                None
                            }
                        } else {
                            Some(1)
                        }
                    }
                }
            }
        }
    }

    pub fn insert(
        &mut self,
        mode: &str,
        leaderboard_type: LeaderboardType,
        entry: ScoreEntry,
    ) -> usize {
        let entries = self.modes.entry(mode.to_string()).or_default();
        let target_entry = entry.clone();
        entries.push(entry);
        match leaderboard_type {
            LeaderboardType::HighestScore => {
                entries.sort_by(|a, b| b.score.cmp(&a.score));
            }
            LeaderboardType::LowestTime => {
                entries.sort_by(|a, b| match (a.duration_millis, b.duration_millis) {
                    (0, 0) => std::cmp::Ordering::Equal,
                    (0, _) => std::cmp::Ordering::Greater,
                    (_, 0) => std::cmp::Ordering::Less,
                    (a_time, b_time) => a_time.cmp(&b_time),
                });
            }
        }

        let rank = entries
            .iter()
            .position(|e| e == &target_entry)
            .map(|pos| pos + 1)
            .unwrap_or(1);

        entries.truncate(Self::TOP_LIMIT);
        #[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
        storage_backend::record_saved_entry(mode, &target_entry);
        let _ = self.save();
        rank
    }

    pub fn get_top_5(&self, mode: &str) -> &[ScoreEntry] {
        self.modes.get(mode).map(|v| v.as_slice()).unwrap_or(&[])
    }
}
