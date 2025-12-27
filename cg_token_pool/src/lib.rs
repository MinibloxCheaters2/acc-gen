// all CatGPT code other than the generation part, which is specific to CrazyGames.
use std::sync::Arc;
use tokio::sync::{Mutex, Notify, Semaphore};
use tokio::time::sleep;
use std::time::{Duration, SystemTime};
use tokio::task::JoinSet;
use common::format_random::format_random;
use common::password::generate_password;
use crazy_games::{generate, get_user_token, Account, GenerateError};
use config::crazy_games::{PASSWORD_GEN_CONFIG, USERNAME_FORMAT};

pub const MINIBLOX_GAME_ID: &str = "22556";
pub const MINIBLOX_IFRAME_URL: &str = "https://miniblox.online";

#[derive(Clone)]
pub struct TokenPool {
	inner: Arc<Mutex<TokenPoolInner>>,
	notify: Arc<Notify>,
}

type Uses = u8; // I think you don't need more than ~256 uses...

struct ExpireInfo {
	remaining_uses: Uses,
	expires_at_time: SystemTime
}

struct TokenPoolInner {
	tokens: Vec<(String, ExpireInfo)>, // (token, expire_info)
	min_tokens: usize,
	max_uses: Uses,
}

/// Makes a Crazy Games account and returns it
async fn make_crazy_games_account() -> Result<Account, GenerateError> {
	generate(
		format_random(USERNAME_FORMAT),
		generate_password(PASSWORD_GEN_CONFIG)
	).await
}

/// Makes a CrazyGames token and gets a user token specifically for Miniblox.
async fn get_miniblox_token() -> Result<(String, u64), GenerateError> {
	let acc = make_crazy_games_account().await?;
	Ok(get_miniblox_token_a(&acc).await)
}

/// Gets a user token specifically for Miniblox from the account specified.
async fn get_miniblox_token_a(acc: &Account) -> (String, u64) {
	get_user_token(
		acc.tokens.id_token.clone(),
		MINIBLOX_GAME_ID.into(),
		Some(MINIBLOX_IFRAME_URL.into())
	).await
}

impl TokenPool {
	pub fn new() -> Self {
		let inner = Arc::new(Mutex::new(TokenPoolInner {
			tokens: Vec::new(),
			min_tokens: 3,
			max_uses: 1,
		}));

		let notify = Arc::new(Notify::new());
		let pool = TokenPool {
			inner: inner.clone(),
			notify: notify.clone(),
		};

		// Spawn background maintenance task
		tokio::spawn(Self::maintenance_task(inner, notify));

		// Initial fill
		tokio::task::block_in_place(|| {
			println!("Initial fill");
			let rt = tokio::runtime::Handle::current();
			rt.block_on(pool.fill_if_needed());
		});
		println!("Finished");

		pool
	}

	async fn fill_if_needed(&self) {
		let needed = {
			let inner = self.inner.lock().await;
			inner.min_tokens.saturating_sub(inner.tokens.len())
		};

		if needed == 0 {
			self.notify.notify_waiters();
			return;
		}

		let max_concurrent: usize = needed;
		let semaphore = Arc::new(Semaphore::new(max_concurrent));
		let mut join_set = JoinSet::new();

		for _i in 0..needed {
			let permit = semaphore.clone().acquire_owned().await.unwrap();
			join_set.spawn(async move {
				let token = get_miniblox_token().await.expect("Failed to get miniblox token");
				drop(permit); // Release semaphore as soon as task finishes
				token
			});
		}

		let mut results = Vec::with_capacity(needed);
		while let Some(res) = join_set.join_next().await {
			results.push(res.expect("token generation task panicked"));
		}

		{
			let mut inner = self.inner.lock().await;
			let max_uses = inner.max_uses;
			for (new_token, expires_in) in results {
				inner.tokens.push((new_token, ExpireInfo {
					remaining_uses: max_uses,
					expires_at_time: SystemTime::now() + Duration::from_secs(expires_in),
				}));
			}
		}

		self.notify.notify_waiters();
	}

	async fn maintenance_task(inner: Arc<Mutex<TokenPoolInner>>, notify: Arc<Notify>) {
		loop {
			let (min_tokens, max_uses) = {
				let guard = inner.lock().await;
				(guard.min_tokens, guard.max_uses)
			};

			{
				let mut guard = inner.lock().await;

				// Remove exhausted tokens
				guard.tokens.retain(|(_, uses)| uses.remaining_uses > 0);

				// Fill up to minimum
				while guard.tokens.len() < min_tokens {
					let user_token = get_miniblox_token().await.expect("Failed to get miniblox token");
					let (new_token, expires_in) = user_token;
					guard.tokens.push((new_token, ExpireInfo {
						expires_at_time: SystemTime::now() + Duration::from_secs(expires_in),
						remaining_uses: max_uses
					}));
				}
			}

			tokio::select! {
				_ = sleep(Duration::from_millis(400)) => {},
				_ = notify.notified() => {},
			}
		}
	}

	pub async fn get_token(&self) -> String {
		loop {
			let mut inner = self.inner.lock().await;

			if !inner.tokens.is_empty() {
				// Sort by remaining uses descending → prefer fresher tokens
				inner.tokens.sort_by(|a, b| b.1.remaining_uses.cmp(&a.1.remaining_uses));

				let token = inner.tokens[0].0.clone();
				let mut remaining_uses = inner.tokens[0].1.remaining_uses;
				remaining_uses -= 1;

				// If we just used the last use → notify maintenance
				if remaining_uses == 0 {
					drop(inner); // release lock before notify
					self.notify.notify_one();
				}

				return token;
			}

			// No tokens available → wait for maintenance to refill
			drop(inner); // important: release lock before waiting
			self.notify.notified().await;
		}
	}

	pub async fn try_get_token(&self) -> Option<String> {
		let mut inner = self.inner.lock().await;

		if inner.tokens.is_empty() {
			return None;
		}

		inner.tokens.sort_by(|a, b| b.1.remaining_uses.cmp(&a.1.remaining_uses));

		let token = inner.tokens[0].0.clone();
		let mut remaining_uses = inner.tokens[0].1.remaining_uses;
		remaining_uses -= 1;

		if remaining_uses == 0 {
			drop(inner);
			self.notify.notify_one();
		}

		Some(token)
	}

	pub async fn available_count(&self) -> usize {
		let inner = self.inner.lock().await;
		inner.tokens.iter().filter(|(_, uses)| uses.remaining_uses > 0).count()
	}
}
impl Default for TokenPool {
	fn default() -> Self { Self::new() }
}