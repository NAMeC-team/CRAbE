use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use std::collections::HashMap;

const COLOR_ORANGE: Color = Color::Rgb(255, 127, 0);

pub struct SpeedWidget {
    pub forward_speed: f32,
    pub left_speed: f32,
}

#[derive(Eq, PartialEq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
    DiagUpLeft,
    DiagDownLeft,
    DiagUpRight,
    DiagDownRight,
}

fn speed_to_color(speed: f32) -> Color {
    match speed {
        s if s >= 2.0 => COLOR_ORANGE,
        s if s >= 1.0 => Color::Yellow,
        s if s > 0.01 => Color::Green,
        _ => Color::DarkGray
    }
}

fn direction_colors(forward_speed: f32, left_speed: f32) -> HashMap<Direction, Color> {
    let mut map = HashMap::new();

    map.insert(Direction::Up, speed_to_color(forward_speed));
    map.insert(Direction::Down, speed_to_color(-forward_speed));
    map.insert(Direction::Left, speed_to_color(left_speed));
    map.insert(Direction::Right, speed_to_color(-left_speed));

    map.insert(Direction::DiagUpLeft, speed_to_color(forward_speed.max(left_speed)));
    map.insert(Direction::DiagUpRight, speed_to_color(forward_speed.max(-left_speed)));
    map.insert(Direction::DiagDownLeft, speed_to_color((-forward_speed).max(left_speed)));
    map.insert(Direction::DiagDownRight, speed_to_color((-forward_speed).max(-left_speed)));

    map
}


impl Widget for SpeedWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let dir_colors = direction_colors(self.forward_speed, self.left_speed);

        let top_dpad_lines = [
            Line::from("    ╔═══╗    "),
            Line::from("    ║╔═╗║    "),
            Line::from("    ║║ ║║    "),
        ].map(|s| s.fg(dir_colors[&Direction::Up])).to_vec();

        let bottom_dpad_lines = [
            Line::from("    ║║ ║║    "),
            Line::from("    ║╚═╝║    "),
            Line::from("    ╚═══╝    "),
        ].map(|s| s.fg(dir_colors[&Direction::Down])).to_vec();

        let left_dpad_line4 = Span::from("╔═══").fg(dir_colors[&Direction::Left]);

        let upleft_conn = Span::from("╝").fg(dir_colors[&Direction::DiagUpLeft]);
        let up_dpad_bottomline = Span::from("╨─╨").fg(dir_colors[&Direction::Up]);
        let upright_conn = Span::from("╚").fg(dir_colors[&Direction::DiagUpRight]);
        let right_dpad_line4 = Span::from("═══╗").fg(dir_colors[&Direction::Right]);

        let dpad_line4 = Line::from(vec![
            left_dpad_line4, upleft_conn, up_dpad_bottomline, upright_conn, right_dpad_line4
        ]);

        let dpad_line5 = Line::from(vec![
            Span::from("║╔══╡").fg(dir_colors[&Direction::Left]),
            Span::from("   "),
            Span::from("╞══╗║").fg(dir_colors[&Direction::Right]),
        ]);

        let dpad_line6 = Line::from(vec![
            Span::from("║╚══╡").fg(dir_colors[&Direction::Left]),
            Span::from("   "),
            Span::from("╞══╝║").fg(dir_colors[&Direction::Right]),
        ]);

        let left_dpad_line7 = Span::from("╚═══").fg(dir_colors[&Direction::Left]);
        let downleft_conn = Span::from("╗").fg(dir_colors[&Direction::DiagDownLeft]);
        let down_dpad_topline = Span::from("╥─╥").fg(dir_colors[&Direction::Down]);
        let downright_conn = Span::from("╔").fg(dir_colors[&Direction::DiagDownRight]);
        let right_dpad_line7 = Span::from("═══╝").fg(dir_colors[&Direction::Right]);

        let dpad_line7 = Line::from(vec![
            left_dpad_line7, downleft_conn, down_dpad_topline, downright_conn, right_dpad_line7
        ]);

        let mut text = Text::from(top_dpad_lines);
        text.lines.push(dpad_line4);
        text.lines.push(dpad_line5);
        text.lines.push(dpad_line6);
        text.lines.push(dpad_line7);
        text.lines.extend(bottom_dpad_lines);

        text.lines.push(Line::from(format!("Forward velocity : {:.3}", self.forward_speed)));
        text.lines.push(Line::from(format!("   Left velocity : {:.3}", self.left_speed)));

        let block = Block::default()
            .borders(Borders::ALL);

        Paragraph::new(text).block(block).render(area, buf)
    }
}