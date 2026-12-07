//! 🧪 Selects original receiving recovery during completed edits and outer retirement.

use super::Phase;

#[test]
fn normal_edit_closure_and_outer_retirement_use_original_receiving() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/🔗️edit-close-routing.json")).unwrap();
    for row in rows {
        let phase = match row["phase"].as_str().unwrap() {
            "edit" => Phase::Edit,
            "closeEdit" => Phase::CloseEdit,
            "seal" => Phase::Seal,
            phase => panic!("unexpected fixture phase {phase}"),
        };
        assert_eq!(
            phase.routes_original_edit_close(row["closing"].as_bool().unwrap()),
            row["originalClose"].as_bool().unwrap(),
            "{row}",
        );
    }
}
