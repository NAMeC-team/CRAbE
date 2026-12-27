use ratatui::layout::Constraint::{Fill, Length};
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

pub struct RotationWidget {
    pub angular_velocity: f32
}

impl Widget for RotationWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut right_arrow = Text::default()
            .fg(if self.angular_velocity < -0.01 { Color::Green } else { Color::DarkGray });
        right_arrow.push_line("⠀⠀⠀⡀⠀⠀");
        right_arrow.push_line("⣤⣤⣤⣿⣦⡀");
        right_arrow.push_line("⠛⠛⠛⣿⠟⠁");
        right_arrow.push_line("⠀⠀⠀⠁⠀⠀");

        let mut left_arrow = Text::default()
            .fg(if self.angular_velocity > 0.01 { Color::Green } else { Color::DarkGray });
        left_arrow.push_line("⠀⠀⢀⠀⠀⠀");
        left_arrow.push_line("⢀⣴⣿⣤⣤⣤");
        left_arrow.push_line("⠈⠻⣿⠛⠛⠛");
        left_arrow.push_line("   ⠁⠀  ");

        let mut controls = Text::from("Rotate")
            .alignment(Alignment::Center)
            .fg(Color::White);
        controls.push_line("(CTRL + ◀︎/▶︎)");
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![Length(4), Fill(1)])
            .spacing(1)
            .margin(1)
            .split(area);

        let arrows_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Fill(1), Fill(1)])
            .spacing(1)
            .split(layout[0]);

        Paragraph::new(left_arrow).render(arrows_layout[0], buf);
        Paragraph::new(right_arrow).render(arrows_layout[1], buf);
        Paragraph::new(controls).render(layout[1], buf);
    }
}