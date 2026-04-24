use std::fmt;

use rs_poker::core::{Card, Suit, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Street {
    Preflop,
    Flop,
    Turn,
    River,
}

impl fmt::Display for Street {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Street::Preflop => write!(f, "Preflop"),
            Street::Flop => write!(f, "Flop"),
            Street::Turn => write!(f, "Turn"),
            Street::River => write!(f, "River"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub name: String,
    pub stack: i32,
    pub hole_cards: [Card; 2], // TODO: explore one hot / learnable encodings if thats better
    pub folded: bool,
    pub contributed_street: i32, 
}

impl PlayerState {
    pub fn new(name: String, stack: i32) -> Self {
        Self {
            name,
            stack,
            hole_cards: [ // TODO: find a better way to do this
                Card::new(Value::Two, Suit::Club),
                Card::new(Value::Two, Suit::Diamond),
            ],
            folded: false,
            contributed_street: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PokerState {
    pub players: [PlayerState; 2],
    pub board: Vec<Card>,
    pub pot: i32,
    pub street: Street,
    pub dealer: usize,
    pub acting_idx: usize,
    pub current_bet: i32,
    pub min_raise: i32,
    pub consecutive_non_raise: usize,
    pub hand_over: bool,
    pub winner: Option<usize>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Observation { // this goes into the AI, not game state
    pub player_idx: usize,

    pub street: Street,
    pub pot: i32,
    
    pub current_bet: i32,
    pub to_call: i32,
    pub min_raise: i32,
    
    pub my_stack: i32,
    pub opp_stack: i32,
    
    pub my_hole_cards: [Card; 2],
    pub board: Vec<Card>, // allows for variable ppl games
    // but prolly just training with 2-6 for now...
}

impl PokerState {
    pub fn new(player_one: String, player_two: String, starting_stack: i32) -> Self {
        Self {
            players: [
                PlayerState::new(player_one, starting_stack),
                PlayerState::new(player_two, starting_stack),
            ],
            board: Vec::new(),
            pot: 0,
            street: Street::Preflop,
            dealer: 0,
            acting_idx: 0,
            current_bet: 0,
            min_raise: 10,
            consecutive_non_raise: 0,
            hand_over: false,
            winner: None,
        }
    }
}