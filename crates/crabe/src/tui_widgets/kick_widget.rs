use ratatui::layout::Constraint::{Fill, Length};
use crabe_framework::data::output::Kick;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

pub struct KickWidget {
    pub kick: Option<Kick>
}

impl Widget for KickWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut art = Text::default()
            .fg(if self.kick.is_none() { Color::DarkGray } else { Color::Yellow });
        match self.kick {
            None => {
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
            },
            Some(Kick::StraightKick { power: _ }) => {
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("░░░░░░░░░");
                art.push_line("▄▄▄▄▄▄▄▄▄");
                art.push_line("▀▀▀▀▀▀▀▀▀");
                art.push_line("░░░░░░░░░");
            },
            Some(Kick::ChipKick { power: _ }) => {
                art.push_line("████░░░░░");
                art.push_line("░████░░░░");
                art.push_line("░░████░░░");
                art.push_line("░░░████░░");
                art.push_line("░░░░████░");
                art.push_line("░░░░░████");
            }
        }
        let mut controls = Text::default();
        controls.push_line(Line::from("Chip kick (L)").fg(Color::White));
        controls.push_line(Line::from("Straight kick (K)").fg(Color::White));

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .spacing(1)
            .constraints(vec![Length(6), Fill(1)])
            .margin(1)
            .split(area);

        Paragraph::new(art).alignment(Alignment::Center).render(layout[0], buf);
        Paragraph::new(controls).alignment(Alignment::Center).render(layout[1], buf);
    }
}