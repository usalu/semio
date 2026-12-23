//! 🧪️ The inspector builds a body for every kind of selection in both languages, also for names past one UI text.

use super::*;
use semio_plugin::artifact_app_laws::{project_and_retire_fixture_tree, FixtureUiArena};

#[test]
fn every_selection_renders_its_own_body_in_both_languages() {
    let _arena = FixtureUiArena::admit();
    let mut document = crate::examples::grid2d::pipes::document();
    document.tiles[0].label = Some("ü".repeat(600));
    let selections: [Vec<String>; 5] = [
        Vec::new(),
        vec![cells::cell_id(3, 3)],
        vec![cells::cell_id(0, 0), cells::cell_id(3, 3)],
        vec![cells::tile_target_id(&document.tiles[0].id)],
        vec![cells::rule_target_id(&document.rules[0].id)],
    ];
    let mut bodies = Vec::new();
    for locale in [Locale::En, Locale::De] {
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        for selected in &selections {
            let body = render(&document, &view, selected, None).unwrap_or_else(|error| panic!("{locale:?} {selected:?}: {error:?}"));
            let body = format!("{:?}", project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(body)).expect("the body projects"));
            assert!(!bodies.contains(&body), "{locale:?} {selected:?} repeats another body");
            bodies.push(body);
        }
    }
}
