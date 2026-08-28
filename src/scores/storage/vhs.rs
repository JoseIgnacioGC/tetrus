use crate::scores::{HighScores, Initials, ScoreEntry};
use std::{collections::HashMap, io};

pub fn load() -> HighScores {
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
    HighScores { modes }
}

pub fn save(_scores: &HighScores) -> io::Result<()> {
    Ok(())
}
