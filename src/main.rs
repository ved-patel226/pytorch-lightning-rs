mod poker;

use std::time::Instant;

use poker::actions::{ActionSpace, AgentAction};
use poker::env::PokerEnv;
use poker::state::Observation;

trait AgentPolicy {
    fn name(&self) -> &str;
    fn act(&mut self, observation: &Observation, action_space: &ActionSpace) -> AgentAction;
}

struct AlwaysCallAgent;

impl AgentPolicy for AlwaysCallAgent {
    fn name(&self) -> &str {
        "always_call"
    }

    fn act(&mut self, _observation: &Observation, _action_space: &ActionSpace) -> AgentAction {
        AgentAction::CheckOrCall
    }
}

struct AlwaysBetFiveToTenAgent {
    step: usize,
}

impl AlwaysBetFiveToTenAgent {
    fn new() -> Self {
        Self { step: 0 }
    }
}

impl AgentPolicy for AlwaysBetFiveToTenAgent {
    fn name(&self) -> &str {
        "always_bet_5_to_10"
    }

    fn act(&mut self, observation: &Observation, action_space: &ActionSpace) -> AgentAction {
        self.step += 1;
        let raise_by = if self.step.is_multiple_of(2) { 10 } else { 5 };
        let target_total = observation.current_bet + raise_by;

        if let Some(clamped) = action_space.clamp_raise_to(target_total) {
            return AgentAction::RaiseTo(clamped);
        }

        AgentAction::CheckOrCall
    }
}

fn run_agent_sim() -> Result<(), Box<dyn std::error::Error>> {
    let mut agents: [Box<dyn AgentPolicy>; 2] = [
        Box::new(AlwaysCallAgent),
        Box::new(AlwaysBetFiveToTenAgent::new()),
    ];

    let mut env = PokerEnv::new(agents[0].name().to_string(), agents[1].name().to_string(), 300)?;
    let mut hand_number = 1usize;
    let max_hands = 10_000usize;
    let mut wins = [0usize; 2];
    let mut total_actions = 0usize;

    let started_at = Instant::now();

    println!("Running quick 2-agent sim (max hands: {max_hands})");

    while !env.is_game_over() && hand_number <= max_hands {
        while !env.state.hand_over {
            let idx = env.state.acting_idx;
            let obs = env.acting_observation();
            let action_space = env.acting_action_space();
            let action = agents[idx].act(&obs, &action_space);

            env.step_agent(action)?;
            total_actions += 1;
        }

        if let Some(winner) = env.state.winner {
            wins[winner] += 1;
        }

        if env.is_game_over() {
            break;
        }

        if hand_number == max_hands {
            break;
        }

        env.rotate_button();
        env.start_new_hand()?;
        hand_number += 1;
    }

    let p0 = &env.state.players[0];
    let p1 = &env.state.players[1];
    let elapsed = started_at.elapsed();
    let hands_played = wins[0] + wins[1];
    let seconds = elapsed.as_secs_f64();
    let hands_per_sec = if seconds > 0.0 {
        hands_played as f64 / seconds
    } else {
        0.0
    };

    println!("\nSimulation done.");
    println!("Hands played: {}", hands_played);
    println!("Total actions: {}", total_actions);
    println!("Elapsed: {:.3}s", seconds);
    println!("Throughput: {:.1} hands/s", hands_per_sec);
    println!("Wins: {} = {}, {} = {}", p0.name, wins[0], p1.name, wins[1]);
    println!("Final stacks: {} = {}, {} = {}", p0.name, p0.stack, p1.name, p1.stack);

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_agent_sim()
}