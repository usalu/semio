//! 🥊️ The cleanup faults of each owner: the third one sets the owner aside, so no cleanup is retried for ever.

/// 🔢️ Consecutive faults one owner's cleanup may raise before it is set aside.
pub const OWNER_CLEANUP_STRIKES: u8 = 3;

/// 🪦️ Faults per owner, named by instance and unit.
#[derive(Default)]
pub struct CleanupStrikes(Vec<((u32, u64), u8)>);

thread_local! {
    pub static CLEANUP_STRIKES: std::cell::RefCell<CleanupStrikes> = const { std::cell::RefCell::new(CleanupStrikes::new()) };
}

impl CleanupStrikes {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn set_aside(&self, owner: (u32, u64)) -> bool {
        self.0.iter().any(|(held, faults)| *held == owner && *faults >= OWNER_CLEANUP_STRIKES)
    }

    /// 🧽️ A clean step forgets the faults of an owner that is not set aside.
    pub fn cleaned(&mut self, owner: (u32, u64)) {
        self.0.retain(|(held, faults)| *held != owner || *faults >= OWNER_CLEANUP_STRIKES);
    }

    /// 🥊️ Counts one fault and answers true exactly once, on the fault that sets the owner aside.
    pub fn struck(&mut self, owner: (u32, u64)) -> bool {
        let index = self.0.iter().position(|(held, _)| *held == owner).unwrap_or_else(|| {
            self.0.push((owner, 0));
            self.0.len() - 1
        });
        let faults = &mut self.0[index].1;
        if *faults >= OWNER_CLEANUP_STRIKES {
            return false;
        }
        *faults += 1;
        *faults == OWNER_CLEANUP_STRIKES
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
