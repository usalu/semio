use super::{complete::{missing, queries, Answer, Answers}, Observation, VersionProbe, TABLE};
use serde_json::Value;

fn answer(value: &Value) -> Answer {
    Answer { exit: value["exit"].as_i64().map(|code| code as i32), output: value["output"].as_str().unwrap().to_owned() }
}

fn spec() -> &'static Value { &TABLE["tools"].as_array().unwrap().iter().find(|row| row["id"] == "rust").unwrap()["complete"] }

#[test]
fn toolchain_completeness_follows_the_shared_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("../../🧩️complete/🧪️tests/🔣️.json")).unwrap();
    let programs = spec()["programs"].as_array().unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let results = &case["results"];
        let answers = Answers {
            programs: programs.iter().map(|program| answer(&results["programs"][program.as_str().unwrap()])).collect(),
            components: answer(&results["components"]),
            targets: answer(&results["targets"]),
        };
        assert_eq!(serde_json::json!(missing(spec(), case["manifest"].as_str().unwrap(), &answers)), case["missing"], "{}", case["name"]);
    }
}

#[test]
fn only_the_toolchain_row_declares_completeness_and_names_the_pinned_toolchain() {
    for row in TABLE["tools"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let selected = VersionProbe::select(&TABLE, id);
        assert_eq!(selected.is_some_and(|probe| probe.completeness().is_some()), id == "rust", "{id}");
    }
    let asked = queries(spec(), "nightly-2026-07-20");
    assert_eq!(asked.programs[0], ["run", "nightly-2026-07-20", "cargo", "--version"]);
    assert!(asked.components.contains(&"nightly-2026-07-20".to_owned()) && asked.targets.contains(&"nightly-2026-07-20".to_owned()));
}

#[test]
fn an_incomplete_toolchain_is_reported_missing_in_both_languages() {
    let probe = VersionProbe::select(&TABLE, "rust").unwrap();
    for (language, expected) in [(Some("en"), "installed but incomplete"), (Some("de"), "unvollständig")] {
        let report = probe.observe(Observation::Incomplete { pin: "nightly-2026-07-20", path: "/fixture/rustup", missing: "program:cargo, target:wasm32-wasip2", language }).0;
        assert_eq!(report["status"], "missing");
        assert_eq!(report["found"], "nightly-2026-07-20");
        let message = report["message"].as_str().unwrap();
        assert!(message.contains(expected) && message.contains("program:cargo, target:wasm32-wasip2") && message.contains("repo tools setup rust"), "{message}");
    }
}
