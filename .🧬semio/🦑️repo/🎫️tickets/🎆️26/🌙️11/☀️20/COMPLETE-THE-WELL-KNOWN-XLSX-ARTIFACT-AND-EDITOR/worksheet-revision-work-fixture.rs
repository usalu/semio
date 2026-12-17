#![allow(dead_code)]
#[derive(Debug)]
pub struct ValueError;
impl ValueError { fn invariant(_: &str) -> Self { Self } }
pub struct RetainedAllocationEffect<'a> {
    remaining: u64, observed: &'a mut u64,
}
impl RetainedAllocationEffect<'_> {
    fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.remaining) }
    fn performed(&mut self, work: u64) -> Result<bool, ValueError> {
        *self.observed += work;
        let admitted = work <= self.remaining;
        self.remaining = self.remaining.saturating_sub(work);
        Ok(admitted)
    }
}
include!("🗑️generated/rev-work/work.rs");

#[test]
fn no_fuel_keeps_the_future_quiet() {
    let mut observed = 0;
    let mut effect = RetainedAllocationEffect { remaining: 0, observed: &mut observed };
    assert!(RevisionPollWork::enter(&mut effect).unwrap().is_none());
    assert_eq!(observed, 0);
}

#[test]
fn one_unit_progress_and_short_poll_charge_actual_work() {
    for (available, actual) in [(1, 0), (1, 1), (2, 1), (17, 2), (64, 64), (99, 5)] {
        let mut observed = 0;
        let mut effect = RetainedAllocationEffect { remaining: available, observed: &mut observed };
        let window = RevisionPollWork::enter(&mut effect).unwrap().unwrap();
        assert_eq!(window.limit(), available.min(64) as usize);
        window.finish(&mut effect, actual).unwrap();
        assert_eq!(observed, (actual as u64).max(1));
    }
}

#[test]
fn impossible_overrun_reports_actual_work_before_refusing() {
    let mut observed = 0;
    let mut effect = RetainedAllocationEffect { remaining: 80, observed: &mut observed };
    let window = RevisionPollWork::enter(&mut effect).unwrap().unwrap();
    assert!(window.finish(&mut effect, 65).is_err());
    assert_eq!(observed, 65);
}
