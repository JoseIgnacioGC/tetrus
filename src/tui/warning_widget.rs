use ratatui::{
    buffer::Buffer,
    layout::{Margin, Rect},
    macros::span,
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::{Block, Clear, Widget},
};

use crate::{
    colors::ORANGE,
    constants::{MIN_TERMINAL_HEIGHT, MIN_TERMINAL_WIDTH},
};

pub struct WarningWidget;

impl WarningWidget {
    pub fn new() -> Self {
        Self
    }
}

impl Widget for &WarningWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width >= MIN_TERMINAL_WIDTH && area.height >= MIN_TERMINAL_HEIGHT {
            return;
        }

        let border_block = Block::bordered()
            .border_style(Color::Rgb(180, 80, 80))
            .title(span!(" WARNING ").red().bold());

        border_block.render(area, buf);

        let mut lines = Vec::new();
        lines.push(Line::from("Expand your window".red().bold()));

        if area.width < MIN_TERMINAL_WIDTH {
            let diff = MIN_TERMINAL_WIDTH - area.width;
            let width_color = if diff <= 4 { ORANGE } else { Color::Red };
            lines.push(Line::from(vec![
                span!("width ").dim().bold(),
                span!("is ").dim(),
                span!("{}", area.width).fg(width_color).bold(),
                span!(" should be ").dim(),
                span!("≥ {}", MIN_TERMINAL_WIDTH).green().bold(),
            ]));
        }

        if area.height < MIN_TERMINAL_HEIGHT {
            let diff = MIN_TERMINAL_HEIGHT - area.height;
            let height_color = if diff <= 3 { ORANGE } else { Color::Red };
            lines.push(Line::from(vec![
                span!("height ").dim().bold(),
                span!("is ").dim(),
                span!("{}", area.height).fg(height_color).bold(),
                span!(" should be ").dim(),
                span!("≥ {}", MIN_TERMINAL_HEIGHT).green().bold(),
            ]));
        }

        let modal_width = 34.min(area.width.saturating_sub(2));
        let modal_height = ((lines.len() as u16) + 2).min(area.height.saturating_sub(2));

        if modal_width >= 12 && modal_height >= 3 {
            let modal_x = area.right().saturating_sub(modal_width + 1);
            let modal_y = area.bottom().saturating_sub(modal_height + 1);
            let modal_area = Rect::new(modal_x, modal_y, modal_width, modal_height);

            let modal_block = Block::bordered().border_style(Color::Rgb(180, 80, 80));
            let inner_area = modal_area.inner(Margin::new(1, 1));

            Clear.render(modal_area, buf);
            modal_block.render(modal_area, buf);
            Text::from(lines).render(inner_area, buf);
        }
    }
}
