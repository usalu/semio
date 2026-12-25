//! 🔍️ What the inspector shows per selection, in both languages, against the shared fixture.

use super::*;
use semio_ui_locale::Terminology;

fn keys(node: &BuiltNode, out: &mut Vec<String>) {
    out.push(node.key.as_str().to_string());
    for child in node.children.iter() {
        keys(child, out);
    }
}

/// 🧹️ Retires a built tree inside the arena that holds its values.
fn retire(tree: BuiltNode) {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("the tree retires");
}

#[test]
fn every_selection_shows_its_sections_in_english_and_german() {
    let document = crate::examples::blocks::snapshot();
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for locale in Locale::ALL {
        for case in fixture["cases"].as_array().unwrap() {
            let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
            let tree = render(&document, &Grid3dWindowConfig::default(), &names(&case["selected"]), None, &ViewModel::new(locale, Terminology::Native)).expect("the inspector builds");
            let mut found = Vec::new();
            keys(&tree, &mut found);
            for section in names(&case["sections"]) {
                assert!(found.contains(&format!("{ROOT}.{section}")), "{}: section {section}", case["name"]);
            }
            for row in names(&case["rows"]) {
                assert!(found.contains(&row), "{}: row {row} in {found:?}", case["name"]);
            }
            retire(tree);
        }
    }
}

#[test]
fn a_cell_with_more_candidates_than_a_row_lists_counts_the_rest_and_rules_none_out() {
    use crate::schema::snapshot::{Grid3dDirection, Grid3dRule, Grid3dTile};
    let mut document = crate::examples::blocks::snapshot();
    (document.width, document.height, document.depth) = (2, 1, 1);
    (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; 2], vec![1.0], vec![1.0]);
    (document.periodic_x, document.periodic_y, document.periodic_z) = (false, false, false);
    document.tiles = (0..LISTED + 4).map(|at| Grid3dTile { id: format!("t{at:02}"), label: None, weight: 1.0, media: Default::default() }).collect();
    let ids: Vec<String> = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    document.rules = ids.iter().flat_map(|a| ids.iter().map(move |b| Grid3dRule { id: format!("{a}-{b}"), tile_a_id: a.clone(), tile_b_id: b.clone(), direction: Grid3dDirection::Right, allowed: true })).collect();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    for (locale, rest, excluded) in [(Locale::En, "and 4 more", "Excluded"), (Locale::De, "und 4 weitere", "Ausgeschlossen")] {
        let states = crate::schema::scene_internals::volume::document_states(&document);
        let facts = Facts { document: &document, states, marks: Marks::default(), searched: 0..0, keepable: false, locale };
        let candidates = candidate_rows(&facts, &[(0, 0, 0)]);
        assert_eq!(candidates.len(), ids.len(), "every tile has its own row");
        assert!(candidates.iter().all(|row| !row.value.contains(excluded)));
        let neighbours = neighbour_rows(&facts, (0, 0, 0));
        assert!(neighbours.iter().any(|row| row.value.ends_with(rest)), "{:?}", neighbours.iter().map(|row| &row.value).collect::<Vec<_>>());
    }
}

#[test]
fn a_masked_cell_offers_no_candidates() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.restricted.clear();
    let cell = document.masked.first().map(|cell| (cell.x, cell.y, cell.z)).expect("blocks masks a cell");
    for locale in [Locale::En, Locale::De] {
        let states = crate::schema::scene_internals::volume::document_states(&document);
        let facts = Facts { document: &document, states, marks: Marks::default(), searched: 0..0, keepable: false, locale };
        let sections = cell_sections(&facts, &[cell]);
        assert_eq!(sections.iter().map(|section| section.0).collect::<Vec<_>>(), ["identity", "actions"]);
        assert!(sections[0].2.iter().all(|row| !row.key.ends_with(".count") && !row.key.ends_with(".entropy")));
    }
}

#[test]
fn a_taken_back_contradiction_says_how_many_are_possible_again_and_a_real_one_that_none_fits() {
    use crate::editor::grid3d::modes::edit::tools::fill::{cell_code, code_width, pack_codes};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    let tiles = document.tiles.len();
    let cells = document.width as usize * document.height as usize * document.depth as usize;
    for (locale, taken_back, none) in [(Locale::En, "Contradicted, taken back · 2 possible again", "Contradiction: no tile fits"), (Locale::De, "Widerspruch, zurückgenommen · wieder 2 möglich", "Widerspruch: keine Kachel passt")] {
        for (left, state) in [(CellState::Open(2), None), (CellState::Contradiction, Some(none))] {
            let mut codes = vec![cell_code(tiles, CellState::Open(tiles as u32)); cells];
            codes[0] = cell_code(tiles, left);
            let payload = Grid3dFillPayload { tiles: document.tiles.iter().map(|tile| tile.id.clone()).collect(), count: cells as u32, cells: pack_codes(codes, code_width(tiles)), conflict: Some(0), ..Default::default() };
            let (states, marks) = preview::shown_states(&document, Some(&payload));
            let facts = Facts { document: &document, states, marks, searched: 0..cells, keepable: false, locale };
            let identity = cell_sections(&facts, &[(0, 0, 0)]).remove(0).2;
            let value = |key: &str| identity.iter().find(|row| row.key.ends_with(key)).map(|row| row.value.clone());
            assert_eq!(value(".retracted"), state.is_none().then(|| taken_back.to_owned()));
            match state {
                Some(state) => {
                    assert_eq!(value(".state").as_deref(), Some(state));
                    assert_eq!(value(".count").as_deref(), Some("0"));
                    assert_eq!(value(".searched"), None);
                }
                None => assert_eq!(value(".searched").as_deref(), Some("2")),
            }
        }
    }
}


#[test]
fn keep_is_offered_only_for_a_shown_result_and_a_cell_no_tile_fits_names_its_cause() {
    use crate::schema::snapshot::Grid3dPinnedCell;
    let mut document = crate::examples::blocks::snapshot();
    document.masked.clear();
    document.restricted.clear();
    document.pinned = vec![Grid3dPinnedCell { x: 0, y: 0, z: 0, tile_id: "floor".into() }, Grid3dPinnedCell { x: 0, y: 1, z: 0, tile_id: "roof".into() }];
    for (locale, cause, name) in [(Locale::En, "Release a pin", "Floor"), (Locale::De, "lösen", "Floor")] {
        for keepable in [false, true] {
            let states = crate::schema::scene_internals::volume::document_states(&document);
            let facts = Facts { document: &document, states, marks: Marks::default(), searched: 0..0, keepable, locale };
            assert_eq!(action_rows(&facts).iter().any(|row| row.key.ends_with(".keep")), keepable);
            let identity = cell_sections(&facts, &[(0, 1, 0)]).remove(0).2;
            assert!(identity.iter().any(|row| row.key.ends_with(".cause") && row.value.contains(cause)));
            assert_eq!(artifact_panel::tile_name(&document, "floor"), name);
        }
    }
}
