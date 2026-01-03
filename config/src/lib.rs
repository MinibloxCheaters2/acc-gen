//! # Config
//!
//! Config data for the stuff since I didn't make an actually good config system.

#[cfg(feature = "miniblox")]
pub mod miniblox {
	/// Format for usernames, it's a string
	/// where R$n gets replaced with a random string with `n` length.
	pub const USERNAME_FORMAT: &str = "NlGGER_GEN.R$4";
}

#[cfg(feature = "crazy_games")]
pub mod crazy_games {
	use common::password::PasswordConfig;

	/// The format of the username we will register our accounts with,
	/// `R$n` will be replaced with a random string with the length of `n`.
	pub const USERNAME_FORMAT: &str = "AccountGenerator.R$4";

	/// The config for the password generator.
	pub const PASSWORD_GEN_CONFIG: PasswordConfig = PasswordConfig {
		// must be more than 6 characters,
		// otherwise the password generation function will panic / crash
		// (crazy games requires it so that's why we do it lol)
		length: 12,
		include_symbols: true
	};

	/// The format of the fake email we give to CrazyGames.
	/// This will be overwritten with a temp mail email in case you enable
	/// [DO_EMAIL_VERIFICATION]
	pub const EMAIL_FORMAT: &str = "miniblox-acc-gen-new+R$67@gmail.com";

	/// Uses a temp mail email instead of a random email in the specified [EMAIL_FORMAT]
	/// and verifies the email.
	/// Requires the `email_verification` feature to be enabled in the `crazy_games` module
	pub const DO_EMAIL_VERIFICATION: bool = false;
}

#[cfg(feature = "gen")]
pub mod generator {
	use std::time::Duration;

	// const MILLIS_PER_SEC: u64 = 1_000;
	//
	// /// Duration::from_secs but it supports decimals while still being `const`
	// const fn secs_to_duration(secs: f32) -> Duration {
	// 	Duration::from_millis((secs * MILLIS_PER_SEC as f32).floor() as u64)
	// }

	/// Interval between creating new accounts
	pub const INTERVAL: Duration = Duration::from_millis(1);
}

#[cfg(feature = "api_server")]
pub mod api_server {
	/// The port the API server runs on.
	/// Changing this will require reconfiguration of the tools that use the API server
	/// or break most integrations
	pub const PORT: u16 = 3785;
	/// Also listens on port `8000` so old integrations will work.
	pub const REBROADCAST_TO_OLD_PORT: bool = true;
}
