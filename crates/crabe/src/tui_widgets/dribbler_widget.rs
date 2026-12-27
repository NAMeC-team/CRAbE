use ratatui::layout::Constraint::{Fill, Length};
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use crabe_guard::constant::MAX_DRIBBLER;

pub struct DribblerWidget {
    pub dribbler: f32
}

impl Widget for DribblerWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut text = Text::default();
        let hollow = "○○○○○";
        let filled = "●●●●●";
        for _ in 0..(self.dribbler.div_euclid(80.) as i32 + 1) {
            text.push_line(Line::from(filled));
        }

        let remaining = (MAX_DRIBBLER - self.dribbler).div_euclid(80.) as i32;
        for _ in 0..remaining {
            text.push_line(Line::from(hollow));
        }

        text.lines.reverse(); // filled at the bottom, hollow at the top

        let mut controls = Text::from("Dribbler");
        controls.push_line("(P / M)");

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .spacing(1)
            .margin(1)
            .constraints(vec![Length(5), Fill(1)])
            .split(area);

        Paragraph::new(text).alignment(Alignment::Center).render(layout[0], buf);
        Paragraph::new(controls).alignment(Alignment::Center).render(layout[1], buf);
    }
}
