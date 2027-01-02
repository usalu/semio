//! 🧪️ Mounted report owner laws.
use super::*;

#[test]
fn report_surface_renders_in_both_languages() {
    let document = crate::examples::cabinet_panels::document();
    for locale in [Locale::En, Locale::De] {
        let surface = render(&document, locale).expect("report surface");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(surface)).expect("projects");
    }
}

#[test]
fn report_uses_the_active_solver_and_retains_saved_report_when_idle() {
    let source = include_str!("../../🧪️tests/🧫️fixtures/🔣️live-report.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = crate::examples::cabinet_panels::document();
    let run = semio_framework_pack_json::from_json_str(&fixture["runtime"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let check = |rows: &[(String, Vec<String>)], expected: &serde_json::Value| {
        for (id, value) in expected.as_object().unwrap() {
            assert_eq!(rows.iter().find(|row| row.0 == *id).map(|row| row.1[1].as_str()), value.as_str());
        }
    };
    let rows = live_rows(&document, &run, Locale::En);
    check(&rows, &fixture["expected"]);
    assert!(rows.iter().all(|row| row.0 != "cut-length"));
    assert!(crate::scene::tables::report_rows(&document, Locale::En).iter().any(|row| row.0 == "cut-length"));
    document.rules.linear = Some(semio_framework_pack_json::from_json_str(&fixture["linear"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    check(&crate::scene::tables::report_rows(&document, Locale::En), &fixture["linearExpected"]);
}
