//! Stuff that is shared between libraries.

#[cfg(feature = "reqwest_util")]
pub mod header_builder;
#[cfg(feature = "reqwest_util")]
pub mod headers;
#[cfg(feature = "reqwest_util")]
pub mod reqwest_client;
#[cfg(feature = "logging")]
pub mod logging;

#[cfg(feature = "password")]
pub mod password;

#[cfg(feature = "format_random")]
pub mod format_random;

pub mod debugging;
#[cfg(feature = "proxy")]
pub mod proxy;
