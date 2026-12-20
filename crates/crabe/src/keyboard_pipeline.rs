use std::time::Duration;
use ratatui::crossterm;
use ratatui::crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use crabe_framework::component::{Component, DecisionComponent};
use crabe_framework::data::output::{Command, CommandMap, Kick};
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;
use crabe_io::keyboard::KeyboardConfig;

pub struct KeyboardPipeline {
    controlled_id: u8,
    command: Command
}

impl KeyboardPipeline {
    pub fn with_config(cfg: KeyboardConfig) -> impl DecisionComponent {
        KeyboardPipeline {
            controlled_id: cfg.robot_id,
            command: Default::default(),
        }
    }
}


impl DecisionComponent for KeyboardPipeline {
    fn step(&mut self, _: &World) -> (CommandMap, ToolData) {
        if let Ok(event_available) = crossterm::event::poll(Duration::from_millis(5)) && event_available {
            if let Ok(event) =  crossterm::event::read() {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Up => self.command.forward_velocity += 0.1,
                            KeyCode::Down => self.command.forward_velocity -= 0.1,
                            KeyCode::Left => self.command.left_velocity += 0.1,
                            KeyCode::Right => self.command.left_velocity -= 0.1,
                            KeyCode::Char(' ') => {
                                self.command.forward_velocity = 0.;
                                self.command.left_velocity = 0.;
                            },
                            KeyCode::Char('c') => self.command.charge = !self.command.charge,
                            KeyCode::Char('e') => self.command.kick = Some(Kick::StraightKick { power: 4. }),
                            KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => {

                            }
                            _ => {}
                        }
                    } else if key.kind == KeyEventKind::Release {
                        match key.code {
                            KeyCode::Char('c') => self.command.kick = None,
                            _ => {}
                        }
                    }
                }
            }
        }
        let mut map = CommandMap::default();
        map.insert(self.controlled_id, self.command.clone());
        (map, ToolData::default())
    }
}

impl Component for KeyboardPipeline {
    fn close(self) {}
}