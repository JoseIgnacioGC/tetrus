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
    quit_requested: bool,
    started_mode: Option<String>,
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

        Ok(Self {
            game,
            terminal,
            quit_requested: false,
            started_mode: None,
        })
    }

    pub fn tick(&mut self) -> String {
        self.game.update();
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }

    pub fn handle_key(&mut self, key: &str, code: &str) -> String {
        let was_playing = self.game.is_playing();
        if let Some(event) = parse_web_key(key, code) {
            if self.game.handle_key_event(event) {
                self.quit_requested = true;
            }
        }
        if !was_playing && self.game.is_playing() {
            self.started_mode = Some(self.game.active_mode_name().to_string());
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

    pub fn take_quit_signal(&mut self) -> bool {
        let signal = self.quit_requested;
        self.quit_requested = false;
        signal
    }

    pub fn take_started_mode(&mut self) -> Option<String> {
        self.started_mode.take()
    }

    pub fn is_entering_initials(&self) -> bool {
        self.game.is_entering_initials()
    }

    pub fn reset_to_menu(&mut self) -> String {
        self.quit_requested = false;
        self.started_mode = None;
        self.game.reset_to_menu();
        let _ = self.game.draw(&mut self.terminal);
        buffer_to_ansi(self.terminal.backend().buffer())
    }

    pub fn set_scores_json(&mut self, json: &str) -> bool {
        #[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
        {
            return crate::scores::set_web_scores_json(json);
        }
        #[cfg(not(all(not(feature = "vhs"), target_arch = "wasm32")))]
        {
            let _ = json;
            false
        }
    }

    pub fn take_saved_score_json(&mut self) -> Option<String> {
        #[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
        {
            return crate::scores::take_web_saved_score_json();
        }
        #[cfg(not(all(not(feature = "vhs"), target_arch = "wasm32")))]
        {
            None
        }
    }
}
