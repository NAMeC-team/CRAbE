use ratatui::layout::Constraint::{Fill, Length};
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

pub struct ChargeWidget {
    pub charge: bool,
}

impl Widget for ChargeWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut text = Text::default().fg(if self.charge { Color::Yellow } else { Color::DarkGray });

        text.lines.push(Line::from("    █    "));
        text.lines.push(Line::from("   █░█   "));
        text.lines.push(Line::from("  █░ ░█  "));
        text.lines.push(Line::from(" █░ ! ░█ "));
        text.lines.push(Line::from("█░     ░█"));
        text.lines.push(Line::from("▀▀▀▀▀▀▀▀▀"));

        let controls = Text::from(Line::from("Charge (C)").fg(Color::White));

        let layout = Layout::default()
            .margin(1)
            .spacing(1)
            .direction(Direction::Vertical)
            .constraints(vec![Length(6), Fill(1)])
            .split(area);

        Paragraph::new(text).alignment(Alignment::Center).render(layout[0], buf);
        Paragraph::new(controls).alignment(Alignment::Center).render(layout[1], buf);
    }
}