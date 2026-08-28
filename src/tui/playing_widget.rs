use crate::modes::GameMode;
use crate::tui::{
    board_widget::BoardWidget,
    debug_widget::DebugWidget,
    gameover_widget::GameoverWidget,
    held_block_widget::HeldBlockWidget,
    menu_widget::MenuWidget,
    metrics_widget::MetricsWidget,
    movement_widget::MovementWidget,
    next_blocks_widget::NextBlocksWidget,
};
use ratatui::{
    macros::{constraint, horizontal, vertical},
    text::Line,
    Frame,
};

use crate::constants::{COLUMNS, ROWS};

pub struct PlayingWidgets {
    pub board_widget: BoardWidget,
    pub metrics_widget: MetricsWidget,
    pub movement_widget: MovementWidget,
    pub held_block_widget: HeldBlockWidget,
    pub next_blocks_widget: NextBlocksWidget,
    pub debug_widget: DebugWidget,
}

impl PlayingWidgets {
    pub fn new_with_mode(mode: GameMode) -> Self {
        let mut board_widget = BoardWidget::new();
        board_widget.new_game_with_mode(mode);
        Self {
            board_widget,
            metrics_widget: MetricsWidget::new(),
            movement_widget: MovementWidget::new(),
            held_block_widget: HeldBlockWidget::new(),
            next_blocks_widget: NextBlocksWidget::new(),
            debug_widget: DebugWidget::new(),
        }
    }

    pub fn render(&mut self, title: &Line, frame: &mut Frame) {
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

        self.debug_widget.copy_metrics(&self.board_widget.board);
        frame.render_widget(&mut self.debug_widget, metrics_area);

        frame.render_widget(&self.board_widget, board_area);

        self.held_block_widget
            .copy_metrics(&self.board_widget.board);
        frame.render_widget(&self.held_block_widget, hold_area);

        self.next_blocks_widget
            .copy_metrics(&self.board_widget.blocks_manager);
        frame.render_widget(&self.next_blocks_widget, next_blocks_area);
    }
}

pub struct GameOverData {
    pub playing: PlayingWidgets,
    pub gameover_widget: GameoverWidget,
}

pub enum GameState<'a> {
    Menu(MenuWidget<'a>),
    Game(PlayingWidgets),
    GameOver(GameOverData),
}
