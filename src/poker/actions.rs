#[derive(Debug, Clone, Copy)]
pub enum PlayerAction {
	Fold,
	CheckOrCall,
	RaiseTo(i32),
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum AgentAction {
	Fold,
	CheckOrCall,
	RaiseTo(i32),
}

impl From<AgentAction> for PlayerAction {
	fn from(value: AgentAction) -> Self {
		match value {
			AgentAction::Fold => PlayerAction::Fold,
			AgentAction::CheckOrCall => PlayerAction::CheckOrCall,
			AgentAction::RaiseTo(amount) => PlayerAction::RaiseTo(amount),
		}
	}
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct ActionSpace {
	pub can_fold: bool,
	pub can_check_call: bool,
	pub min_raise_to: Option<i32>,
	pub max_raise_to: Option<i32>,
}

impl ActionSpace {
	pub fn clamp_raise_to(&self, target_total: i32) -> Option<i32> {
		let min = self.min_raise_to?;
		let max = self.max_raise_to?;
		Some(target_total.clamp(min, max))
	}
}


// NOTE: this is only for human players, agents won't use this
// prolly depricated later
#[allow(dead_code)]
pub fn parse_action(input: &str) -> Result<PlayerAction, String> { 
	let trimmed = input.trim();
	if trimmed.is_empty() {
		return Err("empty action".to_string());
	}

	let mut parts = trimmed.split_whitespace();
	let keyword = parts
		.next()
		.ok_or_else(|| "missing action keyword".to_string())?
		.to_ascii_lowercase();

	match keyword.as_str() {
		"f" | "fold" => Ok(PlayerAction::Fold),
		"c" | "call" | "check" => Ok(PlayerAction::CheckOrCall),
		"r" | "raise" => {
			let amount = parts
				.next()
				.ok_or_else(|| "usage: raise <total_amount>".to_string())?
				.parse::<i32>()
				.map_err(|_| "raise amount must be an integer".to_string())?;
			Ok(PlayerAction::RaiseTo(amount))
		}
		_ => Err("unknown action: use fold, call/check, or raise <amount>".to_string()),
	}
}
