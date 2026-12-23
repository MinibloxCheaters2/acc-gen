use rand::distr::Alphanumeric;
use rand::{RngExt, rng};

/// Formats a string and replaces `R$n` with a random string with the length of `n`.
pub fn format_random<T: Into<String>>(input: T) -> String {
	let input = input.into();
	let mut result = String::with_capacity(input.len() * 2); // rough upper bound
	let mut chars = input.chars().peekable();
	let mut rng = rng();

	while let Some(c) = chars.next() {
		if c == 'R' && chars.peek() == Some(&'$') {
			// Consume the '$'
			chars.next();

			// Parse the number manually
			let mut len: usize = 0;
			let mut has_digits = false;

			while let Some(&d) = chars.peek() {
				if let Some(digit) = d.to_digit(10) {
					chars.next();
					has_digits = true;
					len = len * 10 + digit as usize;
					// Optional: protect against insane values
					if len > 4096 {
						len = 4096;
					}
				} else {
					break;
				}
			}

			if has_digits && len > 0 {
				// Generate exactly `len` random alphanumeric chars
				result.extend(
					(&mut rng)
						.sample_iter(Alphanumeric)
						.take(len)
						.map(char::from),
				);
			} else {
				// Invalid format like "R$" or "R$abc" → keep literal
				result.push('R');
				result.push('$');
			}
		} else {
			result.push(c);
		}
	}

	result
}
