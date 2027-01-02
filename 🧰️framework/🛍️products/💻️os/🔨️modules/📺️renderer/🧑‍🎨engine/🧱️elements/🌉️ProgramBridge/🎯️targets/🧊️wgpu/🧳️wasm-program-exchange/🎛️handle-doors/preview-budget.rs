//! ⏱️ Keeps a stalled native preview from owning an artifact export indefinitely.

use std::time::{Duration, Instant};

pub(super) const PREVIEW_STALL_LIMIT: Duration = Duration::from_secs(120);
pub(super) const PREVIEW_IDLE_POLL_DELAY: Duration = Duration::from_millis(10);
pub(super) const PREVIEW_MAX_DESCRIPTOR_BYTES: usize = 16_384;

pub(super) struct PreviewBudget {
    advanced_at: Instant,
    progress: u64,
}

impl PreviewBudget {
    pub(super) fn new(now: Instant) -> Self {
        Self { advanced_at: now, progress: 0 }
    }

    pub(super) fn check(&self, now: Instant, cancelled: bool) -> Result<(), &'static str> {
        if cancelled { return Err("media-export.cancelled"); }
        let elapsed = now.checked_duration_since(self.advanced_at).ok_or("media-export.clock")?;
        if elapsed >= PREVIEW_STALL_LIMIT { return Err("media-export.deadline"); }
        Ok(())
    }

    /// 📈️ Allows only advance to reset the stall deadline.
    pub(super) fn observe(&mut self, now: Instant, progress: u64) -> Result<bool, &'static str> {
        self.check(now, false)?;
        if progress < self.progress { return Err("media-export.progress-regression"); }
        if progress == self.progress { return Ok(false); }
        self.progress = progress;
        self.advanced_at = now;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unchanged_progress_never_extends_the_deadline() {
        let start = Instant::now();
        let mut budget = PreviewBudget::new(start);
        assert_eq!(budget.observe(start + Duration::from_secs(28), 21), Ok(true));
        assert_eq!(budget.observe(start + Duration::from_secs(115), 21), Ok(false));
        assert_eq!(budget.observe(start + Duration::from_secs(116), 20), Err("media-export.progress-regression"));
        assert_eq!(budget.check(start + Duration::from_secs(147), false), Ok(()));
        assert_eq!(budget.observe(start + Duration::from_secs(148), 22), Err("media-export.deadline"));
    }

    #[test]
    fn real_progress_extends_the_deadline_but_cancellation_takes_precedence() {
        let start = Instant::now();
        let mut budget = PreviewBudget::new(start);
        assert_eq!(budget.observe(start + Duration::from_secs(119), 1), Ok(true));
        assert_eq!(budget.observe(start + Duration::from_secs(238), 2), Ok(true));
        assert_eq!(budget.check(start + Duration::from_secs(239), false), Ok(()));
        assert_eq!(budget.check(start + Duration::from_secs(400), true), Err("media-export.cancelled"));
        assert_eq!(budget.check(start, false), Err("media-export.clock"));
    }
}
