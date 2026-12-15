use crate::{
    board::Board,
    modes::GameMode,
    utils::integer_format::{to_superscript, to_superscript_with_separator},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    macros::{line, span, text},
    widgets::Widget,
};
use std::{fmt::Write, time::Duration};

pub struct MetricsWidget {
    mode: GameMode,
    time: String,
    level: usize,
    cleaned_lines: usize,
    score: usize,
    blocks_placed: usize,
    target_goal: Option<usize>,
}
const MAX_INSTANT_STR_CAPACITY: usize = 9;

impl MetricsWidget {
    pub fn new() -> Self {
        Self {
            mode: GameMode::Endless,
            time: String::with_capacity(MAX_INSTANT_STR_CAPACITY),
            level: 1,
            cleaned_lines: 0,
            score: 0,
            blocks_placed: 0,
            target_goal: None,
        }
    }

    pub fn format_instant(&mut self, instant: &Duration) {
        let total_ms = instant.as_millis();

        let minutes = (total_ms / 60_000) % 60;
        let seconds = (total_ms / 1_000) % 60;
        let milliseconds = total_ms % 1_000;

        self.time.clear();

        let _ = write!(
            self.time,
            "{:02}:{:02}.{:03}",
            minutes, seconds, milliseconds
        );
    }

    pub fn copy_metrics(&mut self, board: &Board) {
        self.mode = board.mode;
        let elapsed = board.timer.elapsed();
        if let Some(limit) = board.mode.time_limit() {
            self.format_instant(&limit.saturating_sub(elapsed));
        } else {
            self.format_instant(&elapsed);
        }
        self.level = board.stats.level;
        self.cleaned_lines = board.stats.cleaned_lines;
        self.score = board.stats.score;
        self.blocks_placed = board.stats.blocks_placed;
        self.target_goal = board.mode.target_goal(&board.stats);
    }
}

impl Widget for &MetricsWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.mode {
            GameMode::Sprint40 => {
                text![
                    "blocks",
                    to_superscript(self.blocks_placed),
                    "lines",
                    line![span!(
                        "{}⁄{}",
                        to_superscript(self.cleaned_lines),
                        to_superscript(40)
                    )],
                    "time",
                    self.time.as_str(),
                ]
                .right_aligned()
                .render(area, buf);
            }
            GameMode::Blitz => {
                let goal = self.target_goal.unwrap_or(3);
                text![
                    "score",
                    to_superscript_with_separator(self.score),
                    "lv",
                    to_superscript(self.level),
                    "lines",
                    line![span!(
                        "{}⁄{}",
                        to_superscript(self.cleaned_lines),
                        to_superscript(goal)
                    )],
                    "time",
                    self.time.as_str(),
                ]
                .right_aligned()
                .render(area, buf);
            }
            GameMode::Endless => {
                let goal = self.target_goal.unwrap_or(self.level * 5);
                text![
                    "lv",
                    to_superscript(self.level),
                    "score",
                    to_superscript_with_separator(self.score),
                    "lines",
                    line![span!(
                        "{}⁄{}",
                        to_superscript(self.cleaned_lines),
                        to_superscript(goal)
                    )],
                    "time",
                    self.time.as_str(),
                ]
                .right_aligned()
                .render(area, buf);
            }
            GameMode::LearnMoves { .. } => {
                text![
                    "gravity",
                    to_superscript(self.level),
                    "lines",
                    to_superscript(self.cleaned_lines),
                    "time",
                    self.time.as_str(),
                ]
                .right_aligned()
                .render(area, buf);
            }
        }
    }
}
