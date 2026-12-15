use crate::modes::GameMode;
use crate::utils::wasm_event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    macros::{constraint, span},
    style::Stylize,
    text::{Line, Text},
    widgets::Widget,
};
use strum::{EnumCount, IntoStaticStr, VariantArray};

#[derive(Default, PartialEq, Eq)]
pub enum MenuState {
    #[default]
    Pass,
    EnterGame(GameMode),
    Brake,
}

#[derive(PartialEq, Eq, Default)]
pub enum MenuScreen {
    #[default]
    Main,
    LearnMoves,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray, EnumCount, IntoStaticStr)]
pub enum MainMenuOption {
    #[strum(serialize = "endless")]
    Endless,
    #[strum(serialize = "40 lines")]
    Sprint40,
    #[strum(serialize = "blitz")]
    Blitz,
    #[strum(serialize = "learn moves")]
    LearnMoves,
    #[strum(serialize = "quit")]
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray, EnumCount, IntoStaticStr)]
pub enum LearnMovePreset {
    #[strum(serialize = "T-Spin Double Setup")]
    TSpinDouble,
    #[strum(serialize = "T-Spin Triple Setup")]
    TSpinTriple,
    #[strum(serialize = "Quad Clear Setup")]
    QuadClear,
    #[strum(serialize = "L-Spin Setup")]
    LSpin,
    #[strum(serialize = "J-Spin Setup")]
    JSpin,
    #[strum(serialize = "S-Spin Setup")]
    SSpin,
    #[strum(serialize = "Z-Spin Setup")]
    ZSpin,
}

impl LearnMovePreset {
    pub fn create_grid(&self) -> crate::board::Grid {
        match self {
            Self::TSpinDouble => crate::board::presets::t_spin_double(),
            Self::TSpinTriple => crate::board::presets::t_spin_triple(),
            Self::QuadClear => crate::board::presets::quad_clear(),
            Self::LSpin => crate::board::presets::l_spin(),
            Self::JSpin => crate::board::presets::j_spin(),
            Self::SSpin => crate::board::presets::s_spin(),
            Self::ZSpin => crate::board::presets::z_spin(),
        }
    }

    pub const fn pieces(&self) -> &'static [crate::blocks::Block] {
        match self {
            Self::TSpinDouble | Self::TSpinTriple => &[crate::blocks::Block::T],
            Self::QuadClear => &[crate::blocks::Block::I],
            Self::LSpin => &[crate::blocks::Block::L],
            Self::JSpin => &[crate::blocks::Block::J],
            Self::SSpin => &[crate::blocks::Block::S],
            Self::ZSpin => &[crate::blocks::Block::Z],
        }
    }
}

pub struct MenuWidget<'a> {
    title: Line<'a>,
    option_index: usize,
    screen: MenuScreen,
    learn_moves_index: usize,
    gravity: usize,
}

impl<'a> MenuWidget<'a> {
    pub fn new(title: Line<'a>) -> Self {
        Self {
            title,
            option_index: 0,
            screen: MenuScreen::Main,
            learn_moves_index: 1,
            gravity: 1,
        }
    }

    pub fn handle_key_event(&mut self, event: KeyEvent) -> MenuState {
        match self.screen {
            MenuScreen::Main => {
                let options_len = MainMenuOption::COUNT;
                match event.code {
                    KeyCode::Up => {
                        self.option_index = (self.option_index + options_len - 1) % options_len;
                        MenuState::Pass
                    }
                    KeyCode::Down => {
                        self.option_index = (self.option_index + 1) % options_len;
                        MenuState::Pass
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        match MainMenuOption::VARIANTS[self.option_index] {
                            MainMenuOption::Endless => MenuState::EnterGame(GameMode::Endless),
                            MainMenuOption::Sprint40 => MenuState::EnterGame(GameMode::Sprint40),
                            MainMenuOption::Blitz => MenuState::EnterGame(GameMode::Blitz),
                            MainMenuOption::LearnMoves => {
                                self.screen = MenuScreen::LearnMoves;
                                self.learn_moves_index = 1;
                                MenuState::Pass
                            }
                            MainMenuOption::Quit => MenuState::Brake,
                        }
                    }
                    KeyCode::Esc => MenuState::Brake,
                    _ => MenuState::Pass,
                }
            }
            MenuScreen::LearnMoves => {
                let total_len = 1 + LearnMovePreset::COUNT + 1;
                match event.code {
                    KeyCode::Up => {
                        self.learn_moves_index =
                            (self.learn_moves_index + total_len - 1) % total_len;
                        MenuState::Pass
                    }
                    KeyCode::Down => {
                        self.learn_moves_index = (self.learn_moves_index + 1) % total_len;
                        MenuState::Pass
                    }
                    KeyCode::Left => {
                        if self.learn_moves_index == 0 {
                            if self.gravity > 0 {
                                self.gravity -= 1;
                            }
                            MenuState::Pass
                        } else {
                            self.screen = MenuScreen::Main;
                            MenuState::Pass
                        }
                    }
                    KeyCode::Right => {
                        if self.learn_moves_index == 0 && self.gravity < 20 {
                            self.gravity += 1;
                        }
                        MenuState::Pass
                    }
                    KeyCode::Esc => {
                        self.screen = MenuScreen::Main;
                        MenuState::Pass
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if self.learn_moves_index == 0 {
                            MenuState::Pass
                        } else if self.learn_moves_index <= LearnMovePreset::COUNT {
                            let preset = &LearnMovePreset::VARIANTS[self.learn_moves_index - 1];
                            MenuState::EnterGame(GameMode::LearnMoves {
                                grid: preset.create_grid(),
                                starting_pieces: preset.pieces(),
                                gravity: self.gravity,
                            })
                        } else {
                            self.screen = MenuScreen::Main;
                            MenuState::Pass
                        }
                    }
                    _ => MenuState::Pass,
                }
            }
        }
    }
}

impl<'a> Widget for &mut MenuWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if self.screen == MenuScreen::LearnMoves {
            let total_options = 1 + LearnMovePreset::COUNT + 1;
            let max_visible = (area.height.saturating_sub(6) as usize).max(4);
            let scroll_offset = if self.learn_moves_index >= max_visible {
                self.learn_moves_index - max_visible + 1
            } else {
                0
            };
            let end_offset = (scroll_offset + max_visible).min(total_options);

            let mut menu_text = Text::from(self.title.clone());
            menu_text.push_line(Line::raw(""));
            menu_text.push_line(Line::from("LEARN MOVES".bold()).centered());
            menu_text.push_line(Line::raw(""));

            if scroll_offset > 0 {
                menu_text.push_line(Line::from("▲".dim()).centered());
            }

            for i in scroll_offset..end_offset {
                let is_selected = i == self.learn_moves_index;
                if i == 0 {
                    let text = format!("gravity {}", self.gravity);
                    if is_selected {
                        menu_text.push_line(span!("- {} -", text).green().bold());
                    } else {
                        menu_text.push_line(Line::from(text));
                    }
                    menu_text.push_line(Line::raw(""));
                } else if i <= LearnMovePreset::COUNT {
                    let option_name: &'static str = (&LearnMovePreset::VARIANTS[i - 1]).into();
                    if is_selected {
                        menu_text.push_line(span!("- {} -", option_name).green().bold());
                    } else {
                        menu_text.push_line(Line::from(option_name));
                    }
                } else if is_selected {
                    menu_text.push_line(
                        Line::from(vec![
                            span!("- ").green().bold(),
                            span!("[←]").cyan().bold(),
                            span!(" back -").green().bold(),
                        ])
                        .centered(),
                    );
                } else {
                    menu_text.push_line(
                        Line::from(vec![span!("[←]").cyan(), span!(" back")]).centered(),
                    );
                }
            }

            if end_offset < total_options {
                menu_text.push_line(Line::from("▼".dim()).centered());
            }

            let lines_count = menu_text.lines.len() as u16;
            let centered_area = area.centered_vertically(constraint!(== lines_count));
            menu_text.centered().render(centered_area, buf);
            return;
        }

        let mut menu_text = Text::from(self.title.clone());
        menu_text.push_line(Line::raw(""));

        for (i, option) in MainMenuOption::VARIANTS.iter().enumerate() {
            let name: &'static str = option.into();
            if i == self.option_index {
                menu_text.push_line(span!("- {} -", name).green().bold());
            } else {
                menu_text.push_line(Line::from(name));
            }
        }

        let lines_count = menu_text.lines.len() as u16;
        let centered_area = area.centered_vertically(constraint!(== lines_count));
        menu_text.centered().render(centered_area, buf);
    }
}
