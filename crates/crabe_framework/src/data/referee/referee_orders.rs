use nalgebra::Point2;
use serde::Serialize;
use crate::config::CommonConfig;
use crate::data::referee::event::GameEvent;
use crate::data::referee::Referee;
use crate::data::world::game_state::{GameState, RunningState, StoppedState};

/// Retains information sent by the game controller
/// to both teams, about the current game state,
/// the maximum speed allowed
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RefereeOrders {
    /// Current game state
    pub state: GameState,
    /// Latest event that occurred on the field
    pub event: Option<GameEvent>,
    /// Maximum speed limit authorized for all robots
    /// Unit is in meters per second (m/s)
    pub speed_limit: f32,
    /// Minimum distance to stay away from the ball
    /// There might not be any distance required, for example
    /// during a normal running state. In that case,
    /// it will be set to 0.
    pub min_dist_from_ball: f64,
    /// The last designated position for a ball placement event
    /// If no ball placement is required, this field is set to None
    pub designated_position: Option<Point2<f64>>,
}

const MAX_SPEED_HALTED: f32 = 0.;
const MAX_SPEED_STOPPED: f32 = 1.5;
//TODO: use MAX_LINEAR constant ? (can't because of circular dependency
// between crabe_framework and crabe_guard)
const MAX_SPEED_RUNNING: f32 = 6.; // Arbitrary value, not defined by the rulebook
const MIN_DIST_FROM_BALL_STOPPED: f64 = 1.5;

impl RefereeOrders {
    pub fn new(common_config: &CommonConfig) -> Self {
        let mut state = GameState::Running(RunningState::Run);
        let mut speed_limit = MAX_SPEED_RUNNING;

        if common_config.gc {
            // this way, we can see if our robots move directly
            // if robot behaviours are properly coded, this shouldn't pose a problem
            state = GameState::Stopped(StoppedState::Stop);
            speed_limit = Self::get_speed_limit_during(state);
        }

        RefereeOrders {
            state,
            event: None,
            speed_limit,
            min_dist_from_ball: 0.0,
            designated_position: None,
        }

    }

    /// Get the maximum speed authorized during a given game state
    /// There are no specific speed limits for certain events,
    /// such as a penalty.
    /// Speed limits are only defined for three main types of game states
    fn get_speed_limit_during(game_state: GameState) -> f32 {
        match game_state {
            GameState::Halted(_) => MAX_SPEED_HALTED,
            GameState::Stopped(_) => MAX_SPEED_STOPPED,
            GameState::Running(_) => MAX_SPEED_RUNNING,
        }
    }
    
    /// Get the minimum distance our robots have to stay away
    /// from the ball during a given state
    fn get_min_dist_from_ball_during(game_state: GameState) -> f64 {
        match game_state {
            GameState::Halted(_) => 0.,
            GameState::Stopped(_) => MIN_DIST_FROM_BALL_STOPPED,
            GameState::Running(_) => 0.,
        }
    }

    /// Updates the struct with the new information provided
    /// Convenience function to avoid having to create/drop similar objects
    pub fn update(&mut self, game_state: GameState, referee: &Referee, ball_ref_pos: Option<Point2<f64>>) {
        self.state = game_state;
        self.speed_limit = Self::get_speed_limit_during(game_state);
        self.min_dist_from_ball = Self::get_min_dist_from_ball_during(game_state);
        // dev note : this one is a bit weird
        // it's either this or putting lifetimes onto structs (notably on the `World` struct)
        self.event = match referee.game_events.last() {
            None => None,
            Some(ge_ref) => { Some(ge_ref.clone()) }
        };

        self.designated_position = ball_ref_pos;
    }
}