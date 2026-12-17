use super::*;
use std::cell::Cell;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn schema() -> serde_json::Value { serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap() }

fn lines(case: &serde_json::Value) -> Vec<String> { case["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect() }

/// 🧪️ Every recorded cargo stream yields the diagnostics, counts and outcome the language-agnostic fixture declares.
#[test]
fn recorded_streams_report_every_diagnostic_and_the_outcome() {
    for case in fixture()["cases"].as_array().unwrap() {
        let mut seen = Vec::new();
        let report = run(lines(case), case["crates"].as_u64().unwrap() as u32, || false, |progress| seen.push(*progress));
        assert_eq!(report.outcome.name(), case["outcome"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(report.progress.errors as u64, case["errors"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(report.progress.crates_done as u64, case["done"].as_u64().unwrap(), "{}", case["name"]);
        let expected: Vec<(String, Option<String>, bool, String, u64, u64)> = case["diagnostics"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_str().map(str::to_owned), row[2].as_bool().unwrap(), row[3].as_str().unwrap().to_owned(), row[4].as_u64().unwrap(), row[5].as_u64().unwrap())).collect();
        let actual: Vec<_> = report.diagnostics.iter().map(|d| (d.crate_name.clone(), d.code.clone(), d.error, d.file.clone().unwrap(), d.line.unwrap() as u64, d.column.unwrap() as u64)).collect();
        assert_eq!(actual, expected, "{}", case["name"]);
        assert!(seen.windows(2).all(|pair| pair[0].crates_done <= pair[1].crates_done && pair[0].errors <= pair[1].errors), "progress is monotonic");
    }
}

/// 🧪️ Cancelling mid-stream stops reading at once and never reports a clean or broken verdict.
#[test]
fn cancellation_stops_the_stream_and_reports_cancelled() {
    let fixture = fixture();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == fixture["cancelCase"]).unwrap();
    let consumed = Cell::new(0usize);
    let limit = fixture["cancelAfterLines"].as_u64().unwrap() as usize;
    let stream = lines(case).into_iter().inspect(|_| consumed.set(consumed.get() + 1));
    let report = run(stream, 3, || consumed.get() > limit, |_| {});
    assert_eq!(report.outcome, Outcome::Cancelled);
    assert_eq!(consumed.get(), limit + 1);
    assert_ne!(report.outcome.exit_code(), 0);
}

/// 🧪️ The exit codes and the outcome names are the ones the schema declares.
#[test]
fn outcomes_match_the_schema() {
    let schema = schema();
    for outcome in [Outcome::Clean, Outcome::Broken, Outcome::Cancelled, Outcome::Unavailable] {
        assert!(schema["outcomes"].as_array().unwrap().iter().any(|name| name == outcome.name()));
        assert_eq!(schema["exitCodes"][outcome.name()].as_i64().unwrap(), outcome.exit_code() as i64);
    }
}

/// 🧪️ Every text key exists in English and German and equals the schema catalogue.
#[test]
fn texts_are_complete_in_english_and_german_and_equal_the_schema() {
    let schema = schema();
    for (text, key) in Text::ALL {
        assert_eq!(schema["texts"][key]["en"].as_str().unwrap(), text.template(Language::En), "{key} en");
        assert_eq!(schema["texts"][key]["de"].as_str().unwrap(), text.template(Language::De), "{key} de");
    }
    assert_eq!(schema["texts"].as_object().unwrap().len(), Text::ALL.len());
}

/// 🧪️ The verdict line and the grouped listing name every broken crate in the chosen language.
#[test]
fn broken_report_groups_by_crate_and_speaks_both_languages() {
    let fixture = fixture();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == "three-errors-two-crates").unwrap();
    let report = run(lines(case), 3, || false, |_| {});
    assert_eq!(report.broken_crates(), vec!["b", "c"]);
    assert!(report.render(Language::En, "").ends_with("Launch stopped: 3 errors in 2 crates"));
    assert!(report.render(Language::De, "").ends_with("Start abgebrochen: 3 Fehler in 2 Crates"));
    assert!(report.render(Language::En, "").contains("E0599 b/t.rs:14 no method frame"));
}

/// 🧪️ The words after the global prefix are the projects and the options; anything else is no prelaunch call.
#[test]
fn the_request_reads_projects_configuration_and_language() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let request = read_request(&words("--language=de prelaunch os-alpha os-beta -c release"), None).unwrap().unwrap();
    assert_eq!(request, Request { projects: vec!["os-alpha".into(), "os-beta".into()], configuration: "release".into(), language: Some(Language::De) });
    let spoken = read_request(&words("prelaunch os-alpha --language en"), Some("de")).unwrap().unwrap();
    assert_eq!((spoken.language, spoken.configuration.as_str()), (Some(Language::En), "prototype"));
    let ended = read_request(&words("prelaunch --configuration=release -- -odd a"), None).unwrap().unwrap();
    assert_eq!((ended.projects, ended.configuration.as_str()), (vec!["-odd".to_owned(), "a".to_owned()], "release"));
    assert!(read_request(&words("--language en"), None).is_none());
    assert!(read_request(&words("cargo prelaunch"), None).is_none());
    assert!(read_request(&words("prelaunch os-alpha --bogus"), None).unwrap().is_err());
}

/// 🧪️ The check runs `cargo check --keep-going --tests` with JSON messages through the repo cargo path for every package.
#[test]
fn the_check_arguments_keep_going_through_the_repo_cargo_path() {
    let arguments = check_arguments("prototype", &["a".to_owned(), "b".to_owned()]);
    assert_eq!(arguments, ["cargo", "--store=shared", "--configuration=prototype", "--", "check", "--keep-going", "--tests", "--message-format=json", "-p", "a", "-p", "b"]);
}

/// 🧪️ A project id or a package name maps to its workspace package, and an unknown project to none.
#[test]
fn a_project_maps_to_its_cargo_package() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let root = artifacts.join(format!("semio-prelaunch-{}", std::process::id()));
    let member = root.join("crate/a");
    std::fs::create_dir_all(&member).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = [\n    \"crate/a\",\n]\n").unwrap();
    std::fs::write(member.join("Cargo.toml"), "[package]\nname = \"semio-alpha\"\n\n[package.metadata.semio]\nid = \"os-alpha\"\n").unwrap();
    assert_eq!(packages_of(&root, "os-alpha"), ["semio-alpha"]);
    assert_eq!(packages_of(&root, "semio-alpha"), ["semio-alpha"]);
    assert!(packages_of(&root, "web-only").is_empty());
    assert_eq!(check(&root, &Request { projects: vec!["web-only".into()], configuration: "prototype".into(), language: Some(Language::En) }, &|| false), 0);
    assert_eq!(check(&root, &Request { projects: Vec::new(), configuration: "prototype".into(), language: Some(Language::En) }, &|| false), 75);
    std::fs::remove_dir_all(&root).unwrap();
}

/// 🧪️ Verifies the actual child status together with Cargo's streamed completion and diagnostics.
#[test]
fn child_exit_and_stream_must_agree_before_prelaunch_succeeds() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/child-exit.json")).unwrap();
    for case in cases {
        let cancel = case["cancel"].as_str().unwrap();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", "tests::scripted_cargo_child", "--nocapture"])
            .env("SEMIO_PRELAUNCH_CHILD_CASE", case.to_string());
        let started = std::time::Instant::now();
        let (report, reason) = run_child(command, &|| cancel == "before"
            || cancel == "during" && started.elapsed() > Duration::from_millis(100), |_| {}).unwrap();
        assert_eq!(report.outcome.name(), case["outcome"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(i64::from(report.outcome.exit_code()), case["expected"].as_i64().unwrap(), "{}", case["name"]);
        if report.outcome == Outcome::Unavailable {
            assert!(reason.contains(&case["code"].to_string()), "{reason}");
        }
    }
}

#[test]
fn scripted_cargo_child() {
    let Ok(input) = std::env::var("SEMIO_PRELAUNCH_CHILD_CASE") else { return };
    let case: serde_json::Value = serde_json::from_str(&input).unwrap();
    for _ in 0..case["errors"].as_u64().unwrap() {
        println!("{}", serde_json::json!({"reason":"compiler-message","target":{"name":"fixture"},
            "message":{"level":"error","message":"fixture compiler error"}}));
    }
    if let Some(success) = case["finish"].as_bool() {
        println!("{}", serde_json::json!({"reason":"build-finished","success":success}));
    }
    if let Some(diagnostic) = case["diagnostic"].as_str().filter(|line| !line.is_empty()) {
        eprintln!("{diagnostic}");
    }
    use std::io::Write;
    io::stdout().flush().unwrap();
    if case["cancel"] == "during" { thread::sleep(Duration::from_secs(8)); }
    std::process::exit(case["code"].as_i64().unwrap() as i32);
}
