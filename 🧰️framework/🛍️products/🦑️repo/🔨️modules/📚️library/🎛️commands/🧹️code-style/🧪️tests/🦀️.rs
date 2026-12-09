use super::*;
use serde_json::Value;
use std::cell::RefCell;

struct Fake { seen: RefCell<Vec<(String, Vec<String>)>>, code: i32, status: Vec<u8> }

impl Fake { fn new(code: i32, status: &[u8]) -> Self { Self { seen: RefCell::new(Vec::new()), code, status: status.to_vec() } } }

impl Runner for Fake {
    fn run(&self, tool: &str, arguments: &[String], _: &Path, _: &dyn Fn() -> bool) -> Result<i32, Text> {
        self.seen.borrow_mut().push((tool.to_owned(), arguments.to_vec()));
        Ok(self.code)
    }

    fn capture(&self, tool: &str, arguments: &[String], _: &Path) -> Result<(i32, Vec<u8>), Text> {
        self.seen.borrow_mut().push((tool.to_owned(), arguments.to_vec()));
        Ok((0, self.status.clone()))
    }
}

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

fn strings(values: &[&str]) -> Vec<String> { values.iter().map(|word| (*word).to_owned()).collect() }

#[test]
fn lint_plans_match_the_retired_typescript_command() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    assert!(!fixture["cases"].as_array().unwrap().is_empty());
    for row in fixture["cases"].as_array().unwrap() {
        let expected: Vec<(String, Vec<String>)> = row["calls"].as_array().unwrap().iter().map(|call| (call["tool"].as_str().unwrap().to_owned(), words(&call["arguments"]))).collect();
        let actual = match plan_lint(&words(&row["segments"])) {
            Plan::Complete => Vec::new(),
            Plan::Run { tool, arguments } => vec![(tool.to_owned(), arguments)],
        };
        assert_eq!(actual, expected, "{row}");
        assert_eq!(row["stdout"].as_array().unwrap().len(), usize::from(expected.is_empty()), "{row}");
    }
}

#[test]
fn lint_runs_its_target_once_and_maps_the_exit_code() {
    let never = || false;
    for (code, expected) in [(0, 0), (130, 130), (3, 1)] {
        let runner = Fake::new(code, b"");
        assert_eq!(run(Command::Lint, Path::new("/r"), Some("de"), &[], &runner, &never), expected);
        assert_eq!(runner.seen.borrow()[0], ("repo".to_owned(), strings(&["run", LINT_TARGET])));
    }
    let runner = Fake::new(1, b"");
    assert_eq!(run(Command::Lint, Path::new("/r"), None, &strings(&["repo"]), &runner, &never), 0);
    assert!(runner.seen.borrow().is_empty());
}

#[test]
fn format_checks_by_default_and_writes_only_when_asked() {
    assert_eq!(plan_format(&[]).unwrap(), FormatPlan { write: false, scope: Scope::Changed });
    assert_eq!(plan_format(&strings(&["--check"])).unwrap(), FormatPlan { write: false, scope: Scope::Changed });
    assert_eq!(plan_format(&strings(&["--write", "a.ts"])).unwrap(), FormatPlan { write: true, scope: Scope::Paths(strings(&["a.ts"])) });
    assert_eq!(plan_format(&strings(&["--all"])).unwrap(), FormatPlan { write: true, scope: Scope::All });
    assert_eq!(plan_format(&strings(&["--", "--odd.ts"])).unwrap().scope, Scope::Paths(strings(&["--odd.ts"])));
    for refused in [&["--check", "--write"][..], &["--check", "--all"], &["--all", "a.ts"], &["--bogus"]] {
        let error = plan_format(&strings(refused)).unwrap_err();
        assert!(error.render(None).contains(" / "), "{refused:?}");
    }
}

#[test]
fn the_changed_files_come_from_the_porcelain_status() {
    let status = b" M a.ts\0?? new file.md\0R  to.ts\0from.ts\0 D gone.ts\0A  \xF0\x9F\xA6\x80.rs\0 M missing.ts\0";
    let present = |path: &str| path != "gone.ts" && path != "missing.ts";
    assert_eq!(changed_files(status, &present), strings(&["a.ts", "new file.md", "to.ts", "\u{1F980}.rs"]));
}

#[test]
fn format_runs_the_pinned_tool_on_the_changed_scope_without_writing() {
    let never = || false;
    let runner = Fake::new(0, b" M zzz-does-not-exist.ts\0");
    assert_eq!(run(Command::Format, Path::new("/"), Some("en"), &[], &runner, &never), 0);
    assert_eq!(runner.seen.borrow().len(), 1);
    assert_eq!(runner.seen.borrow()[0].0, "git");

    let runner = Fake::new(1, b"");
    assert_eq!(run(Command::Format, Path::new("/"), Some("en"), &strings(&["a.ts", "b.ts"]), &runner, &never), 1);
    assert_eq!(runner.seen.borrow()[0], ("prettier".to_owned(), strings(&["--check", "--ignore-unknown", "a.ts", "b.ts"])));

    let runner = Fake::new(0, b"");
    assert_eq!(run(Command::Format, Path::new("/"), Some("de"), &strings(&["--all"]), &runner, &never), 0);
    assert_eq!(runner.seen.borrow()[0], ("prettier".to_owned(), strings(&["--write", "--ignore-unknown", "."])));
}

#[test]
fn format_batches_large_selections_and_stops_on_cancellation() {
    let names: Vec<String> = (0..BATCH + 1).map(|index| format!("f{index}.ts")).collect();
    let runner = Fake::new(0, b"");
    assert_eq!(run(Command::Format, Path::new("/"), None, &names, &runner, &|| false), 0);
    assert_eq!(runner.seen.borrow().len(), 2);
    let runner = Fake::new(130, b"");
    assert_eq!(run(Command::Format, Path::new("/"), None, &names, &runner, &|| false), 130);
    assert_eq!(runner.seen.borrow().len(), 1);
}

#[test]
fn messages_speak_both_languages() {
    let text = Text::new("a", "b");
    assert_eq!((text.render(Some("de")), text.render(Some("en")), text.render(None)), ("b".to_owned(), "a".to_owned(), "a / b".to_owned()));
}

#[test]
fn a_missing_tool_is_reported_and_a_cancellation_stops_the_child() {
    let runner = RegistryRunner { executable: PathBuf::from("/nonexistent/semio-repo") };
    assert!(runner.run("repo", &[], Path::new("/"), &|| false).is_err());
    assert!(runner.capture("repo", &[], Path::new("/")).is_err());
    #[cfg(unix)]
    {
        let runner = RegistryRunner { executable: PathBuf::from("/bin/sleep") };
        assert_eq!(runner.run("repo", &strings(&["30"]), Path::new("/"), &|| true), Ok(130));
        assert_eq!(runner.run("repo", &strings(&["0"]), Path::new("/"), &|| false), Ok(0));
    }
}
