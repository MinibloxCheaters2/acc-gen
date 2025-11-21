//! Stuff that is shared between libraries.

#[cfg(feature = "reqwest_util")]
pub mod header_builder;
#[cfg(feature = "logging")]
pub mod logging;

#[cfg(feature = "config")]
pub mod config;
