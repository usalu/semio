//! 🧪️ A guest close that never settles must hand control back within its wall budget.

use super::*;

fn status(name: &str) -> GuestPollSessionStatus {
    match name {
        "Pending" => GuestPollSessionStatus::Pending,
        "Delivered" => GuestPollSessionStatus::Delivered,
        "Closed" => GuestPollSessionStatus::Closed,
        "Refused" => GuestPollSessionStatus::Refused,
        other => panic!("unknown status {other}"),
    }
}

#[test]
fn close_within_returns_inside_its_budget_for_a_stub_that_never_settles() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("close-budget.json")).unwrap();
    let budget = std::time::Duration::from_millis(corpus["budgetMilliseconds"].as_u64().unwrap());
    let ceiling = std::time::Duration::from_millis(corpus["maximumElapsedMilliseconds"].as_u64().unwrap());
    for (name, case) in corpus["cases"].as_object().unwrap() {
        let steps: Vec<GuestPollSessionStatus> = case["steps"].as_array().unwrap().iter().map(|step| status(step.as_str().unwrap())).collect();
        let mut index = 0;
        let started = std::time::Instant::now();
        let closed = close_within(budget, || {
            let current = steps[index.min(steps.len() - 1)];
            index += 1;
            current
        });
        assert_eq!(closed, case["closed"].as_bool().unwrap(), "{name}");
        assert!(started.elapsed() < ceiling, "{name} took {:?}", started.elapsed());
    }
}
