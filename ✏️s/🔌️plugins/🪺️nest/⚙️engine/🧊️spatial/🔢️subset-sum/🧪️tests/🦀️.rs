//! 🧪️ The retained priority against its neutral volume fixture.
use super::PriorityWork;

#[test]
fn fixture_yields_the_same_stable_queue_at_every_budget() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("priority.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let values = |name| case[name].as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect::<Vec<_>>();
        let volumes = values("volumes"); let present = values("present");
        let queue: Vec<usize> = case["queue"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect();
        let expected: Vec<usize> = case["expected"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect();
        for budget in fixture["budgets"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize) {
            let mut work = PriorityWork::new(case["limit"].as_f64(), present.len(), queue.clone());
            assert_eq!(work.advance(0, |i| present[i], |i| volumes[i]), 0);
            while !work.is_complete() { let used = work.advance(budget, |i| present[i], |i| volumes[i]); assert!(used > 0 && used <= budget); }
            assert_eq!(work.finish().unwrap(), expected);
        }
        let mut work = PriorityWork::new(case["limit"].as_f64(), present.len(), queue.clone());
        work.advance(3, |i| present[i], |i| volumes[i]); assert_eq!(work.cancel(), queue);
    }
}
