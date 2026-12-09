//! 🧪️ The whole-library report equals the TypeScript oracle: area classification, per-area counts and order, the cut list, the report schema and the machine cache folder.

use super::*;

fn oracle() -> Value { serde_json::from_str(include_str!("📄️oracle.json")).expect("oracle") }

#[test]
fn the_summary_equals_the_typescript_oracle() {
    for case in oracle()["cases"].as_array().unwrap() {
        let rows: Vec<Value> = case["files"].as_array().unwrap().iter().map(|file| json!({"file":file,"line":1,"column":1,"code":"TS1","message":"m","checked":true})).collect();
        let report = summarize(&rows, case["atMs"].as_u64().unwrap(), case["seconds"].as_f64().unwrap());
        assert_eq!(report, case["report"]);
        assert!(REPORT_VALIDATOR.validate_json(&report.to_string()).is_ok());
    }
}

#[test]
fn the_areas_equal_the_typescript_oracle() {
    for row in oracle()["areas"].as_array().unwrap() { assert_eq!(area_of(row["file"].as_str().unwrap()), row["area"].as_str().unwrap()); }
}

#[test]
fn the_cache_folder_equals_the_typescript_oracle() {
    for row in oracle()["caches"].as_array().unwrap() {
        let root = row["root"].as_str().unwrap();
        let env = |name: &str| row["env"][name].as_str().map(str::to_owned);
        let found = cache_directory(Path::new(root), &env).unwrap();
        let expected = Path::new(row["directory"].as_str().unwrap());
        assert_eq!(found.file_name(), expected.file_name());
        if row["env"].as_object().is_some_and(|rows| rows.contains_key("SEMIO_TYPECHECK_CACHE")) { assert_eq!(found, expected); }
    }
}

#[test]
fn a_stored_report_round_trips_and_a_malformed_one_reads_as_nothing() {
    let directory = std::env::temp_dir().join(format!("typecheck-library-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    assert!(read_report(&directory).is_none());
    let report = summarize(&[json!({"file":"nowhere/x.ts"})], 5, 0.5);
    publish(&directory.join("library-report.json"), report.to_string().as_bytes()).unwrap();
    assert_eq!(read_report(&directory), Some(report));
    publish(&directory.join("library-report.json"), b"{\"version\":1}").unwrap();
    assert!(read_report(&directory).is_none());
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn a_checkout_without_the_compiler_is_refused_in_both_languages() {
    let directory = std::env::temp_dir().join(format!("typecheck-library-missing-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let message = run(&directory, Duration::from_secs(1), &|| false, &|_| {}).unwrap_err();
    assert!(message.contains(" / ") && message.contains("tsc.js"));
    let _ = fs::remove_dir_all(&directory);
}
