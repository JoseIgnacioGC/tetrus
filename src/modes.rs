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

pub fn blitz_cumulative_goal(level: usize) -> usize {
    const CUMULATIVE_GOALS: [usize; 25] = [
        0, 3, 8, 15, 24, 35, 48, 63, 80, 99, 120, 144, 170, 198, 228, 260, 294, 330, 368, 408, 450,
        494, 540, 588, 638,
    ];
    if level < CUMULATIVE_GOALS.len() {
        CUMULATIVE_GOALS[level]
    } else {
        CUMULATIVE_GOALS[CUMULATIVE_GOALS.len() - 1] + (level - CUMULATIVE_GOALS.len() + 1) * 50
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    Endless,
    Sprint40,
    Blitz,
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
            Self::Blitz => "blitz",
            Self::LearnMoves { .. } => "learn moves",
        }
    }

    pub const fn leaderboard_type(&self) -> Option<LeaderboardType> {
        match self {
            Self::Endless | Self::Blitz => Some(LeaderboardType::HighestScore),
            Self::Sprint40 => Some(LeaderboardType::LowestTime),
            Self::LearnMoves { .. } => None,
        }
    }

    pub const fn time_limit(&self) -> Option<Duration> {
        match self {
            Self::Blitz => Some(Duration::from_secs(120)),
            _ => None,
        }
    }

    pub fn target_goal(&self, stats: &GameStats) -> Option<usize> {
        match self {
            Self::Endless => Some(stats.level * GOAL_MULTIPLIER),
            Self::Sprint40 => Some(40),
            Self::Blitz => Some(blitz_cumulative_goal(stats.level)),
            Self::LearnMoves { .. } => None,
        }
    }

    pub const fn remaining_lines(&self, stats: &GameStats) -> Option<usize> {
        match self {
            Self::Sprint40 => Some(40usize.saturating_sub(stats.cleaned_lines)),
            _ => None,
        }
    }

    pub fn is_completed(&self, stats: &GameStats, elapsed: Duration) -> bool {
        match self {
            Self::Sprint40 => stats.cleaned_lines >= 40,
            Self::Blitz => elapsed >= Duration::from_secs(120),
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
            Self::Blitz => {
                while stats.cleaned_lines >= blitz_cumulative_goal(stats.level) {
                    stats.level += 1;
                }
            }
            Self::Sprint40 | Self::LearnMoves { .. } => {}
        }
    }

    pub const fn initial_gravity(&self) -> usize {
        match self {
            Self::Endless | Self::Sprint40 | Self::Blitz => 1,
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
            Self::LearnMoves {
                starting_pieces, ..
            } => Some(*starting_pieces),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blitz_progression() {
        assert_eq!(blitz_cumulative_goal(1), 3);
        assert_eq!(blitz_cumulative_goal(2), 8);
        assert_eq!(blitz_cumulative_goal(3), 15);
        assert_eq!(blitz_cumulative_goal(4), 24);
        assert_eq!(blitz_cumulative_goal(10), 120);
        assert_eq!(blitz_cumulative_goal(11), 144);
        assert_eq!(blitz_cumulative_goal(12), 170);

        let mut stats = GameStats {
            level: 1,
            cleaned_lines: 0,
            ..Default::default()
        };
        let mode = GameMode::Blitz;

        stats.cleaned_lines = 3;
        mode.on_lines_cleared(&mut stats, 3);
        assert_eq!(stats.level, 2);

        stats.cleaned_lines = 8;
        mode.on_lines_cleared(&mut stats, 5);
        assert_eq!(stats.level, 3);
    }
}
