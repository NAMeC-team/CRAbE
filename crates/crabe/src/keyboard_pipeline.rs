use crabe_framework::component::{Component, DecisionComponent};
use crabe_framework::data::output::{Command, CommandMap, Kick};
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;
use crabe_io::keyboard::KeyboardConfig;
use ratatui::crossterm;
use ratatui::crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use std::sync::mpsc;
use log::info;
use crabe_guard::constant::MAX_DRIBBLER;

pub struct KeyboardPipeline {
    controlled_id: u8,
    command: Command,
    key_event_channel: mpsc::Receiver<crossterm::event::Event>,
}

impl KeyboardPipeline {
    pub fn with_config(cfg: KeyboardConfig, key_event_channel: mpsc::Receiver<Event>) -> impl DecisionComponent {
        KeyboardPipeline {
            controlled_id: cfg.robot_id,
            command: Default::default(),
            key_event_channel
        }
    }
}


impl DecisionComponent for KeyboardPipeline {
    fn step(&mut self, _: &World) -> (CommandMap, ToolData) {
        // only process if an event is available
        if let Ok(event) =  self.key_event_channel.try_recv() {
            if let Event::Key(key) = event {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Left if key.modifiers == KeyModifiers::CONTROL => self.command.angular_velocity += 0.1,
                        KeyCode::Right if key.modifiers == KeyModifiers::CONTROL => self.command.angular_velocity -= 0.1,
                        KeyCode::Up => self.command.forward_velocity += 0.1,
                        KeyCode::Down => self.command.forward_velocity -= 0.1,
                        KeyCode::Left => self.command.left_velocity += 0.1,
                        KeyCode::Right => self.command.left_velocity -= 0.1,
                        KeyCode::Char(' ') => {
                            self.command.forward_velocity = 0.;
                            self.command.left_velocity = 0.;
                            self.command.angular_velocity = 0.;
                        },
                        KeyCode::Char('p') => self.command.dribbler = (self.command.dribbler + 10.).min(MAX_DRIBBLER),
                        KeyCode::Char('m') => self.command.dribbler = (self.command.dribbler - 10.).max(-MAX_DRIBBLER),
                        KeyCode::Char('c') => self.command.charge = !self.command.charge,
                        KeyCode::Char('k') => self.command.kick = match self.command.kick {
                            None | Some(Kick::ChipKick {power: _}) => Some(Kick::StraightKick { power: 4. }),
                            _ => None
                        },
                        KeyCode::Char('l') => self.command.kick = match self.command.kick {
                            None | Some(Kick::StraightKick { power: _}) => Some(Kick::ChipKick { power: 4. }),
                            _ => None
                        },
                        _ => {}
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