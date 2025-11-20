//! # Miniblox
//! This handles generation / creation of Miniblox accounts.

/// a Miniblox account.
pub struct Account {
    /// The name of this account
    pub name: String,
    /// The session_v1 token of this account.
    pub session: String
}

pub async fn create(name: String) -> Result<Account, ()> {
    todo!("I'm lazy, {name} lol")
}
