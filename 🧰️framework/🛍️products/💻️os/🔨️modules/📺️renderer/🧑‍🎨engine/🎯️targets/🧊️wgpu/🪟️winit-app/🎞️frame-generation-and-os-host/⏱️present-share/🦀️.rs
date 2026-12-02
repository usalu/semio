//! ⏱️ Bounded presentation opportunities under one caller-owned work loan.

pub(super) trait PresentBudget {
    fn should_yield(&self) -> bool;
    fn remaining(&self) -> u64;
    fn charge(&mut self);
}

pub(super) fn drive_present_share<C: PresentBudget, T>(budget: &mut C, mut step: impl FnMut(&mut C) -> (T, bool, bool)) -> Option<T> {
    let mut last = None;
    for _ in 0..64 {
        if budget.should_yield() { break; }
        let before = budget.remaining();
        let (result, again, publication) = step(budget);
        if !publication && budget.remaining() == before { budget.charge(); }
        last = Some(result);
        if !again { break; }
    }
    last
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
