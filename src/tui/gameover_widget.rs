use crate::modes::{GameEndReason, GameMode, LeaderboardType};
use crate::utils::wasm_event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Margin, Rect},
    macros::{constraint, span},
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::{Block, Clear, Widget},
};
use std::time::Duration;
use strum::{EnumCount, IntoStaticStr, VariantArray};
use web_time::Instant;

use crate::{
    colors::{BRONZE, GOLD, SILVER},
    constants::GAMEOVER_SPACE_LOCK_DURATION,
    scores::{HighScores, Initials, ScoreEntry},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum GameoverState {
    #[default]
    Pass,
    EnterGame,
    EnterMenu,
    Brake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray, EnumCount, IntoStaticStr)]
pub enum GameoverOption {
    #[strum(serialize = "again?")]
    Again,
    #[strum(serialize = "menu")]
    Menu,
    #[strum(serialize = "quit")]
    Quit,
}

impl GameoverOption {
    pub const fn action(&self) -> GameoverState {
        match self {
            Self::Again => GameoverState::EnterGame,
            Self::Menu => GameoverState::EnterMenu,
            Self::Quit => GameoverState::Brake,
        }
    }
}

#[derive(PartialEq, Eq)]
pub enum GameoverStage {
    EnteringInitials,
    Menu,
}

pub struct GameoverWidget {
    option_index: usize,
    stage: GameoverStage,
    mode: GameMode,
    reason: GameEndReason,
    high_scores: HighScores,
    game_mode_name: String,
    current_score: usize,
    current_lines: usize,
    current_level: usize,
    current_duration: Duration,
    current_blocks_placed: usize,
    qualified_rank: Option<usize>,
    highlighted_rank: Option<usize>,
    initials: Initials,
    opened_at: Instant,
}

impl GameoverWidget {
    pub fn new() -> Self {
        Self {
            option_index: 0,
            stage: GameoverStage::Menu,
            mode: GameMode::Endless,
            reason: GameEndReason::TopOut,
            high_scores: HighScores::default(),
            game_mode_name: "endless".to_string(),
            current_score: 0,
            current_lines: 0,
            current_level: 0,
            current_duration: Duration::ZERO,
            current_blocks_placed: 0,
            qualified_rank: None,
            highlighted_rank: None,
            initials: Initials::new(),
            opened_at: Instant::now(),
        }
    }

    pub fn setup(
        &mut self,
        mode: GameMode,
        reason: GameEndReason,
        score: usize,
        lines: usize,
        level: usize,
        duration: Duration,
        blocks_placed: usize,
    ) {
        self.mode = mode;
        self.reason = reason;
        self.game_mode_name = mode.mode_name().to_string();
        self.current_score = score;
        self.current_lines = lines;
        self.current_level = level;
        self.current_duration = duration;
        self.current_blocks_placed = blocks_placed;
        self.option_index = 0;
        self.initials = Initials::new();
        self.high_scores = HighScores::load();
        self.opened_at = Instant::now();

        if let Some(lb_type) = mode.leaderboard_type() {
            if matches!(mode, GameMode::Sprint40) && reason != GameEndReason::Victory {
                self.qualified_rank = None;
            } else {
                self.qualified_rank = self.high_scores.check_qualification(
                    &self.game_mode_name,
                    lb_type,
                    score,
                    duration.as_millis() as u64,
                );
            }
        } else {
            self.qualified_rank = None;
        }

        if self.qualified_rank.is_some() {
            self.stage = GameoverStage::EnteringInitials;
            self.highlighted_rank = None;
        } else {
            self.stage = GameoverStage::Menu;
            self.highlighted_rank = None;
        }
    }

    pub fn is_entering_initials(&self) -> bool {
        self.stage == GameoverStage::EnteringInitials
    }

    pub fn handle_key_event(&mut self, event: KeyEvent) -> GameoverState {
        match self.stage {
            GameoverStage::EnteringInitials => match event.code {
                KeyCode::Char(' ')
                    if self.opened_at.elapsed() < GAMEOVER_SPACE_LOCK_DURATION =>
                {
                    GameoverState::Pass
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    if !self.initials.is_empty() {
                        let lb_type = self
                            .mode
                            .leaderboard_type()
                            .unwrap_or(LeaderboardType::HighestScore);
                        let rank = self.high_scores.insert(
                            &self.game_mode_name,
                            lb_type,
                            ScoreEntry {
                                initials: self.initials,
                                score: self.current_score,
                                lines: self.current_lines,
                                level: self.current_level,
                                duration_millis: self.current_duration.as_millis() as u64,
                                blocks_placed: self.current_blocks_placed,
                            },
                        );
                        self.highlighted_rank = Some(rank);
                        self.stage = GameoverStage::Menu;
                    }
                    GameoverState::Pass
                }
                KeyCode::Char(c) => {
                    self.initials.push(c);
                    GameoverState::Pass
                }
                KeyCode::Backspace => {
                    self.initials.pop();
                    GameoverState::Pass
                }
                _ => GameoverState::Pass,
            },
            GameoverStage::Menu => {
                let options_len = GameoverOption::COUNT;

                match event.code {
                    KeyCode::Up => {
                        self.option_index = (self.option_index + options_len - 1) % options_len;
                        GameoverState::Pass
                    }
                    KeyCode::Down => {
                        self.option_index = (self.option_index + 1) % options_len;
                        GameoverState::Pass
                    }
                    KeyCode::Char(' ')
                        if self.opened_at.elapsed() < GAMEOVER_SPACE_LOCK_DURATION =>
                    {
                        GameoverState::Pass
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        GameoverOption::VARIANTS[self.option_index].action()
                    }
                    _ => GameoverState::Pass,
                }
            }
        }
    }

    fn format_number(num: usize) -> String {
        let s = num.to_string();
        let mut result = String::new();
        let chars: Vec<char> = s.chars().collect();
        let len = chars.len();

        for (i, &c) in chars.iter().enumerate() {
            if i > 0 && (len - i) % 3 == 0 {
                result.push(',');
            }
            result.push(c);
        }
        result
    }

    fn format_duration(millis: u64) -> String {
        let minutes = (millis / 60_000) % 60;
        let seconds = (millis / 1_000) % 60;
        let ms = millis % 1_000;
        format!("{:02}:{:02}.{:03}", minutes, seconds, ms)
    }
}

impl Widget for &mut GameoverWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block_width = (34 as u16).min(area.width.saturating_sub(4));
        let block_height = (20 as u16).min(area.height.saturating_sub(2));

        let block_area = area
            .centered_horizontally(constraint!(== block_width))
            .centered_vertically(constraint!(== block_height));

        let mut lines = Vec::new();

        if self.reason == GameEndReason::Victory {
            lines.push(Line::from("COMPLETED!".green().bold()).centered());
        } else {
            lines.push(Line::from("GAME OVER".red().bold()).centered());
        }
        lines.push(Line::raw(""));

        match self.mode {
            GameMode::Endless => {
                lines.push(
                    Line::from(vec![
                        span!("SCORE:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_score))
                            .yellow()
                            .bold(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("LINES:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_lines)).cyan(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("LEVEL:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_level))
                            .magenta(),
                    ])
                    .centered(),
                );
                lines.push(Line::raw(""));
            }
            GameMode::Sprint40 => {
                lines.push(
                    Line::from(vec![
                        span!("BLOCKS: ").bold(),
                        span!(
                            "{:>10}",
                            GameoverWidget::format_number(self.current_blocks_placed)
                        )
                        .yellow(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("LINES:  ").bold(),
                        span!("{:>10}", format!("{}⁄40", self.current_lines)).cyan(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("TIME:   ").bold(),
                        span!(
                            "{:>10}",
                            GameoverWidget::format_duration(
                                self.current_duration.as_millis() as u64
                            )
                        )
                        .green()
                        .bold(),
                    ])
                    .centered(),
                );
                lines.push(Line::raw(""));
            }
            GameMode::Blitz => {
                lines.push(
                    Line::from(vec![
                        span!("SCORE:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_score))
                            .yellow()
                            .bold(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("LINES:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_lines)).cyan(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("LEVEL:  ").bold(),
                        span!("{:>10}", GameoverWidget::format_number(self.current_level))
                            .magenta(),
                    ])
                    .centered(),
                );
                lines.push(
                    Line::from(vec![
                        span!("TIME:   ").bold(),
                        span!(
                            "{:>10}",
                            GameoverWidget::format_duration(
                                self.current_duration.as_millis() as u64
                            )
                        )
                        .green()
                        .bold(),
                    ])
                    .centered(),
                );
                lines.push(Line::raw(""));
            }
            GameMode::LearnMoves { .. } => {}
        }

        if self.stage == GameoverStage::EnteringInitials {
            lines.push(Line::from("NEW HIGH SCORE!".green().bold()).centered());
            lines.push(Line::raw(""));
            lines.push(Line::from("ENTER INITIALS:".bold()).centered());

            let mut initials_spans = Vec::new();
            let chars = self.initials.as_chars();

            for i in 0..Initials::MAX_LEN {
                if i < chars.len() {
                    initials_spans.push(span!(" {}", chars[i]).yellow().bold());
                } else if i == chars.len() {
                    initials_spans.push(span!(" _").green().bold());
                } else {
                    initials_spans.push(span!(" _").dark_gray());
                }
            }

            lines.push(Line::from(initials_spans).centered());
            lines.push(Line::raw(""));
            lines.push(Line::from("[Enter/Space] submit".dim()).centered());
        } else if self.mode.leaderboard_type().is_some() {
            lines.push(Line::from("LEADERBOARD".bold()).centered());

            let is_time_lb = self.mode.leaderboard_type() == Some(LeaderboardType::LowestTime);
            let top_5 = self.high_scores.get_top_5(&self.game_mode_name);
            for i in 0..5 {
                let rank = i + 1;
                let rank_color = match rank {
                    1 => GOLD,
                    2 => SILVER,
                    3 => BRONZE,
                    _ => Color::DarkGray,
                };

                let rank_prefix = format!("{}. ", rank);
                let is_highlighted = self.highlighted_rank == Some(rank);

                if let Some(entry) = top_5.get(i) {
                    let initials_str = format!("{:<6}", entry.initials.to_string());
                    let score_str = if is_time_lb {
                        format!(
                            "{:>10}",
                            GameoverWidget::format_duration(entry.duration_millis)
                        )
                    } else {
                        format!("{:>10}", GameoverWidget::format_number(entry.score))
                    };

                    if is_highlighted {
                        lines.push(
                            Line::from(vec![
                                span!("{}", rank_prefix).green().bold(),
                                span!("{}  ", initials_str).green().bold(),
                                span!("{} <", score_str).green().bold(),
                            ])
                            .centered(),
                        );
                    } else {
                        lines.push(
                            Line::from(vec![
                                span!("{}", rank_prefix).fg(rank_color).bold(),
                                span!("{}  ", initials_str).white(),
                                span!("{}", score_str).yellow(),
                            ])
                            .centered(),
                        );
                    }
                } else {
                    lines.push(
                        Line::from(vec![
                            span!("{}", rank_prefix).fg(rank_color),
                            span!("------        ---").dark_gray(),
                        ])
                        .centered(),
                    );
                }
            }
        }

        if self.stage == GameoverStage::Menu {
            lines.push(Line::raw(""));

            for (i, option) in GameoverOption::VARIANTS.iter().enumerate() {
                let name: &'static str = option.into();
                if i == self.option_index {
                    lines.push(Line::from(span!("- {} -", name).green().bold()).centered());
                } else {
                    lines.push(Line::from(name).centered());
                }
            }
        }

        let inner_area = block_area
            .inner(Margin::new(2, 1))
            .centered_vertically(constraint!(== lines.len() as u16));

        Clear.render(block_area, buf);
        Block::bordered()
            .border_style(Color::Rgb(60, 60, 60))
            .render(block_area, buf);

        Text::from(lines).render(inner_area, buf);
    }
}
