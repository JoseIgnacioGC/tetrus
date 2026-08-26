use super::initials::Initials;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub initials: Initials,
    pub score: usize,
    pub lines: usize,
    pub level: usize,
}
