//! # Miniblox
//! This handles generation / creation of Miniblox accounts.

use crazy_games::generate;

/// a Miniblox account.
pub struct Account {
	/// The name of this account
	pub name: String,
	/// The session_v1 token of this account.
	pub session: String,
}

pub async fn create(name: String) -> Result<Account, ()> {
	let acc = generate(&name, &"a671337!").await;
	println!("Generated crazy games account: {acc}");
	todo!("I'm lazy, {name} lol")
}
