use web_time::Duration;

use crate::{
    blocks::Block,
    board::{GameStats, Grid},
    constants::GOAL_MULTIPLIER,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaderboardType {
    HighestScore,
    LowestTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEndReason {
    TopOut,
    Victory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    Endless,
    Sprint40,
    LearnMoves {
        grid: Grid,
        starting_pieces: &'static [Block],
        gravity: usize,
    },
}

impl GameMode {
    pub const fn mode_name(&self) -> &'static str {
        match self {
            Self::Endless => "endless",
            Self::Sprint40 => "40 lines",
            Self::LearnMoves { .. } => "learn moves",
        }
    }

    pub const fn leaderboard_type(&self) -> Option<LeaderboardType> {
        match self {
            Self::Endless => Some(LeaderboardType::HighestScore),
            Self::Sprint40 => Some(LeaderboardType::LowestTime),
            Self::LearnMoves { .. } => None,
        }
    }

    pub const fn target_goal(&self, stats: &GameStats) -> Option<usize> {
        match self {
            Self::Endless => Some(stats.level * GOAL_MULTIPLIER),
            Self::Sprint40 => Some(40),
            Self::LearnMoves { .. } => None,
        }
    }

    pub const fn remaining_lines(&self, stats: &GameStats) -> Option<usize> {
        match self {
            Self::Sprint40 => Some(40usize.saturating_sub(stats.cleaned_lines)),
            _ => None,
        }
    }

    pub fn is_completed(&self, stats: &GameStats, _elapsed: Duration) -> bool {
        match self {
            Self::Sprint40 => stats.cleaned_lines >= 40,
            Self::Endless | Self::LearnMoves { .. } => false,
        }
    }

    pub fn on_lines_cleared(&self, stats: &mut GameStats, _cleared: usize) {
        match self {
            Self::Endless => {
                if stats.level > 0 {
                    let curr_goal = stats.level * GOAL_MULTIPLIER;
                    if stats.cleaned_lines >= curr_goal {
                        stats.level += 1;
                    }
                }
            }
            Self::Sprint40 | Self::LearnMoves { .. } => {}
        }
    }

    pub const fn initial_gravity(&self) -> usize {
        match self {
            Self::Endless | Self::Sprint40 => 1,
            Self::LearnMoves { gravity, .. } => *gravity,
        }
    }

    pub const fn initial_grid(&self) -> Option<Grid> {
        match self {
            Self::LearnMoves { grid, .. } => Some(*grid),
            _ => None,
        }
    }

    pub const fn starting_pieces(&self) -> Option<&'static [Block]> {
        match self {
            Self::LearnMoves { starting_pieces, .. } => Some(*starting_pieces),
            _ => None,
        }
    }
}
