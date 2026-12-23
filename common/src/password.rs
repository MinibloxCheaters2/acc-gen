use rand::{
	RngExt,
	seq::{IteratorRandom, SliceRandom},
};

/// Character sets
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";

/// Configuration for password generation
#[derive(Debug, Clone, Copy)]
pub struct PasswordConfig {
	pub length: usize,
	pub include_symbols: bool,
}

impl Default for PasswordConfig {
	fn default() -> Self {
		Self {
			length: 12, // Stronger default than 6!
			include_symbols: true,
		}
	}
}

/// Generates a secure random password that meets common platform requirements:
/// - At least 6 characters
/// - At least 1 letter (upper or lower)
/// - At least 1 number
/// - Optional symbols
///
/// # Panics
///
/// Panics if length < 6 (or technically < 2, since we need at least one letter + one number)
pub fn generate_password(config: impl Into<Option<PasswordConfig>>) -> String {
	let config = config.into().unwrap_or_default();

	if config.length < 6 {
		panic!("Password length must be at least 6 characters");
	}

	// Build character pool
	let mut chars = String::with_capacity(256);
	chars.push_str(LOWERCASE);
	chars.push_str(UPPERCASE);
	chars.push_str(NUMBERS);
	if config.include_symbols {
		chars.push_str(SYMBOLS);
	}
	let char_pool = chars.as_str();

	// We will ensure:
	// - At least one number
	// - At least one letter (randomly upper or lower)
	let mut password: Vec<char> = Vec::with_capacity(config.length);

	// 1. Insert required characters in random positions
	let mut rng = rand::rng();

	// One number
	let number_pos = rng.random_range(0..config.length);
	// One letter (50/50 upper or lower)
	let letter_pos = if number_pos == 0 {
		rng.random_range(1..config.length)
	} else {
		rng.random_range(0..config.length)
			.min(number_pos.saturating_sub(1))
	};

	let letter = if rng.random_bool(0.5) {
		LOWERCASE.chars().choose(&mut rng).unwrap()
	} else {
		UPPERCASE.chars().choose(&mut rng).unwrap()
	};

	// Fill with placeholders first
	password.resize(config.length, ' ');

	password[number_pos] = NUMBERS.chars().choose(&mut rng).unwrap();
	password[letter_pos] = letter;

	// 2. Fill the rest with random chars from pool
	for i in 0..config.length {
		if i == number_pos || i == letter_pos {
			continue;
		}
		password[i] = char_pool
			.chars()
			.nth(rng.random_range(0..char_pool.len()))
			.unwrap();
	}

	// 3. Final shuffle so required chars aren't predictable
	password.shuffle(&mut rng);

	password.into_iter().collect()
}

// Convenience version with partial config
pub fn generate_password_with(config: impl Into<PartialPasswordConfig>) -> String {
	let partial = config.into();
	generate_password(Some(PasswordConfig {
		length: partial.length.unwrap_or(12),
		include_symbols: partial.include_symbols.unwrap_or(true),
	}))
}

/// Partial config for overriding defaults easily
#[derive(Default)]
pub struct PartialPasswordConfig {
	pub length: Option<usize>,
	pub include_symbols: Option<bool>,
}

impl From<(usize, bool)> for PartialPasswordConfig {
	fn from((length, include_symbols): (usize, bool)) -> Self {
		Self {
			length: Some(length),
			include_symbols: Some(include_symbols),
		}
	}
}
