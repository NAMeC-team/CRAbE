use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use crabe_framework::data::output::{Command, Kick};

pub struct DisplayCommandWidget {
    pub cmd: Command
}

impl Widget for DisplayCommandWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut text = Text::from("");
        text.lines.push(Line::from(format!("        dx: {:.4}", self.cmd.forward_velocity)));
        text.lines.push(Line::from(format!("        dy: {:.4}", self.cmd.left_velocity)));
        text.lines.push(Line::from(format!("        dθ: {:.4}", self.cmd.angular_velocity)));
        text.lines.push(Line::from(format!("  dribbler: {:.1}", self.cmd.dribbler)));
        text.lines.push(Line::from(format!("    charge: {}", self.cmd.charge)));
        text.lines.push(Line::from(format!("      kick: {}", match self.cmd.kick {
            None => "None",
            Some(Kick::ChipKick {power: _}) => "Chip",
            Some(Kick::StraightKick {power: _}) => "Straight",
        })));

        let block = Block::default()
            .borders(Borders::ALL)
            .title("Output command");

        Paragraph::new(text).block(block).render(area, buf);
    }
}