//! 🎰️ Restart schedules: how many backtracks one search attempt may spend before it is abandoned and restarted from the root with a fresh random stream.

// #region 🔖️Schedule
/// 🎰️ The per-attempt backtrack budget schedule shared by the search driver and the resumable job.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum RestartSchedule {
    /// 🎰️ No schedule-driven cap: an attempt only ends when its own tree is exhausted or an outer budget stops it.
    #[default]
    Never,
    /// 🎰️ Every attempt gets the same backtrack budget.
    Fixed(u64),
    /// 🎰️ Attempt `i`'s budget is `base * factor.powi(i)`.
    Geometric { base: u64, factor: f64 },
    /// 🎰️ Attempt `i`'s budget is `unit * luby(i + 1)` (the standard Luby restart sequence).
    Luby(u64),
}

impl RestartSchedule {
    /// 🎰️ The backtrack budget of the zero-based `attempt`, `None` when the schedule never caps it.
    pub fn backtrack_budget(&self, attempt: u64) -> Option<u64> {
        match *self {
            RestartSchedule::Never => None,
            RestartSchedule::Fixed(n) => Some(n),
            RestartSchedule::Geometric { base, factor } => Some((base as f64 * factor.powi(attempt.min(62) as i32)) as u64),
            RestartSchedule::Luby(unit) => Some(luby(attempt.saturating_add(1)).saturating_mul(unit)),
        }
    }
}

/// 🎰️ The standard Luby sequence (1-indexed): `1,1,2,1,1,2,4,1,1,2,1,1,2,4,8,...`; `luby(0)` is `1`.
pub fn luby(i: u64) -> u64 {
    let mut i = i.max(1);
    loop {
        let mut k = 1u32;
        while k < 64 && (1u64 << k) - 1 < i {
            k += 1;
        }
        if k == 64 || i == (1u64 << k) - 1 {
            return 1u64 << (k - 1);
        }
        i = i - (1u64 << (k - 1)) + 1;
    }
}
// #endregion 🔖️Schedule

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests
