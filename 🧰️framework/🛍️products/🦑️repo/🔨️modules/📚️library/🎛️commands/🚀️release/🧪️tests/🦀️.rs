use super::*;
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;

struct Fake { seen: RefCell<Vec<(String, Vec<String>)>>, codes: RefCell<Vec<i32>> }

impl Fake {
    fn new(codes: &[i32]) -> Self { Self { seen: RefCell::new(Vec::new()), codes: RefCell::new(codes.to_vec()) } }
}

impl Runner for Fake {
    fn run(&self, tool: &str, arguments: &[String], _: &Path, _: &dyn Fn() -> bool) -> Result<i32, Text> {
        self.seen.borrow_mut().push((tool.to_owned(), arguments.to_vec()));
        Ok(if self.codes.borrow().is_empty() { 0 } else { self.codes.borrow_mut().remove(0) })
    }
    fn capture(&self, tool: &str, arguments: &[String], directory: &Path) -> Result<(i32, Vec<u8>), Text> {
        self.run(tool, arguments, directory, &|| false).map(|code| (code, Vec::new()))
    }
}

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

fn command(name: &str) -> Command { match name { "publish" => Command::Publish, "components" => Command::Components, _ => Command::Release } }

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn refusals_and_calls_match_the_retired_typescript_fronts() {
    let fixture = fixture();
    let (from, to) = (fixture["publishUsageRename"]["from"].as_str().unwrap(), fixture["publishUsageRename"]["to"].as_str().unwrap());
    assert!(fixture["cases"].as_array().unwrap().len() >= 10);
    for row in fixture["cases"].as_array().unwrap() {
        let kind = command(row["command"].as_str().unwrap());
        let planned = plan(kind, &words(&row["segments"]));
        if kind == Command::Publish {
            match (row["status"].as_i64().unwrap(), planned) {
                (0, Ok(planned)) => {
                    let call = &row["calls"][0];
                    assert_eq!((planned.call.tool, planned.call.arguments, planned.ensure_dependencies), (call["command"].as_str().unwrap(), words(&call["arguments"]), false), "{row}");
                    assert_eq!(row["calls"].as_array().unwrap().len(), 1);
                }
                (_, Err(refusal)) => assert_eq!(format!("[publish] {}", refusal.en), row["stderr"][0].as_str().unwrap().replace(from, to), "{row}"),
                (_, other) => panic!("{row}: {other:?}"),
            }
        } else {
            assert_eq!(planned.unwrap_err().en, row["message"].as_str().unwrap(), "{row}");
        }
    }
}

#[test]
fn plans_forward_to_the_owning_targets() {
    for row in fixture()["plans"].as_array().unwrap() {
        let planned = plan(command(row["command"].as_str().unwrap()), &words(&row["segments"])).unwrap();
        assert_eq!(planned.call.arguments, words(&row["arguments"]), "{row}");
        assert_eq!(planned.ensure_dependencies, row["ensureDependencies"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn iteration_routing_matches_the_shared_cases() {
    let law: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let cases = law["iterateSnapshot"]["cases"].as_array().unwrap();
    assert!(cases.len() >= 8);
    for case in cases {
        let expected = if case.get("invalid").is_some() { None } else {
            let args = words(&case["args"]);
            let snapshot = match &case["snapshot"] { Value::Null => Snapshot::Fresh, Value::Bool(_) => Snapshot::Managed, other => Snapshot::Path(other.as_str().unwrap().to_owned()) };
            Some(Iteration { plugin_id: args[0].clone(), snapshot })
        };
        assert_eq!(parse_component_iteration(&words(&case["args"])), expected, "{case}");
    }
}

#[test]
fn the_runtime_law_request_is_refused_like_the_typescript_law() {
    let law: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let request = words(&law["request"]);
    assert!(plan(Command::Components, &request).is_ok());
    assert!(plan(Command::Components, &[]).unwrap_err().en.starts_with(law["refusal"].as_str().unwrap()));
}

#[test]
fn dry_runs_render_the_plan_and_start_nothing() {
    for row in fixture()["dryRun"].as_array().unwrap() {
        let kind = command(row["command"].as_str().unwrap());
        let segments: Vec<String> = words(&row["segments"]).into_iter().filter(|word| word != DRY_RUN).collect();
        let lines = render_plan(kind, &plan(kind, &segments).unwrap(), row["language"].as_str());
        assert_eq!(lines, words(&row["stdout"]), "{row}");
        let runner = Fake::new(&[]);
        assert_eq!(run(kind, Path::new("/nonexistent"), row["language"].as_str(), &words(&row["segments"]), &runner, &|| false), 0);
        assert!(runner.seen.borrow().is_empty());
    }
}

#[test]
fn a_run_provisions_only_when_node_modules_is_missing_and_maps_exit_codes() {
    let never = || false;
    let missing = PathBuf::from("/nonexistent-root");
    let runner = Fake::new(&[]);
    assert_eq!(run(Command::Release, &missing, Some("en"), &[], &runner, &never), 0);
    let seen = runner.seen.borrow();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].1, ["dependencies", "ensure"]);
    assert_eq!(seen[1].1, ["run", RELEASE_TARGET, "--output=stream"]);
    drop(seen);
    let runner = Fake::new(&[3]);
    assert_eq!(run(Command::Components, &missing, Some("de"), &["describe".to_owned(), "x".to_owned()], &runner, &never), 1);
    assert_eq!(runner.seen.borrow().len(), 1);
    for (code, expected) in [(0, 0), (130, 130), (2, 1)] {
        let runner = Fake::new(&[code]);
        assert_eq!(run(Command::Publish, &missing, None, &["os-hub".to_owned()], &runner, &never), expected);
        assert_eq!(runner.seen.borrow().len(), 1);
    }
}

#[test]
fn refusals_start_no_tool() {
    let runner = Fake::new(&[]);
    for (kind, segments) in [(Command::Publish, vec!["nope"]), (Command::Components, vec!["x"]), (Command::Release, vec!["--fresh"])] {
        assert_eq!(run(kind, Path::new("/r"), Some("en"), &segments.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>(), &runner, &|| false), 1);
    }
    assert!(runner.seen.borrow().is_empty());
}

#[test]
fn every_message_speaks_both_languages() {
    for (kind, segments) in [(Command::Publish, vec![]), (Command::Components, vec![]), (Command::Release, vec!["x"])] {
        let refusal = plan(kind, &segments.iter().map(|word: &&str| (*word).to_owned()).collect::<Vec<_>>()).unwrap_err();
        assert_ne!(refusal.en, refusal.de);
        assert!(refusal.render(None).contains(" / "));
    }
}

#[test]
fn a_help_request_prints_the_usage_and_starts_nothing() {
    for row in fixture()["help"].as_array().unwrap() {
        let runner = Fake::new(&[]);
        assert_eq!(run(command(row["command"].as_str().unwrap()), Path::new("/nonexistent"), Some("en"), &words(&row["segments"]), &runner, &|| false), 0, "{row}");
        assert!(runner.seen.borrow().is_empty());
    }
    for kind in [Command::Publish, Command::Components, Command::Release] {
        let text = usage(kind);
        assert_ne!(text.en, text.de);
    }
}

#[test]
fn describe_profile_routes_the_original_build_mode() {
    let law: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in law["profileRouting"]["cases"].as_array().unwrap() {
        let planned = plan(Command::Components, &words(&case["args"])).unwrap();
        let configuration = case["configuration"].as_str().map(|mode| format!("--configuration={mode}"));
        let flags: Vec<_> = planned.call.arguments.iter().take_while(|word| *word != "--").filter(|word| word.starts_with("--configuration=")).cloned().collect();
        assert_eq!(flags, configuration.into_iter().collect::<Vec<_>>(), "{case}");
        assert_eq!(&planned.call.arguments[planned.call.arguments.iter().position(|word| word == "--").unwrap() + 1..], words(&case["args"]).as_slice(), "{case}");
    }
}
