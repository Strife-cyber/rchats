// ================================
// rate_limit.rs
// ================================
//! Rate limiting utilities.

use governor::{Quota, RateLimiter};
use std::num::NonZeroU32;
use std::sync::Arc;
use governor::state::NotKeyed;

/// Per-client rate limiter.
pub type ClientRateLimiter = Arc<RateLimiter<NotKeyed, governor::state::InMemoryState, governor::clock::DefaultClock>>;

/// Create a new limiter allowing N messages per second.
pub fn new_limiter(per_second: u32) -> ClientRateLimiter {
    Arc::new(RateLimiter::direct(
        Quota::per_second(NonZeroU32::new(per_second).unwrap()),
    ))
}
