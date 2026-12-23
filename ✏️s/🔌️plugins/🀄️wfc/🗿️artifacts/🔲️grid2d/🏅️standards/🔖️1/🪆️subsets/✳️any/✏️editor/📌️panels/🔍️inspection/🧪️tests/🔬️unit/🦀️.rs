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

#[test]
fn a_tile_a_restriction_excludes_is_listed_as_unavailable_without_a_pin() {
    let _arena = FixtureUiArena::admit();
    let mut document = crate::examples::grid2d::pipes::document();
    let (kept, excluded) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    document.pinned.clear();
    document.masked.clear();
    document.restricted = vec![crate::schema::snapshot::WfcRestrictedCell2d { x: 0, y: 0, tile_ids: vec![kept.clone()] }];
    let selected = [(0, 0), (1, 0)];
    for (locale, unavailable) in [(Locale::En, "Unavailable, excluded by restriction in 1/2"), (Locale::De, "Nicht verfügbar, durch Einschränkung ausgeschlossen in 1/2")] {
        let rows = candidate_rows(&document, &cells::consistent(&document), &selected, locale);
        let row = |tile: &str| rows.iter().find(|row| row.key.ends_with(&format!(".candidate.{tile}"))).expect("a candidate row");
        let actions = |tile: &str| row(tile).actions.iter().map(|action| action.2).collect::<Vec<_>>();
        assert!(row(&excluded).value.starts_with(unavailable), "{}", row(&excluded).value);
        assert_eq!(actions(&excluded), ["restrict-cells"]);
        assert_eq!(actions(&kept), ["pin-cells", "restrict-cells"]);
    }
}
