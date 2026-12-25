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
            let body = render(&document, &view, selected, None, None).unwrap_or_else(|error| panic!("{locale:?} {selected:?}: {error:?}"));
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

#[test]
fn the_candidate_list_says_what_it_computes_in_both_languages() {
    let complete = Consistent::default();
    let contradicted = Consistent { unsatisfiable: true, ..Consistent::default() };
    for (locale, open, broken) in [(Locale::En, "by the rules", "contradict"), (Locale::De, "nach Regeln", "widerspruch")] {
        assert!(candidates_heading(&complete, locale).contains(open));
        assert!(candidates_heading(&contradicted, locale).contains(broken));
    }
}

/// 🧵️ One tick over the pipes grid: cell 0 decided and just narrowed, cell 1 rewound after a contradiction, cell 2 without a tile.
fn tick(document: &Grid2dSnapshot) -> Grid2dFillPayload {
    use semio_s_plugin_wfc_engine::{bitset::PatternSet, ids::PatternId};
    let tiles = document.tiles.len();
    let only = |members: &[usize]| {
        let mut domain = PatternSet::new_empty(tiles);
        for member in members {
            domain.set(PatternId::from_index(*member), true);
        }
        domain
    };
    let domains = [only(&[1]), only(&[0, 1]), only(&[])];
    let (encoding, records) = cells::encode_domains(tiles, domains.iter().enumerate().map(|(index, domain)| (index as u32, domain)));
    Grid2dFillPayload {
        width: document.width,
        height: document.height,
        tiles: document.tiles.iter().map(|tile| tile.id.clone()).collect(),
        encoding: encoding.into(),
        cells: records,
        wave: vec![0],
        contradiction_cell: Some(1),
        ..Default::default()
    }
}

fn solving() -> Grid2dSnapshot {
    let mut document = crate::examples::grid2d::pipes::document();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    document
}

fn searched(document: &Grid2dSnapshot, live: &Grid2dFillPayload, selected: &[(u32, u32)], locale: Locale) -> Vec<(String, String)> {
    search_rows(document, live, selected, locale).into_iter().map(|row| (row.key.trim_start_matches(&format!("{ROOT}.")).to_string(), row.value)).collect()
}

fn value<'a>(rows: &'a [(String, String)], key: &str) -> Option<&'a str> {
    rows.iter().find(|row| row.0 == key).map(|row| row.1.as_str())
}

#[test]
fn the_solve_rows_follow_the_selection_in_both_languages() {
    let document = solving();
    let live = tick(&document);
    let decided = searched(&document, &live, &[(0, 0)], Locale::En);
    assert_eq!((value(&decided, "search.state"), value(&decided, "search.step")), (Some("Decided by the search"), Some("≈ narrowed just now")));
    let open = searched(&document, &live, &[(1, 0)], Locale::De);
    assert_eq!((value(&open, "search.state"), value(&open, "search.step")), (Some("Offen"), Some("⚠ Widerspruch, zurückgenommen · 2 wieder möglich")));
    let empty = searched(&document, &live, &[(2, 0)], Locale::En);
    assert_eq!((value(&empty, "search.state"), value(&empty, "search.step")), (Some("Contradicted"), Some("⚠ no tile fits")));
    let several = searched(&document, &live, &[(0, 0), (1, 0), (2, 0), (3, 0)], Locale::En);
    assert_eq!(
        ["search.decided", "search.open", "search.contradicted", "search.narrowed", "search.takenBack"].map(|key| value(&several, key)),
        [Some("1"), Some("2"), Some("1"), Some("1"), Some("1")]
    );
}

#[test]
fn a_cancelled_run_leaves_no_solve_rows_and_a_stopped_one_stays_readable() {
    use crate::editor::grid2d::modes::edit::{tools::fill, windows::preview};
    use semio_framework_tool_run::ToolRunState;
    let document = solving();
    let bytes = Grid2dFillPayload { done: true, ..tick(&document) }.encode();
    let selected = |state| preview::select_fill_payload(fill::TOOL_ID, state, &[0; 32], bytes.as_slice(), Some([0; 32]));
    assert!(selected(ToolRunState::Aborting).is_none(), "a cancelled run shows nothing");
    let stopped = selected(ToolRunState::Finalized).expect("a run stopped at its limit keeps its last tick");
    let rows = searched(&document, &stopped, &[(0, 0)], Locale::En);
    assert_eq!(value(&rows, "search.state"), Some("Decided by the search"));
    let _arena = FixtureUiArena::admit();
    let view = ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    for (live, offered) in [(Some(&stopped), true), (None, false)] {
        let body = render(&document, &view, &[cells::cell_id(0, 0)], None, live).expect("the inspector builds");
        let body = format!("{:?}", project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(body)).expect("the body projects"));
        assert_eq!(body.contains("Last solve step"), offered, "{body}");
    }
}

#[test]
fn the_step_of_a_cell_fits_its_mark_on_the_board() {
    use crate::editor::grid2d::modes::edit::windows::preview;
    let document = solving();
    let live = tick(&document);
    let layers: serde_json::Value = serde_json::from_str(&preview::layers_json(&document, "", Some(&live), Some([0; 32]), Default::default(), 1.0)).expect("layers");
    let marked = |id: String| layers.as_array().expect("layers").iter().any(|layer| layer["id"] == id.as_str());
    for x in 0..3 {
        let rows = searched(&document, &live, &[(x, 0)], Locale::En);
        let step = value(&rows, "search.step").unwrap_or_default();
        assert_eq!(marked(format!("cell-{x}-0-contradiction-cross")), step.starts_with("⚠ no tile fits"), "({x}, 0) {step}");
        assert_eq!(marked(format!("cell-{x}-0-taken-back")), step.starts_with("⚠ contradicted, taken back"), "({x}, 0) {step}");
    }
}

#[test]
fn every_kind_of_mark_the_board_draws_has_a_legend_row() {
    use crate::editor::grid2d::board::{self, Activity, Board};
    let mut document = solving();
    document.pinned.push(crate::schema::snapshot::WfcPinnedCell2d { x: 0, y: 1, tile_id: document.tiles[0].id.clone() });
    document.masked.push(crate::schema::snapshot::WfcCell2d { x: 1, y: 1 });
    document.restricted.push(crate::schema::snapshot::WfcRestrictedCell2d { x: 2, y: 1, tile_ids: vec![document.tiles[0].id.clone()] });
    let mut domains = vec![CellDomain::full(document.tiles.len()); document.width as usize * document.height as usize];
    domains[0] = CellDomain { count: 1, tiles: vec![0] };
    domains[1] = CellDomain { count: 2, tiles: vec![0, 1] };
    domains[2] = CellDomain { count: 0, tiles: Vec::new() };
    let activity = Activity { active: Some(3), wave: [4].into_iter().collect(), contradiction: Some(1), undone: [5].into_iter().collect() };
    let layers = board::layers(&Board { document: &document, domains: &domains, activity, selected: [(3, 1)].into_iter().collect(), zoom: 100.0 / document.cell_width.min(document.cell_height) });
    let drawn: std::collections::BTreeSet<&str> = layers
        .iter()
        .filter_map(|layer| layer["id"].as_str()?.strip_prefix("cell-"))
        .map(|id| match id.split('-').nth(2) {
            None => "open",
            Some("tile") => "decided",
            Some("candidate") => "candidates",
            Some("count") => "count",
            Some("pin") => "pinned",
            Some("restricted") => "restricted",
            Some("mask") => "masked",
            Some("contradiction") => "contradiction",
            Some("taken") => "takenBack",
            Some("undone") => "undone",
            Some("wave") => "narrowed",
            Some("active") => "active",
            Some("selected") => "selected",
            Some(other) => panic!("no legend row for the mark {other}"),
        })
        .collect();
    for locale in [Locale::En, Locale::De] {
        let rows = legend_rows(locale);
        let listed: std::collections::BTreeSet<&str> = rows.iter().filter_map(|row| row.key.strip_prefix(&format!("{ROOT}.legend."))).collect();
        assert_eq!(listed, drawn, "{locale:?}");
        assert!(rows.iter().all(|row| !row.label.is_empty() && !row.value.is_empty()));
    }
}


fn rows(sections: &[Section], slug: &str) -> Vec<(String, String)> {
    sections.iter().filter(|section| section.0 == slug).flat_map(|section| section.2.iter()).map(|row| (row.key.trim_start_matches(&format!("{ROOT}.")).to_string(), row.value.clone())).collect()
}

#[test]
fn a_grid_without_an_open_cell_reads_solved_and_keeping_needs_a_shown_tile() {
    let mut document = solving();
    let unsolved = summary_sections(&document, None, None, Locale::En);
    assert_eq!(value(&rows(&unsolved, "run"), "result"), Some("Not solved yet"));
    assert!(value(&rows(&unsolved, "run"), "keep-all").is_none());
    assert!(value(&rows(&cell_sections(&document, &[(0, 0)], None, None, Locale::En).1, "actions"), "keep").is_none());
    let tile = document.tiles.iter().find(|tile| tile.id == "empty").expect("the empty pipes tile").id.clone();
    document.pinned = (0..document.height).flat_map(|y| (0..document.width).map(move |x| (x, y))).map(|(x, y)| crate::schema::snapshot::WfcPinnedCell2d { x, y, tile_id: tile.clone() }).collect();
    for (locale, solved) in [(Locale::En, "Solved, every cell decided"), (Locale::De, "Gelöst, jede Zelle festgelegt")] {
        assert_eq!(value(&rows(&summary_sections(&document, None, None, locale), "run"), "result"), Some(solved));
    }
}

#[test]
fn a_cell_no_tile_fits_names_its_cause_in_both_languages() {
    let mut document = solving();
    let tile = document.tiles.iter().find(|tile| tile.id == "pipe-h").expect("the horizontal pipe").id.clone();
    let other = document.tiles.iter().find(|tile| tile.id == "pipe-v").expect("the vertical pipe").id.clone();
    document.pinned = vec![crate::schema::snapshot::WfcPinnedCell2d { x: 0, y: 0, tile_id: tile }, crate::schema::snapshot::WfcPinnedCell2d { x: 1, y: 0, tile_id: other }];
    let consistent = cells::consistent(&document);
    let index = consistent.domains.iter().position(|domain| domain.count == 0).expect("the two pins contradict") as u32;
    let cell = (index % document.width, index / document.width);
    for (locale, pin, around) in [(Locale::En, "Its pin", "around it"), (Locale::De, "Ihre Anheftung", "ringsum")] {
        let expected = if Hand::of(&document).pinned.contains_key(&cell) { pin } else { around };
        let cause = rows(&cell_sections(&document, &[cell], None, None, locale).1, "identity");
        assert!(value(&cause, "cause").is_some_and(|cause| cause.contains(expected)), "{cause:?}");
    }
}

#[test]
fn every_tile_action_carries_the_value_it_sets_because_a_row_press_opens_no_form() {
    let document = crate::examples::grid2d::terrain::document();
    let sections = tile_sections(&document, 0, Locale::En);
    let actions: Vec<_> = sections.iter().flat_map(|(_, _, rows)| rows).flat_map(|row| &row.actions).collect();
    let required = [("change-tile-weight", "weight"), ("change-tile-symmetry", "symmetry"), ("change-rule", "allowed")];
    for (_, _, command, values) in actions {
        assert!(!matches!(*command, "change-tile-label" | "change-tile-media"), "{command} has no value a row could carry");
        for (_, name) in required.iter().filter(|(verb, _)| verb == command) {
            assert!(values.iter().any(|(key, value)| key == name && !value.is_empty()), "{command} without {name}");
        }
    }
    let weight = &sections[0].2[1];
    let heavier = (document.tiles[0].weight + 1.0).to_string();
    assert_eq!(weight.actions[0].3.iter().find(|(key, _)| *key == "weight").map(|(_, value)| value.as_str()), Some(heavier.as_str()));
}

#[test]
fn an_unfinished_run_is_never_summed_up_as_a_solve() {
    let document = solving();
    let live = tick(&document);
    assert!(!live.done);
    let commit = live.as_commit();
    for (locale, opening) in [(Locale::En, "Partly solved · "), (Locale::De, "Teilweise gelöst · ")] {
        let summary = summary_sections(&document, Some(&commit), Some(&live), locale);
        let shown = value(&rows(&summary, "run"), "result").map(str::to_string);
        assert!(shown.as_deref().is_some_and(|shown| shown.starts_with(opening) && shown[opening.len()..].starts_with(&live.decided_count().to_string())), "{shown:?}");
    }
}

#[test]
fn a_finalized_run_that_did_not_finish_still_shows_what_it_decided() {
    use crate::editor::grid2d::modes::edit::{tools::fill, windows::preview};
    use semio_framework_tool_run::ToolRunState;
    let bytes = tick(&solving()).encode();
    let selected = |state| preview::select_fill_payload(fill::TOOL_ID, state, &[0; 32], bytes.as_slice(), Some([0; 32]));
    assert!(selected(ToolRunState::Finalized).is_some(), "finalize keeps what is shown");
    assert!(selected(ToolRunState::Aborted).is_none(), "abort discards");
}
