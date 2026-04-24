use rs_poker::core::{Card, FlatDeck, Rankable};

use crate::poker::actions::{ActionSpace, AgentAction, PlayerAction};
use crate::poker::state::{Observation, PokerState, Street};

pub struct PokerEnv {
	pub state: PokerState,
	small_blind: i32,
	big_blind: i32,
	deck: FlatDeck,
}

impl PokerEnv {
	pub fn new(player_one: String, player_two: String, starting_stack: i32) -> Result<Self, String> {
		let mut env = Self {
			state: PokerState::new(player_one, player_two, starting_stack),
			small_blind: 5, //TODO: add some config for small/big blind
			big_blind: 10,
			deck: FlatDeck::default(),
		};
		env.start_new_hand()?;
		Ok(env)
	}

	pub fn start_new_hand(&mut self) -> Result<(), String> {
		if self.state.players.iter().any(|p| p.stack <= 0) {
			self.state.hand_over = true;
			return Ok(());
		}

		self.deck = FlatDeck::default();
		self.state.board.clear();
		self.state.street = Street::Preflop;
		self.state.pot = 0;
		self.state.current_bet = 0;
		self.state.min_raise = self.small_blind;
		self.state.consecutive_non_raise = 0;
		self.state.hand_over = false;
		self.state.winner = None;


        // TODO: in the future, give agents a chance to read the deck
        // LSTM/GRU across games?
		let first = self.draw_card()?;
		let second = self.draw_card()?;
		self.state.players[0].hole_cards = [first, second];

		let third = self.draw_card()?;
		let fourth = self.draw_card()?;
		self.state.players[1].hole_cards = [third, fourth];

		for p in &mut self.state.players {
			p.folded = false;
			p.contributed_street = 0;
		}

		let sb_idx = self.state.dealer;
		let bb_idx = 1 - sb_idx;
		self.post_blind(sb_idx, self.small_blind);
		self.post_blind(bb_idx, self.big_blind);

		self.state.current_bet = self.big_blind;
		self.state.acting_idx = sb_idx;
		self.state.consecutive_non_raise = 0;

		Ok(())
	}

	pub fn is_game_over(&self) -> bool {
		self.state.players.iter().filter(|p| p.stack > 0).count() < 2
	}

	pub fn acting_observation(&self) -> Observation {
		let idx = self.state.acting_idx;
		let p = &self.state.players[idx];
		let opp = &self.state.players[1 - idx];

		Observation {
			player_idx: idx,
			street: self.state.street,
			pot: self.state.pot,
			current_bet: self.state.current_bet,
			to_call: self.to_call(idx),
			min_raise: self.state.min_raise,
			my_stack: p.stack,
			opp_stack: opp.stack,
			my_hole_cards: p.hole_cards,
			board: self.state.board.clone(),
		}
	}

	pub fn acting_action_space(&self) -> ActionSpace {
		let idx = self.state.acting_idx;
		let player = &self.state.players[idx];
		let max_raise_to = player.contributed_street + player.stack;
		let min_raise_to = self.state.current_bet + self.state.min_raise;

		let (min_raise_to, max_raise_to) = if max_raise_to >= min_raise_to {
			(Some(min_raise_to), Some(max_raise_to))
		} else {
			(None, None)
		};

		ActionSpace {
			can_fold: true,
			can_check_call: true,
			min_raise_to,
			max_raise_to,
		}
	}

	pub fn step_agent(&mut self, action: AgentAction) -> Result<String, String> {
		self.apply_action(action.into())
	}

    //NOTE: this is only for human players, agents won't use this
    // prolly depricated later
	#[allow(dead_code)]
	pub fn legal_help_text(&self) -> String {
		let to_call = self.to_call(self.state.acting_idx);
		if to_call == 0 {
			format!(
				"Actions: check/c | raise/r <total_amount> (min total {}) | fold/f",
				self.state.current_bet + self.state.min_raise
			)
		} else {
			format!(
				"Actions: call/c ({}) | raise/r <total_amount> (min total {}) | fold/f",
				to_call,
				self.state.current_bet + self.state.min_raise
			)
		}
	}


	pub fn apply_action(&mut self, action: PlayerAction) -> Result<String, String> {
		if self.state.hand_over {
			return Err("hand is already over".to_string());
		}

		let idx = self.state.acting_idx;
		let to_call = self.to_call(idx);

		let message = match action {
			PlayerAction::Fold => {
				self.state.players[idx].folded = true;
				self.state.consecutive_non_raise += 1;
				format!("{} folds", self.state.players[idx].name)
			}
			PlayerAction::CheckOrCall => {
				let call_amount = to_call.min(self.state.players[idx].stack);
				self.bet_from_stack(idx, call_amount);
				self.state.consecutive_non_raise += 1;
				if to_call == 0 {
					format!("{} checks", self.state.players[idx].name)
				} else {
					format!("{} calls {}", self.state.players[idx].name, call_amount)
				}
			}
			PlayerAction::RaiseTo(total_amount) => {
				let player = &self.state.players[idx];
				let max_total = player.contributed_street + player.stack;
				if total_amount > max_total {
					return Err(format!("max raise total is {}", max_total));
				}
				if total_amount <= self.state.current_bet {
					return Err("raise total must be greater than current bet".to_string());
				}

				let raise_by = total_amount - self.state.current_bet;
				if raise_by < self.state.min_raise {
					return Err(format!("minimum raise increment is {}", self.state.min_raise));
				}

				let put_in = total_amount - player.contributed_street;
				self.bet_from_stack(idx, put_in);
				self.state.current_bet = total_amount;
				self.state.min_raise = raise_by;
				self.state.consecutive_non_raise = 1;
				format!("{} raises to {}", self.state.players[idx].name, total_amount)
			}
		};

		if self.resolve_if_single_player_left() {
			return Ok(message);
		}

		if self.should_close_betting_round() {
			self.advance_street_or_showdown()?;
		} else {
			self.state.acting_idx = 1 - self.state.acting_idx;
		}

		Ok(message)
	}

	pub fn rotate_button(&mut self) {
		self.state.dealer = 1 - self.state.dealer;
	}

	fn to_call(&self, idx: usize) -> i32 {
		let p = &self.state.players[idx];
		(self.state.current_bet - p.contributed_street).max(0)
	}

	fn post_blind(&mut self, idx: usize, blind: i32) {
		let amount = blind.min(self.state.players[idx].stack);
		self.bet_from_stack(idx, amount);
	}

	fn bet_from_stack(&mut self, idx: usize, amount: i32) {
		self.state.players[idx].stack -= amount;
		self.state.players[idx].contributed_street += amount;
		self.state.pot += amount;
	}

	fn should_close_betting_round(&self) -> bool {
		if self.state.players.iter().any(|p| p.folded) {
			return true;
		}

		if self.state.consecutive_non_raise < 2 {
			return false;
		}

		self.state.players[0].contributed_street == self.state.players[1].contributed_street
	}

	fn advance_street_or_showdown(&mut self) -> Result<(), String> {
		for p in &mut self.state.players {
			p.contributed_street = 0;
		}
		self.state.current_bet = 0;
		self.state.min_raise = self.small_blind;
		self.state.consecutive_non_raise = 0;

		self.state.street = match self.state.street {
			Street::Preflop => {
				let c1 = self.draw_card()?;
				let c2 = self.draw_card()?;
				let c3 = self.draw_card()?;
				self.state.board.push(c1);
				self.state.board.push(c2);
				self.state.board.push(c3);
				self.state.acting_idx = 1 - self.state.dealer;
				Street::Flop
			}
			Street::Flop => {
				let c = self.draw_card()?;
				self.state.board.push(c);
				self.state.acting_idx = 1 - self.state.dealer;
				Street::Turn
			}
			Street::Turn => {
				let c = self.draw_card()?;
				self.state.board.push(c);
				self.state.acting_idx = 1 - self.state.dealer;
				Street::River
			}
			Street::River => {
				self.resolve_showdown();
				return Ok(());
			}
		};

		Ok(())
	}

	fn resolve_if_single_player_left(&mut self) -> bool {
		let folded = self.state.players.iter().position(|p| p.folded);
		if let Some(folded_idx) = folded {
			let winner = 1 - folded_idx;
			self.state.players[winner].stack += self.state.pot;
			self.state.pot = 0;
			self.state.winner = Some(winner);
			self.state.hand_over = true;
			return true;
		}
		false
	}

	fn resolve_showdown(&mut self) {
		let mut cards0: Vec<Card> = vec![self.state.players[0].hole_cards[0], self.state.players[0].hole_cards[1]];
		cards0.extend(self.state.board.iter().copied());

		let mut cards1: Vec<Card> = vec![self.state.players[1].hole_cards[0], self.state.players[1].hole_cards[1]];
		cards1.extend(self.state.board.iter().copied());

		let rank0 = cards0.rank();
		let rank1 = cards1.rank();

		if rank0 > rank1 {
			self.state.players[0].stack += self.state.pot;
			self.state.winner = Some(0);
		} else if rank1 > rank0 {
			self.state.players[1].stack += self.state.pot;
			self.state.winner = Some(1);
		} else {
			let split = self.state.pot / 2;
			self.state.players[0].stack += split;
			self.state.players[1].stack += self.state.pot - split;
			self.state.winner = Some(0);
		}

		self.state.pot = 0;
		self.state.hand_over = true;
	}

	fn draw_card(&mut self) -> Result<Card, String> {
		self.deck
			.deal()
			.ok_or_else(|| "deck is empty".to_string())
	}
}
