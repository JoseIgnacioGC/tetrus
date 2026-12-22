mod board_widget;
mod debug_widget;
mod gameover_widget;
mod held_block_widget;
mod menu_widget;
mod metrics_widget;
mod movement_widget;
mod next_blocks_widget;
mod playing_widget;
mod warning_widget;

use crate::modes::GameMode;
use crate::tui::{
    board_widget::BoardState,
    gameover_widget::{GameoverState, GameoverWidget},
    menu_widget::{MenuState, MenuWidget},
    playing_widget::{GameOverData, GameState, PlayingWidgets},
    warning_widget::WarningWidget,
};
#[cfg(not(target_arch = "wasm32"))]
use ratatui::DefaultTerminal;
use ratatui::{
    macros::{line, vertical},
    style::Stylize,
    text::Line,
    Frame,
};

#[cfg(not(target_arch = "wasm32"))]
use crossterm::event::{poll, read};
#[cfg(not(target_arch = "wasm32"))]
use std::io;

use crate::{colors::ORANGE, constants::ROWS};
#[cfg(not(target_arch = "wasm32"))]
use web_time::Duration;

pub struct Game<'a> {
    title: Line<'a>,
    game_state: GameState<'a>,
    active_game_mode: GameMode,
    warning_widget: WarningWidget,
}

impl<'a> Game<'a> {
    pub fn new() -> Self {
        let title = line![
            "T".red(),
            "E".fg(ORANGE),
            "T".yellow(),
            "R".green(),
            "U".cyan(),
            "S".magenta(),
        ]
        .centered();

        Self {
            title: title.clone(),
            game_state: GameState::Menu(MenuWidget::new(title)),
            active_game_mode: GameMode::Endless,
            warning_widget: WarningWidget::new(),
        }
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.game_state, GameState::Game(_))
    }

    pub fn is_entering_initials(&self) -> bool {
        matches!(
            &self.game_state,
            GameState::GameOver(data) if data.gameover_widget.is_entering_initials()
        )
    }

    pub fn active_mode_name(&self) -> &'static str {
        self.active_game_mode.mode_name()
    }

    pub fn reset_to_menu(&mut self) {
        self.game_state = GameState::Menu(MenuWidget::new(self.title.clone()));
    }

    pub fn handle_key_event(&mut self, event: crate::utils::wasm_event::KeyEvent) -> bool {
        match &mut self.game_state {
            GameState::Menu(menu_widget) => match menu_widget.handle_key_event(event) {
                MenuState::Brake => true,
                MenuState::EnterGame(mode) => {
                    self.active_game_mode = mode;
                    self.game_state = GameState::Game(PlayingWidgets::new_with_mode(mode));
                    false
                }
                MenuState::Pass => false,
            },
            GameState::Game(playing) => match playing.board_widget.handle_key_event(event) {
                BoardState::Brake => true,
                _ => false,
            },
            GameState::GameOver(gameover_data) => {
                match gameover_data.gameover_widget.handle_key_event(event) {
                    GameoverState::Brake => true,
                    GameoverState::EnterGame => {
                        self.game_state =
                            GameState::Game(PlayingWidgets::new_with_mode(self.active_game_mode));
                        false
                    }
                    GameoverState::EnterMenu => {
                        self.game_state = GameState::Menu(MenuWidget::new(self.title.clone()));
                        false
                    }
                    GameoverState::Pass => false,
                }
            }
        }
    }

    pub fn update(&mut self) {
        if let GameState::Game(playing) = &mut self.game_state {
            if let BoardState::GameOver(reason) = playing.board_widget.update() {
                let mut gameover_widget = GameoverWidget::new();
                let score = playing.board_widget.board.stats.score;
                let lines = playing.board_widget.board.stats.cleaned_lines;
                let level = playing.board_widget.board.stats.level;
                let duration = playing.board_widget.board.timer.elapsed();
                let blocks_placed = playing.board_widget.board.stats.blocks_placed;
                gameover_widget.setup(
                    self.active_game_mode,
                    reason,
                    score,
                    lines,
                    level,
                    duration,
                    blocks_placed,
                );

                let old_state = std::mem::replace(
                    &mut self.game_state,
                    GameState::Menu(MenuWidget::new(self.title.clone())),
                );
                if let GameState::Game(playing) = old_state {
                    self.game_state = GameState::GameOver(GameOverData {
                        playing,
                        gameover_widget,
                    });
                }
            }
        }
    }

    pub fn draw<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut ratatui::Terminal<B>,
    ) -> Result<(), B::Error> {
        terminal.draw(|frame| {
            match &mut self.game_state {
                GameState::Menu(menu_widget) => {
                    Self::render_menu(menu_widget, frame);
                }
                GameState::Game(playing) => {
                    playing.render(&self.title, frame);
                }
                GameState::GameOver(data) => {
                    data.playing.render(&self.title, frame);
                    frame.render_widget(&mut data.gameover_widget, frame.area());
                }
            };

            frame.render_widget(&self.warning_widget, frame.area());
        })?;
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn handle_events(&mut self) -> io::Result<bool> {
        while poll(Duration::ZERO)? {
            if let Some(event) = read().map_or(None, |e| e.as_key_press_event()) {
                if self.handle_key_event(event) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            if self.handle_events()? {
                break;
            }

            self.update();
            if !matches!(self.game_state, GameState::Game(_)) {
                std::thread::sleep(Duration::from_millis(16));
            }

            self.draw(terminal)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        }

        ratatui::restore();
        Ok(())
    }

    fn render_menu(menu_widget: &mut MenuWidget<'a>, frame: &mut Frame) {
        let [_, menu_area, bottom_area] = vertical![*=1, == ROWS, *=1].areas(frame.area());
        let [_, controls_area, _] = vertical![*=1, == 1, == 2].areas(bottom_area);

        frame.render_widget(menu_widget, menu_area);

        let controls_hint = line![
            "Use ",
            "[←↓→]".cyan(),
            " move ".dim(),
            "[z][x]".cyan(),
            " rotate ".dim(),
            "[c]".cyan(),
            " hold ".dim(),
            "[Space]".cyan(),
            " drop ".dim(),
            "[p]".cyan(),
            " pause ".dim(),
            "[Esc]".cyan(),
            " quit".dim(),
        ]
        .centered();

        frame.render_widget(controls_hint, controls_area);
    }
}
