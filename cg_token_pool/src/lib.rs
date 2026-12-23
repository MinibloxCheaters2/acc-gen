// all CatGPT code other than the generation part, which is specific to CrazyGames.
use common::format_random::format_random;
use common::password::generate_password;
use config::crazy_games::{PASSWORD_GEN_CONFIG, USERNAME_FORMAT};
use crazy_games::{Account, GenerateError, generate, get_user_token};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{Mutex, Notify, Semaphore};
use tokio::task::JoinSet;
use tokio::time::sleep;

pub const MINIBLOX_GAME_ID: &str = "22556";
pub const MINIBLOX_IFRAME_URL: &str = "https://miniblox.online";

#[derive(Clone)]
pub struct TokenPool {
	inner: Arc<Mutex<TokenPoolInner>>,
	notify: Arc<Notify>,
}

struct ExpireInfo {
	expires_at_time: SystemTime,
}

struct TokenPoolInner {
	tokens: Vec<(String, ExpireInfo)>, // (token, expire_info)
	min_tokens: usize,
}

/// Makes a Crazy Games account and returns it
async fn make_crazy_games_account() -> Result<Account, GenerateError> {
	generate(
		format_random(USERNAME_FORMAT),
		generate_password(PASSWORD_GEN_CONFIG),
	)
	.await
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
		Some(MINIBLOX_IFRAME_URL.into()),
	)
	.await
}

impl TokenPool {
	pub fn new() -> Self {
		let inner = Arc::new(Mutex::new(TokenPoolInner {
			tokens: Vec::new(),
			min_tokens: 15,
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

		for _ in 0..needed {
			let permit = semaphore.clone().acquire_owned().await.unwrap();
			join_set.spawn(async move {
				let token = get_miniblox_token()
					.await
					.expect("Failed to get miniblox token");
				drop(permit); // Release semaphore as soon as task finishes
				token
			});
		}

		let mut results = Vec::with_capacity(needed);
		while let Some(res) = join_set.join_next().await {
			match res {
				Ok(r) => results.push(r),
				Err(e) => {
					eprintln!("Token generation task failed: {e}");
				}
			}
		}

		{
			let mut inner = self.inner.lock().await;
			for (new_token, expires_in) in results {
				inner.tokens.push((
					new_token,
					ExpireInfo {
						expires_at_time: SystemTime::now() + Duration::from_secs(expires_in),
					},
				));
			}
		}

		self.notify.notify_waiters();
	}

	async fn maintenance_task(inner: Arc<Mutex<TokenPoolInner>>, notify: Arc<Notify>) {
		loop {
			let needed = {
				let mut guard = inner.lock().await;

				// Drop expired or exhausted tokens
				let now = SystemTime::now();

				guard.tokens.retain(|(_, info)| info.expires_at_time > now);

				guard.min_tokens.saturating_sub(guard.tokens.len())
			};

			// Generate missing tokens CONCURRENTLY
			if needed > 0 {
				let mut join_set = JoinSet::new();
				for _ in 0..needed {
					join_set.spawn(async { get_miniblox_token().await });
				}

				let mut new_tokens = Vec::with_capacity(needed);
				while let Some(res) = join_set.join_next().await {
					let (token, expires_in) =
						res.expect("task panicked").expect("token gen failed");
					new_tokens.push((token, expires_in));
				}

				let mut guard = inner.lock().await;
				for (token, expires_in) in new_tokens {
					guard.tokens.push((
						token,
						ExpireInfo {
							expires_at_time: SystemTime::now() + Duration::from_secs(expires_in),
						},
					));
				}

				notify.notify_waiters();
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
				inner
					.tokens
					.sort_by(|a, b| b.1.expires_at_time.cmp(&a.1.expires_at_time));

				let (token, _) = inner.tokens.remove(0);

				drop(inner);
				self.notify.notify_one();

				return token;
			}

			drop(inner);
			self.notify.notified().await;
		}
	}

	pub async fn try_get_token(&self) -> Option<String> {
		let mut inner = self.inner.lock().await;

		if inner.tokens.is_empty() {
			return None;
		}

		inner
			.tokens
			.sort_by(|a, b| b.1.expires_at_time.cmp(&a.1.expires_at_time));

		let token = inner.tokens[0].0.clone();

		drop(inner);
		self.notify.notify_one();

		Some(token)
	}

	pub async fn available_count(&self) -> usize {
		let inner = self.inner.lock().await;
		let now = SystemTime::now();
		inner
			.tokens
			.iter()
			.filter(|(_, uses)| uses.expires_at_time > now)
			.count()
	}
}
impl Default for TokenPool {
	fn default() -> Self {
		Self::new()
	}
}
