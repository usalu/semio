//! 🧪️ Original presentation opportunity budgets and terminal conditions.

use super::*;

struct Budget { fuel: u64, items: u64, cancelled: bool, expired: bool }
impl Default for Budget { fn default() -> Self { Self { fuel: 0, items: 10, cancelled: false, expired: false } } }
impl PresentBudget for Budget {
    fn should_yield(&self) -> bool { self.fuel == 0 || self.items == 0 || self.cancelled || self.expired }
    fn remaining(&self) -> u64 { self.fuel }
    fn charge(&mut self) { self.fuel -= 1; }
}

#[test]
fn bounds_and_prices_pending_opportunities() {
    let mut budget = Budget { fuel: 100, ..Default::default() };
    let mut calls = 0;
    let result = drive_present_share(&mut budget, |_| { calls += 1; (calls, true, false) });
    assert_eq!((calls, budget.fuel, result), (64, 36, Some(64)));
    let mut budget = Budget { fuel: 3, ..Default::default() };
    let mut calls = 0;
    drive_present_share(&mut budget, |cx| { calls += 1; cx.fuel -= 1; ((), true, false) });
    assert_eq!((calls, budget.fuel), (3, 0));
}

#[test]
fn stops_at_terminal_retry_cancellation_or_deadline() {
    let mut budget = Budget { fuel: 10, ..Default::default() };
    let mut calls = 0;
    let result = drive_present_share(&mut budget, |_| { calls += 1; (calls, calls < 3, false) });
    assert_eq!((calls, budget.fuel, result), (3, 7, Some(3)));
    for mut budget in [Budget { fuel: 3, cancelled: true, ..Default::default() }, Budget { fuel: 3, expired: true, ..Default::default() }, Budget::default()] {
        assert_eq!(drive_present_share(&mut budget, |_| (1, true, false)), None);
    }
    for cancel in [true, false] {
        let mut budget = Budget { fuel: 10, ..Default::default() };
        let mut calls = 0;
        let result = drive_present_share(&mut budget, |cx| { calls += 1; cx.cancelled = cancel; cx.expired = !cancel; (calls, true, false) });
        assert_eq!((calls, budget.fuel, result), (1, 9, Some(1)));
    }
}

#[test]
fn shared_budget_cases() {
    for row in include_str!("🧫️cases.csv").lines().skip(1) {
        let fields: Vec<u64> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let mut budget = Budget { fuel: fields[0], ..Default::default() };
        let mut calls = 0;
        drive_present_share(&mut budget, |cx| {
            calls += 1;
            cx.cancelled = fields[2] == calls;
            cx.expired = fields[3] == calls;
            ((), fields[1] != calls, false)
        });
        assert_eq!((calls, budget.fuel), (fields[4], fields[5]));
    }
}

#[test]
fn one_work_unit_can_advance_or_fund_completion() {
    let mut budget = Budget { fuel: 1, ..Default::default() };
    assert_eq!(drive_present_share(&mut budget, |_| ("pending", true, false)), Some("pending"));
    assert_eq!(budget.fuel, 0);
    let mut budget = Budget { fuel: 1, ..Default::default() };
    assert_eq!(drive_present_share(&mut budget, |_| ("complete", false, true)), Some("complete"));
    assert_eq!(budget.fuel, 1);
}

#[test]
fn one_item_turn_stops_after_the_pump_spends_it() {
    let mut budget = Budget { fuel: 10, items: 1, ..Default::default() };
    let mut calls = 0;
    drive_present_share(&mut budget, |cx| { calls += 1; cx.items -= 1; ((), true, false) });
    assert_eq!((calls, budget.items, budget.fuel), (1, 0, 9));
}
