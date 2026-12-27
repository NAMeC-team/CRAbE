use clap::Parser;
use crabe::keyboard_pipeline::KeyboardPipeline;
use crabe_framework::component::{Component, DecisionComponent, GuardComponent, OutputComponent, ToolComponent};
use crabe_framework::config::CommonConfig;
use crabe_framework::data::output::{Command, Feedback, FeedbackMap};
use crabe_framework::data::tool::ToolCommands;
use crabe_framework::data::world::World;
use crabe_guard::pipeline::{GuardConfig, GuardPipeline};
use crabe_io::keyboard::KeyboardConfig;
use crabe_io::pipeline::output::{OutputConfig, OutputPipeline};
use crabe_io::tool::{ToolConfig, ToolServer};
use log::LevelFilter;
use ratatui::crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui::layout::Constraint::{Fill, Length, Percentage};
use ratatui::layout::{Direction, Flex, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Block;
use ratatui::{crossterm, DefaultTerminal, Frame};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};
use ratatui::text::Text;
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerWidget};
use crabe::tui_widgets::{ChargeWidget, DisplayCommandWidget, DisplayFeedbackWidget, DribblerWidget, KickWidget, RotationWidget, SpeedWidget};

fn render(frame: &mut Frame, cmd: Command, fb: Feedback) {
    let vertical_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Length(12), Fill(1)])
        .spacing(0)
        .split(frame.area());

    let top_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![Length(20), Length(12), Length(20), Length(16), Length(16), Fill(1), Length(20), Length(24)])
        .split(vertical_layout[0]);

    let speed_widget = SpeedWidget { forward_speed: cmd.forward_velocity, left_speed: cmd.left_velocity };
    frame.render_widget(speed_widget, top_layout[0]);

    let charge_widget = ChargeWidget { charge: cmd.charge };
    frame.render_widget(charge_widget, top_layout[1]);

    let kick_widget = KickWidget { kick: cmd.kick };
    frame.render_widget(kick_widget, top_layout[2]);

    let dribbler_widget = DribblerWidget { dribbler: cmd.dribbler };
    frame.render_widget(dribbler_widget, top_layout[3]);

    let rotation_widget = RotationWidget { angular_velocity: cmd.angular_velocity };
    frame.render_widget(rotation_widget, top_layout[4]);

    // filler
    frame.render_widget(Text::default(), top_layout[5]);

    let display_fb_widget = DisplayFeedbackWidget { fb };
    frame.render_widget(display_fb_widget, top_layout[6]);

    let display_cmd_widget = DisplayCommandWidget { cmd };
    frame.render_widget(display_cmd_widget, top_layout[7].centered_vertically(Length(12)));

    let logs = TuiLoggerWidget::default()
        .block(Block::bordered().title("Logs"))
        .style_error(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
        .style_warn(Style::default().fg(Color::Yellow))
        .style_info(Style::default().fg(Color::Green))
        .style_debug(Style::default().fg(Color::Blue))
        .style_trace(Style::default().fg(Color::DarkGray))
        .output_separator(':')
        .output_timestamp(Some("%H:%M:%S".to_string()))
        .output_level(Some(TuiLoggerLevelOutput::Abbreviated))
        .output_target(true)
        .output_file(false)
        .output_line(false);

    frame.render_widget(logs, vertical_layout[1]);
}

/// Handles keypress from the terminal.
/// Meant to be run in a separate thread and sets `running` to false when CTRL+C is pressed.
/// Can be used for terminal-display controls.
/// Forwards all other events to the channel, meant for application-level controls.
pub fn keypress_handler(send_keypress: mpsc::Sender<crossterm::event::Event>, running: Arc<AtomicBool>) {
    while running.load(Ordering::Relaxed) {
        // boilerplate : read event or try again
        let Ok(event) = crossterm::event::poll(Duration::from_millis(10)) else { continue; };
        if !event { continue; };
        let Ok(event) = crossterm::event::read() else { continue; };
        if let Event::Key(key) = event {
            match (key.code, key.modifiers) {
                // stop everything on CTRL+C
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                    running.store(false, Ordering::Relaxed);
                }
                // forward the rest through the channel
                (_, _) => {
                    send_keypress.send(event).expect("Failed to send keypress through mpsc channel");
                }
            }
        }
    }
}

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(flatten)]
    #[command(next_help_heading = "Common")]
    pub common: CommonConfig,

    #[command(flatten)]
    #[command(next_help_heading = "Tool")]
    pub tool_config: ToolConfig,

    #[command(flatten)]
    #[command(next_help_heading = "Guard")]
    pub guard_config: GuardConfig,

    #[command(flatten)]
    #[command(next_help_heading = "Output")]
    pub output_config: OutputConfig,

    #[command(flatten)]
    #[command(next_help_heading = "Control")]
    pub keyboard_config: KeyboardConfig,
}

#[derive(Default)]
pub struct SystemBuilder {
    decision_component: Option<Box<dyn DecisionComponent>>,
    tool_component: Option<Box<dyn ToolComponent>>,
    guard_component: Option<Box<dyn GuardComponent>>,
    output_component: Option<Box<dyn OutputComponent>>,
    terminal_component: Option<DefaultTerminal>,
    send_keyevent_channel: Option<Sender<crossterm::event::Event>>,
    controlled_id: Option<u8>,
    world: Option<World>,
}

impl SystemBuilder {
    fn decision_component(mut self, decision: impl DecisionComponent + 'static) -> Self {
        self.decision_component = Some(Box::new(decision));
        self
    }

    fn tool_component(mut self, tool: impl ToolComponent + 'static) -> Self {
        self.tool_component = Some(Box::new(tool));
        self
    }

    fn guard_component(mut self, guard: impl GuardComponent + 'static) -> Self {
        self.guard_component = Some(Box::new(guard));
        self
    }

    fn output_component(mut self, output: impl OutputComponent + 'static) -> Self {
        self.output_component = Some(Box::new(output));
        self
    }

    fn terminal_component(mut self, terminal: DefaultTerminal, send: Sender<crossterm::event::Event>) -> Self {
        self.terminal_component = Some(terminal);
        self.send_keyevent_channel = Some(send);
        self
    }

    fn controlled_id_parameter(mut self, controlled_id: u8) -> Self {
        self.controlled_id = Some(controlled_id);
        self
    }

    fn world(mut self, world: World) -> Self {
        self.world = Some(world);
        self
    }

    fn build(self) -> System {
        let running = Arc::new(AtomicBool::new(true));
        let running_ctrlc = Arc::clone(&running);
        let send_keyevent_channel = self.send_keyevent_channel.expect("missing send terminal key event channel");
        let handle = thread::spawn(move || keypress_handler(send_keyevent_channel, running_ctrlc));

        System {
            decision_component: self.decision_component.expect("missing decision component"),
            tool_component: self.tool_component.expect("missing tool component"),
            guard_component: self.guard_component.expect("missing guard component"),
            output_component: self.output_component.expect("missing output component"),
            running,
            world: self.world.expect("missing world"),
            terminal: self.terminal_component.expect("missing ratatui terminal"),
            controlled_id: self.controlled_id.expect("missing controlled robot id"),
            tui_keypress_handle: handle,
        }
    }
}

pub struct System {
    decision_component: Box<dyn DecisionComponent>,
    tool_component: Box<dyn ToolComponent>,
    guard_component: Box<dyn GuardComponent>,
    output_component: Box<dyn OutputComponent>,
    running: Arc<AtomicBool>,
    world: World,
    terminal: DefaultTerminal,
    controlled_id: u8,
    tui_keypress_handle: thread::JoinHandle<()>,
}


impl System {
    // TODO: Use refresh rate
    pub fn run(&mut self, _refresh_rate: Duration) -> std::io::Result<()> {
        let mut cmd: Option<Command> = None;
        let mut feedback: FeedbackMap = Default::default();
        while self.running.load(Ordering::SeqCst) {

            let timer = Instant::now();

            let (mut command_map, mut tool_data) = self.decision_component.step(&self.world);
            self.tool_component
                .step(&mut self.world, &mut tool_data, &mut command_map);
            self.guard_component
                .step(&mut self.world, &mut command_map, &mut ToolCommands);

            cmd = command_map.get(&self.controlled_id).cloned();

            feedback = self.output_component.step(command_map, ToolCommands);
            // info!("Execution time : {} μs", &timer.elapsed().as_micros());
            let elapsed = timer.elapsed();
            if elapsed < _refresh_rate {
                let sleep_time = Duration::from(_refresh_rate - elapsed);
                thread::sleep(sleep_time);
            }

            let dummy_fb: Feedback = Feedback { has_ball: false, voltage: 0.0 };
            self.terminal.draw(|f| render(f, cmd.unwrap(), dummy_fb))?;

            // info!("Actual refresh time : {} μs", &timer.elapsed().as_micros());

        }

        Ok(())
    }

    pub fn close(self) {
        self.decision_component.close();
        self.guard_component.close();
        self.output_component.close();
        self.tool_component.close();
        self.tui_keypress_handle.join().unwrap();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let (send, recv): (Sender<crossterm::event::Event>, Receiver<crossterm::event::Event>) = mpsc::channel();

    let cli = Cli::parse();
    tui_logger::init_logger(LevelFilter::Info)?;
    tui_logger::set_env_filter_from_env(Some("CRABE_LOG_LEVEL"));

    let controlled_id = cli.keyboard_config.robot_id;

    let mut system = SystemBuilder::default()
        .world(World::with_config(&cli.common))
        .decision_component(KeyboardPipeline::with_config(cli.keyboard_config, recv))
        .tool_component(ToolServer::with_config(cli.tool_config, &cli.common))
        .guard_component(GuardPipeline::with_config(cli.guard_config, &cli.common))
        .output_component(OutputPipeline::with_config(cli.output_config, &cli.common))
        .terminal_component(terminal, send)
        .controlled_id_parameter(controlled_id)
        .build();

    system.run(Duration::from_millis(16))?;
    system.close();

    ratatui::restore();
    Ok(())
}