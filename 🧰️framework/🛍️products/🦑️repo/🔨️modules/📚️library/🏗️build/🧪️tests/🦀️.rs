use super::*;
use serde_json::Value;
use std::cell::RefCell;

struct Fake { seen: RefCell<Vec<(Vec<String>, String)>>, code: i32 }

impl Runner for Fake {
    fn run(&self, arguments: &[String], mode: &str, _: &Path, _: &dyn Fn() -> bool) -> Result<i32, Text> {
        self.seen.borrow_mut().push((arguments.to_vec(), mode.to_owned()));
        Ok(self.code)
    }
}

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

#[test]
fn plans_match_the_retired_router() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🛣️slice-router/🔣️.json")).unwrap();
    for row in fixture["plans"].as_array().unwrap() {
        let result = plan(&words(&row["segments"]), row["mode"].as_str());
        match (row["plan"].as_str(), row["refusal"].as_str()) {
            (Some(expected), None) => {
                let label = match result.unwrap() {
                    Plan::Complete { .. } => "complete".to_owned(),
                    Plan::Owner { slice, .. } => format!("owner {slice}"),
                    Plan::Run { target, mode, rest } => run_arguments(&target, &mode, &rest)[1..].join(" "),
                };
                assert_eq!(label.trim_start_matches("run "), expected.trim_start_matches("run "), "{row}");
            }
            (None, Some(message)) => assert_eq!(result.unwrap_err().en, message, "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn target_leaves_match_the_authored_contract_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🎯️targets/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() { assert_eq!(canonical_target(row["slice"].as_str().unwrap()), row["target"].as_str(), "{row}"); }
}

#[test]
fn an_unset_mode_is_the_prototype_and_refusals_speak_both_languages() {
    assert_eq!(read_mode(None).unwrap(), "prototype");
    let refusal = plan(&["bogus".to_owned()], None).unwrap_err();
    assert_eq!(refusal.render(Some("de")), "Unbekannter Build-Teil: bogus");
    assert!(refusal.render(None).contains(" / "));
}

#[test]
fn a_target_slice_runs_the_operation_once_with_the_mode_and_the_owner_slices_run_the_owner() {
    let never = || false;
    let runner = Fake { seen: RefCell::new(Vec::new()), code: 0 };
    assert_eq!(run(Path::new("/r"), Some("en"), Some("release"), &["assets".to_owned(), "x".to_owned()], &runner, &never), 0);
    assert_eq!(run(Path::new("/r"), Some("en"), None, &["canvas".to_owned(), "fonts".to_owned()], &runner, &never), 0);
    assert_eq!(run(Path::new("/r"), Some("de"), None, &["storybook".to_owned()], &runner, &never), 0);
    let seen = runner.seen.borrow();
    assert_eq!(seen[0], (["run", "@semio-tech/assets:build", "--configuration=release", "--", "x"].map(str::to_owned).to_vec(), "release".to_owned()));
    assert!(seen[1].0[0].ends_with("📜️script.ts") && seen[1].0[1..] == ["build", "canvas", "fonts"]);
    assert!(seen[2].0[1..] == ["build", "storybook"] && seen[2].1 == "prototype");
}

#[test]
fn a_failing_child_fails_and_cancellation_is_passed_on() {
    let never = || false;
    let failing = Fake { seen: RefCell::new(Vec::new()), code: 2 };
    assert_eq!(run(Path::new("/r"), Some("en"), None, &["repo-cli".to_owned()], &failing, &never), 1);
    let cancelled = Fake { seen: RefCell::new(Vec::new()), code: 130 };
    assert_eq!(run(Path::new("/r"), Some("en"), None, &["repo-cli".to_owned()], &cancelled, &never), 130);
    assert_eq!(run(Path::new("/r"), Some("en"), None, &["nope".to_owned()], &failing, &never), 1);
    assert!(failing.seen.borrow().len() == 1);
}

#[test]
fn the_self_runner_stops_a_child_when_cancellation_is_raised() {
    if cfg!(windows) { return; }
    let runner = SelfRunner { executable: PathBuf::from("sleep") };
    assert_eq!(runner.run(&["30".to_owned()], "prototype", Path::new("."), &|| true).unwrap(), 130);
}
