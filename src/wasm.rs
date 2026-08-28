pub mod blocks;
pub mod blocks_manager;
pub mod board;
pub mod colors;
pub mod constants;
pub mod modes;
pub mod scores;
pub mod tui;
pub mod utils;

use ratatui::{backend::TestBackend, layout::Rect, Terminal};
use utils::wasm::{buffer_to_ansi, parse_web_key};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct TetrusWasm {
    game: tui::Game<'static>,
    terminal: Terminal<TestBackend>,
}

#[wasm_bindgen]
impl TetrusWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(cols: u16, rows: u16) -> Result<TetrusWasm, JsValue> {
        let backend = TestBackend::new(cols, rows);
        let mut terminal = Terminal::new(backend)
            .map_err(|e| JsValue::from_str(&format!("Failed to init terminal: {e}")))?;

        let mut game = tui::Game::new();
        let _ = game.draw(&mut terminal);

        Ok(Self { game, terminal })
    }

    pub fn tick(&mut self) -> String {
        self.game.update();
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }

    pub fn handle_key(&mut self, key: &str, code: &str) -> String {
        if let Some(event) = parse_web_key(key, code) {
            self.game.handle_key_event(event);
        }
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }

    pub fn resize(&mut self, cols: u16, rows: u16) -> String {
        let _ = self.terminal.resize(Rect::new(0, 0, cols, rows));
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }

    pub fn render(&mut self) -> String {
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }
}
