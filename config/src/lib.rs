//! # Config
//!
//! Config data for the stuff since I didn't make an actually good config system.

#[cfg(feature = "miniblox")]
pub mod miniblox {
	/// Format for usernames, it's a string
	/// where R$n gets replaced with a random string with `n` length.
	pub const USERNAME_FORMAT: &str = "Vector.R$4";
}

#[cfg(feature = "crazy_games")]
pub mod crazy_games {
	use common::password::PasswordConfig;

	pub const USERNAME_FORMAT: &str = "AccountGenerator.R$4";
	pub const PASSWORD_GEN_CONFIG: PasswordConfig = PasswordConfig {
		// must be more than 6 characters,
		// otherwise the password generation function will panic / crash
		// (crazy games requires it so that's why we do it lol)
		length: 12,
		include_symbols: true
	};
	pub const EMAIL_FORMAT: &str = "miniblox-acc-gen-new+R$67@gmail.com";
}

#[cfg(feature = "gen")]
pub mod r#gen {
	use std::time::Duration;

	/// Interval between creating new accounts
	pub const INTERVAL: Duration = Duration::from_secs(5);
}

#[cfg(feature = "api_server")]
pub mod api_server {
	pub const PORT: u16 = 8000;
}
