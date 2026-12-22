use std::{
    hash::{BuildHasher, Hasher},
    time::Duration,
};

/// Controls if and how failed requests are retried.
///
/// Requests are retried when Google rate limits them (`429`, or `403` with a rate limit
/// reason) or when the connection fails. Server errors (`5xx`) and timeouts are only retried for
/// idempotent methods (`GET`, `HEAD`, `PUT`, `DELETE`), so a `POST` such as sending an email is
/// never sent twice. The delay grows exponentially with jitter and honors the `Retry-After`
/// header.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use google_workspace_apis::RetryPolicy;
///
/// let policy = RetryPolicy::new(3).with_backoff(Duration::from_millis(200), Duration::from_secs(10));
/// assert_eq!(policy.max_retries, 3);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Maximum number of retries after the first attempt.
    pub max_retries: u32,
    /// Delay before the first retry. Doubles with every retry.
    pub initial_backoff: Duration,
    /// Upper bound for the delay. A request isn't retried if the `Retry-After` header asks to
    /// wait longer than this.
    pub max_backoff: Duration,
}

impl RetryPolicy {
    /// Retries up to `max_retries` times, starting with a 500 ms delay, up to 30 seconds.
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            initial_backoff: Duration::from_millis(500),
            max_backoff: Duration::from_secs(30),
        }
    }

    /// Never retries. This is the default.
    pub fn none() -> Self {
        Self::new(0)
    }

    /// Sets the initial and maximum delay.
    pub fn with_backoff(mut self, initial: Duration, max: Duration) -> Self {
        self.initial_backoff = initial;
        self.max_backoff = max;
        self
    }

    /// The delay before retry number `attempt` (starting at 0), or `None` if the server asks to
    /// wait longer than `max_backoff`.
    pub(crate) fn delay(&self, attempt: u32, retry_after: Option<Duration>) -> Option<Duration> {
        let exponential = self
            .initial_backoff
            .saturating_mul(2u32.saturating_pow(attempt))
            .min(self.max_backoff);
        // Wait between 50% and 100% of the exponential delay so clients don't retry in lockstep.
        let half = exponential / 2;
        let jitter = half.mul_f64(random_fraction());
        let delay = half + jitter;
        match retry_after {
            Some(retry_after) if retry_after > self.max_backoff => None,
            Some(retry_after) => Some(delay.max(retry_after)),
            None => Some(delay),
        }
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self::none()
    }
}

fn random_fraction() -> f64 {
    let random = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    (random >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_grows_exponentially_within_bounds() {
        let policy =
            RetryPolicy::new(5).with_backoff(Duration::from_secs(1), Duration::from_secs(4));
        for (attempt, max) in [(0, 1), (1, 2), (2, 4), (5, 4)] {
            let delay = policy.delay(attempt, None).unwrap();
            assert!(delay >= Duration::from_secs(max) / 2 && delay <= Duration::from_secs(max));
        }
    }

    #[test]
    fn delay_honors_retry_after() {
        let policy =
            RetryPolicy::new(1).with_backoff(Duration::from_millis(1), Duration::from_secs(10));
        assert_eq!(
            policy.delay(0, Some(Duration::from_secs(3))),
            Some(Duration::from_secs(3))
        );
        assert_eq!(policy.delay(0, Some(Duration::from_secs(11))), None);
    }
}
