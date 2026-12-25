//! 🧪️ The findings tree: rows that name entities carry a selection, in both languages.

use super::*;

fn built(locale: Locale) -> String {
    let mut model = crate::examples::demo::model();
    model.zones[0].multiplier = 2;
    let snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let tree = model_section(PanelTreeBuilder::new("law").expect("tree"), &TreeWindows::unhosted(), "law.findings", &snapshot, None, locale).and_then(PanelTreeBuilder::build).expect("findings tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("findings tree projection")
}

#[test]
fn a_finding_row_selects_what_it_names() {
    for (locale, title) in [(Locale::En, "Simulation limits"), (Locale::De, "Grenzen der Simulation")] {
        let json = built(locale);
        for expected in [title, "law.findings.0", INTERACTION_SELECT_ACTION_ID, ENERGY_MODEL_INTERACTION_DOMAIN] {
            assert!(json.contains(expected), "{expected}: {json}");
        }
    }
}
