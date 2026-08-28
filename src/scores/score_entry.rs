use super::initials::Initials;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub initials: Initials,
    pub score: usize,
    pub lines: usize,
    pub level: usize,
    #[serde(default)]
    pub duration_millis: u64,
    #[serde(default)]
    pub blocks_placed: usize,
}
