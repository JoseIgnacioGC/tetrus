pub mod blocks;
pub mod blocks_manager;
pub mod board;
pub mod colors;
pub mod constants;
pub mod scores;
pub mod tui;
pub mod utils;

use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier},
    Terminal,
};
use utils::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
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

fn parse_web_key(key: &str, code: &str) -> Option<KeyEvent> {
    let key_code = match code {
        "ArrowLeft" => KeyCode::Left,
        "ArrowRight" => KeyCode::Right,
        "ArrowUp" => KeyCode::Up,
        "ArrowDown" => KeyCode::Down,
        "Space" => KeyCode::Char(' '),
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Esc,
        "Backspace" => KeyCode::Backspace,
        "Tab" => KeyCode::Tab,
        _ => {
            if key.chars().count() == 1 {
                let c = key.chars().next().unwrap();
                KeyCode::Char(c)
            } else {
                match key {
                    "Left" | "ArrowLeft" => KeyCode::Left,
                    "Right" | "ArrowRight" => KeyCode::Right,
                    "Up" | "ArrowUp" => KeyCode::Up,
                    "Down" | "ArrowDown" => KeyCode::Down,
                    " " => KeyCode::Char(' '),
                    "Enter" => KeyCode::Enter,
                    "Escape" | "Esc" => KeyCode::Esc,
                    "Backspace" => KeyCode::Backspace,
                    "Tab" => KeyCode::Tab,
                    _ => return None,
                }
            }
        }
    };

    Some(KeyEvent {
        code: key_code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

fn buffer_to_ansi(buffer: &Buffer) -> String {
    let mut out =
        String::with_capacity(buffer.area.width as usize * buffer.area.height as usize * 4);
    out.push_str("\x1b[?25l\x1b[H");

    let mut current_fg = Color::Reset;
    let mut current_bg = Color::Reset;
    let mut current_modifier = Modifier::empty();

    for y in 0..buffer.area.height {
        out.push_str(&format!("\x1b[{};1H", y + 1));
        for x in 0..buffer.area.width {
            if let Some(cell) = buffer.cell((x, y)) {
                if cell.fg != current_fg {
                    current_fg = cell.fg;
                    append_fg_color(&mut out, cell.fg);
                }
                if cell.bg != current_bg {
                    current_bg = cell.bg;
                    append_bg_color(&mut out, cell.bg);
                }
                if cell.modifier != current_modifier {
                    current_modifier = cell.modifier;
                    append_modifier(&mut out, cell.modifier);
                }

                out.push_str(cell.symbol());
            }
        }
    }

    out.push_str("\x1b[0m");
    out
}

fn append_fg_color(out: &mut String, color: Color) {
    match color {
        Color::Reset => out.push_str("\x1b[39m"),
        Color::Black => out.push_str("\x1b[30m"),
        Color::Red => out.push_str("\x1b[31m"),
        Color::Green => out.push_str("\x1b[32m"),
        Color::Yellow => out.push_str("\x1b[33m"),
        Color::Blue => out.push_str("\x1b[34m"),
        Color::Magenta => out.push_str("\x1b[35m"),
        Color::Cyan => out.push_str("\x1b[36m"),
        Color::Gray => out.push_str("\x1b[37m"),
        Color::DarkGray => out.push_str("\x1b[90m"),
        Color::LightRed => out.push_str("\x1b[91m"),
        Color::LightGreen => out.push_str("\x1b[92m"),
        Color::LightYellow => out.push_str("\x1b[93m"),
        Color::LightBlue => out.push_str("\x1b[94m"),
        Color::LightMagenta => out.push_str("\x1b[95m"),
        Color::LightCyan => out.push_str("\x1b[96m"),
        Color::White => out.push_str("\x1b[97m"),
        Color::Rgb(r, g, b) => out.push_str(&format!("\x1b[38;2;{r};{g};{b}m")),
        Color::Indexed(i) => out.push_str(&format!("\x1b[38;5;{i}m")),
    }
}

fn append_bg_color(out: &mut String, color: Color) {
    match color {
        Color::Reset => out.push_str("\x1b[49m"),
        Color::Black => out.push_str("\x1b[40m"),
        Color::Red => out.push_str("\x1b[41m"),
        Color::Green => out.push_str("\x1b[42m"),
        Color::Yellow => out.push_str("\x1b[43m"),
        Color::Blue => out.push_str("\x1b[44m"),
        Color::Magenta => out.push_str("\x1b[45m"),
        Color::Cyan => out.push_str("\x1b[46m"),
        Color::Gray => out.push_str("\x1b[47m"),
        Color::DarkGray => out.push_str("\x1b[100m"),
        Color::LightRed => out.push_str("\x1b[101m"),
        Color::LightGreen => out.push_str("\x1b[102m"),
        Color::LightYellow => out.push_str("\x1b[103m"),
        Color::LightBlue => out.push_str("\x1b[104m"),
        Color::LightMagenta => out.push_str("\x1b[105m"),
        Color::LightCyan => out.push_str("\x1b[106m"),
        Color::White => out.push_str("\x1b[107m"),
        Color::Rgb(r, g, b) => out.push_str(&format!("\x1b[48;2;{r};{g};{b}m")),
        Color::Indexed(i) => out.push_str(&format!("\x1b[48;5;{i}m")),
    }
}

fn append_modifier(out: &mut String, modifier: Modifier) {
    if modifier.contains(Modifier::BOLD) {
        out.push_str("\x1b[1m");
    }
    if modifier.contains(Modifier::DIM) {
        out.push_str("\x1b[2m");
    }
    if modifier.contains(Modifier::ITALIC) {
        out.push_str("\x1b[3m");
    }
    if modifier.contains(Modifier::UNDERLINED) {
        out.push_str("\x1b[4m");
    }
    if modifier.contains(Modifier::REVERSED) {
        out.push_str("\x1b[7m");
    }
    if modifier.contains(Modifier::CROSSED_OUT) {
        out.push_str("\x1b[9m");
    }
}
