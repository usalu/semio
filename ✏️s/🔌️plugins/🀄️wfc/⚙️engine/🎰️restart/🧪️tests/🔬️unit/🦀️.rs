use super::*;

#[test]
fn luby_and_budgets_match_the_language_agnostic_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for (i, expected) in fixture["luby"].as_array().unwrap().iter().enumerate() {
        assert_eq!(luby(i as u64 + 1), expected.as_u64().unwrap(), "luby({})", i + 1);
    }
    for row in fixture["budgets"].as_array().unwrap() {
        let unit = row["unit"].as_u64().unwrap_or(0);
        let schedule = match row["schedule"].as_str().unwrap() {
            "never" => RestartSchedule::Never,
            "fixed" => RestartSchedule::Fixed(unit),
            "geometric" => RestartSchedule::Geometric { base: unit, factor: row["factor"].as_f64().unwrap() },
            _ => RestartSchedule::Luby(unit),
        };
        for (attempt, expected) in row["budgets"].as_array().unwrap().iter().enumerate() {
            assert_eq!(schedule.backtrack_budget(attempt as u64), expected.as_u64(), "{row} attempt {attempt}");
        }
    }
}

#[test]
fn luby_never_overflows_or_loops_on_extreme_input() {
    assert_eq!(luby(0), 1);
    assert!(luby(u64::MAX) >= 1);
    assert!(RestartSchedule::Luby(u64::MAX).backtrack_budget(u64::MAX).is_some());
}
