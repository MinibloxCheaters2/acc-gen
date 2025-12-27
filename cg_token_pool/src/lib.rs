// all CatGPT code other than the generation part, which is specific to CrazyGames.
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};
use tokio::time::{sleep, Duration};
use common::format_random::format_random;
use common::password::generate_password;
use crazy_games::{generate, get_user_token};
use config::crazy_games::{PASSWORD_GEN_CONFIG, USERNAME_FORMAT};

pub const MINIBLOX_GAME_ID: &str = "22556";
pub const MINIBLOX_IFRAME_URL: &str = "https://miniblox.online";

#[derive(Clone)]
pub struct TokenPool {
	inner: Arc<Mutex<TokenPoolInner>>,
	notify: Arc<Notify>,
}

struct TokenPoolInner {
	tokens: Vec<(String, u32)>, // (token, remaining_uses)
	min_tokens: usize,
	max_uses: u32,
}

/// Makes a CrazyGames token and gets a user token specifically for Miniblox.
async fn get_miniblox_token() -> String {
	let acc = generate(
		format_random(USERNAME_FORMAT),
		generate_password(PASSWORD_GEN_CONFIG)
	).await;
	get_user_token(
		acc.tokens.id_token,
		MINIBLOX_GAME_ID.into(),
		Some(MINIBLOX_IFRAME_URL.into())
	).await.user_token.token
}

impl TokenPool {
	pub fn new() -> Self {
		let inner = Arc::new(Mutex::new(TokenPoolInner {
			tokens: Vec::new(),
			min_tokens: 10,
			max_uses: 3,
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
		{
			let mut inner = self.inner.lock().await;
			while inner.tokens.len() < inner.min_tokens {
				eprintln!("{}/{}", inner.tokens.len(), inner.min_tokens);
				let new_token = get_miniblox_token().await;
				let max_uses = (&inner).max_uses;
				{
					let toks = &mut inner.tokens;
					toks.push((new_token, max_uses));
				}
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
				guard.tokens.retain(|&(_, uses)| uses > 0);

				// Fill up to minimum
				while guard.tokens.len() < min_tokens {
					let new_token = get_miniblox_token().await;
					guard.tokens.push((new_token, max_uses));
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
				inner.tokens.sort_by(|a, b| b.1.cmp(&a.1));

				let token = inner.tokens[0].0.clone();
				inner.tokens[0].1 -= 1;

				// If we just used the last use → notify maintenance
				if inner.tokens[0].1 == 0 {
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

		inner.tokens.sort_by(|a, b| b.1.cmp(&a.1));

		let token = inner.tokens[0].0.clone();
		inner.tokens[0].1 -= 1;

		if inner.tokens[0].1 == 0 {
			drop(inner);
			self.notify.notify_one();
		}

		Some(token)
	}

	pub async fn available_count(&self) -> usize {
		let inner = self.inner.lock().await;
		inner.tokens.iter().filter(|&&(_, uses)| uses > 0).count()
	}
}