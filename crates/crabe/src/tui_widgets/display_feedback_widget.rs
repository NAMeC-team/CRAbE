use crabe_framework::data::output::Feedback;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

pub struct DisplayFeedbackWidget {
    pub fb: Feedback
}

impl Widget for DisplayFeedbackWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut text = Text::from("");
        text.push_line(
            Line::from(format!("has_ball: {}", self.fb.has_ball))
                .bg(if self.fb.has_ball { Color::Green } else { Color::Reset })
        );
        text.push_line(
            Line::from(format!("voltage: {}", self.fb.voltage))
                .bg(if self.fb.voltage > 0. { Color::Green } else { Color::Reset })
        );
        
        let block = Block::default()
            .borders(Borders::ALL)
            .title("Feedback");

        Paragraph::new(text).block(block).render(area, buf);
    }
}