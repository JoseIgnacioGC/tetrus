mod board_widget;
mod gameover_widget;
mod held_block_widget;
mod menu_widget;
mod metrics_widget;
mod movement_widget;
mod next_blocks_widget;
mod warning_widget;

#[cfg(debug_assertions)]
mod debug_widget;

#[cfg(debug_assertions)]
use crate::tui::debug_widget::DebugWidget;
use crate::tui::{
    board_widget::{BoardState, BoardWidget},
    gameover_widget::{GameoverState, GameoverWidget},
    held_block_widget::HeldBlockWidget,
    menu_widget::{MenuState, MenuWidget},
    metrics_widget::MetricsWidget,
    movement_widget::MovementWidget,
    next_blocks_widget::NextBlocksWidget,
    warning_widget::WarningWidget,
};
use ratatui::{
    macros::{constraint, horizontal, line, vertical},
    style::Stylize,
    text::Line,
    DefaultTerminal, Frame,
};

use crossterm::event::{poll, read};
use std::{io, time::Duration};

use crate::{
    colors::ORANGE,
    constants::{COLUMNS, ROWS},
};

#[derive(Clone, Copy)]
pub enum ActiveGameMode {
    Endless,
    LearnMoves {
        grid: crate::board::Grid,
        starting_pieces: &'static [crate::blocks::Block],
        gravity: usize,
    },
}

pub struct PlayingWidgets {
    pub board_widget: BoardWidget,
    pub metrics_widget: MetricsWidget,
    pub movement_widget: MovementWidget,
    pub held_block_widget: HeldBlockWidget,
    pub next_blocks_widget: NextBlocksWidget,
}

impl PlayingWidgets {
    pub fn new_endless() -> Self {
        let mut board_widget = BoardWidget::new();
        board_widget.new_game();
        Self {
            board_widget,
            metrics_widget: MetricsWidget::new(),
            movement_widget: MovementWidget::new(),
            held_block_widget: HeldBlockWidget::new(),
            next_blocks_widget: NextBlocksWidget::new(),
        }
    }

    pub fn new_preset(
        grid: crate::board::Grid,
        pieces: &'static [crate::blocks::Block],
        gravity: usize,
    ) -> Self {
        let mut board_widget = BoardWidget::new();
        board_widget.new_game_with_preset(grid, pieces, gravity);
        Self {
            board_widget,
            metrics_widget: MetricsWidget::new(),
            movement_widget: MovementWidget::new(),
            held_block_widget: HeldBlockWidget::new(),
            next_blocks_widget: NextBlocksWidget::new(),
        }
    }

    pub fn render(
        &mut self,
        title: &Line,
        #[cfg(debug_assertions)] debug_widget: &mut DebugWidget,
        frame: &mut Frame,
    ) {
        let [_, title_area, game_area, _] =
            vertical![*= 1, == 3, == ROWS, *= 1].areas(frame.area());
        let [left_area, board_area, next_blocks_area] =
            horizontal![*= 1, == COLUMNS * 2 + 3, *= 1].areas(game_area);
        let [hold_area, movement_area, metrics_area] =
            vertical![*= 1, *= 1, == 8].areas(left_area);

        frame.render_widget(title, title_area.centered_vertically(constraint!(== 1)));

        self.movement_widget.copy_metrics(&self.board_widget.board);
        self.movement_widget.render(movement_area, frame);

        self.metrics_widget.copy_metrics(&self.board_widget.board);
        frame.render_widget(&self.metrics_widget, metrics_area);

        #[cfg(debug_assertions)]
        {
            debug_widget.copy_metrics(&self.board_widget.board);
            frame.render_widget(debug_widget, metrics_area);
        }

        frame.render_widget(&self.board_widget, board_area);

        self.held_block_widget
            .copy_metrics(&self.board_widget.board);
        frame.render_widget(&self.held_block_widget, hold_area);

        self.next_blocks_widget
            .copy_metrics(&self.board_widget.blocks_manager);
        frame.render_widget(&self.next_blocks_widget, next_blocks_area);
    }
}

pub struct GameOverData<'a> {
    pub playing: PlayingWidgets,
    pub gameover_widget: GameoverWidget<'a>,
}

pub enum GameState<'a> {
    Menu(MenuWidget<'a>),
    Game(PlayingWidgets),
    GameOver(GameOverData<'a>),
}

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
