use super::*;
use serde_json::Value;

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

#[test]
fn plans_match_the_typescript_router() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🛣️subcommand-router/🔣️.json")).unwrap();
    for row in fixture["plans"].as_array().unwrap() {
        let segments = words(&row["segments"]);
        let result = plan(&segments);
        match (row.get("owner"), row["refusal"].as_str()) {
            (Some(owner), None) => assert_eq!(result.unwrap(), words(owner)[0], "{row}"),
            (None, Some(message)) => assert_eq!(result.unwrap_err().en, message, "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn refusals_speak_both_languages() {
    let refusal = plan(&["bogus".to_owned()]).unwrap_err();
    assert!(refusal.render(Some("de")).starts_with("unbekannter Schema-Unterbefehl: \"bogus\""));
    assert!(refusal.render(None).contains(" / "));
}

#[test]
fn a_refused_subcommand_exits_one_without_running_anything() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let never = || false;
    let context = semio_framework_repo_command_context::Context { root: std::path::Path::new("/r"), language: "de", cancelled: &never };
    assert_eq!(dispatch(&context, &[], &mut out, &mut err), 1);
    assert!(out.is_empty() && String::from_utf8(err).unwrap().starts_with("[schema] unbekannter"));
}

#[path = "🛠️gates/🦀️.rs"]
mod gates;
