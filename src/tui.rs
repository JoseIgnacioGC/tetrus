mod board_widget;
mod gameover_widget;
mod held_block_widget;
mod menu_widget;
mod metrics_widget;
mod movement_widget;
mod next_blocks_widget;
mod types;
mod warning_widget;

#[cfg(debug_assertions)]
mod debug_widget;

#[cfg(debug_assertions)]
use crate::tui::debug_widget::DebugWidget;
use crate::tui::{
    board_widget::BoardState,
    gameover_widget::{GameoverState, GameoverWidget},
    menu_widget::{MenuState, MenuWidget},
    types::{ActiveGameMode, GameOverData, GameState, PlayingWidgets},
    warning_widget::WarningWidget,
};
use ratatui::{
    macros::{line, vertical},
    style::Stylize,
    text::Line,
    DefaultTerminal, Frame,
};

use crossterm::event::{poll, read};
use std::{io, time::Duration};

use crate::{colors::ORANGE, constants::ROWS};

pub struct Game<'a> {
    title: Line<'a>,
    game_state: GameState<'a>,
    active_game_mode: ActiveGameMode,
    warning_widget: WarningWidget,
    #[cfg(debug_assertions)]
    debug_widget: DebugWidget,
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
            active_game_mode: ActiveGameMode::Endless,
            warning_widget: WarningWidget::new(),
            #[cfg(debug_assertions)]
            debug_widget: DebugWidget::new(),
        }
    }

    fn handle_events(&mut self) -> io::Result<bool> {
        while poll(Duration::ZERO)? {
            if let Some(event) = read().map_or(None, |e| e.as_key_press_event()) {
                match &mut self.game_state {
                    GameState::Menu(menu_widget) => match menu_widget.handle_key_event(event) {
                        MenuState::Brake => return Ok(true),
                        MenuState::EnterGame => {
                            self.active_game_mode = ActiveGameMode::Endless;
                            self.game_state = GameState::Game(PlayingWidgets::new_endless());
                        }
                        MenuState::EnterGameWithPreset(grid, pieces, gravity) => {
                            self.active_game_mode = ActiveGameMode::LearnMoves {
                                grid,
                                starting_pieces: pieces,
                                gravity,
                            };
                            self.game_state =
                                GameState::Game(PlayingWidgets::new_preset(grid, pieces, gravity));
                        }
                        MenuState::Pass => (),
                    },
                    GameState::Game(playing) => match playing.board_widget.handle_key_event(event) {
                        BoardState::Brake => return Ok(true),
                        _ => (),
                    },
                    GameState::GameOver(gameover_data) => {
                        match gameover_data.gameover_widget.handle_key_event(event) {
                            GameoverState::Brake => return Ok(true),
                            GameoverState::EnterGame => match self.active_game_mode {
                                ActiveGameMode::Endless => {
                                    self.game_state =
                                        GameState::Game(PlayingWidgets::new_endless());
                                }
                                ActiveGameMode::LearnMoves {
                                    grid,
                                    starting_pieces,
                                    gravity,
                                } => {
                                    self.game_state = GameState::Game(PlayingWidgets::new_preset(
                                        grid,
                                        starting_pieces,
                                        gravity,
                                    ));
                                }
                            },
                            GameoverState::EnterMenu => {
                                self.game_state =
                                    GameState::Menu(MenuWidget::new(self.title.clone()));
                            }
                            GameoverState::Pass => (),
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            if self.handle_events()? {
                break;
            }

            match &mut self.game_state {
                GameState::Game(playing) => {
                    if playing.board_widget.update() == BoardState::GameOver {
                        let mut gameover_widget = GameoverWidget::new();
                        match self.active_game_mode {
                            ActiveGameMode::Endless => {
                                let score = playing.board_widget.board.stats.score;
                                let lines = playing.board_widget.board.stats.cleaned_lines;
                                let level = playing.board_widget.board.stats.level;
                                gameover_widget.setup_endless(score, lines, level);
                            }
                            ActiveGameMode::LearnMoves { .. } => {
                                gameover_widget.setup_learn_moves();
                            }
                        }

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
                _ => std::thread::sleep(Duration::from_millis(16)),
            }

            terminal.draw(|frame| {
                match &mut self.game_state {
                    GameState::Menu(menu_widget) => {
                        Self::render_menu(menu_widget, frame);
                    }
                    GameState::Game(playing) => {
                        playing.render(
                            &self.title,
                            #[cfg(debug_assertions)]
                            &mut self.debug_widget,
                            frame,
                        );
                    }
                    GameState::GameOver(data) => {
                        data.playing.render(
                            &self.title,
                            #[cfg(debug_assertions)]
                            &mut self.debug_widget,
                            frame,
                        );
                        frame.render_widget(&mut data.gameover_widget, frame.area());
                    }
                };

                frame.render_widget(&self.warning_widget, frame.area());
            })?;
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
