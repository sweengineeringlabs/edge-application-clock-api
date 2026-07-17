//! # edge-domain-clock
//!
//! The `Clock` port contract — injectable time source.
//!
//! Inject `SystemClock` in production and `FixedClock` in tests to make
//! time-dependent domain logic deterministic.

#![deny(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod api;

pub use api::ClockError;
pub use api::ElapsedSinceEpochRequest;
pub use api::ElapsedSinceEpochResponse;
pub use api::FixedClock;
pub use api::NowRequest;
pub use api::NowResponse;
pub use api::SystemClock;

// Promoted from saf:: -- these are api/-declared port traits/types this crate
// exposed only via saf:: upstream; api:: is this repo's only surface, so they
// move here unchanged (same symbol, same declaration site in api/).
pub use api::Clock;
