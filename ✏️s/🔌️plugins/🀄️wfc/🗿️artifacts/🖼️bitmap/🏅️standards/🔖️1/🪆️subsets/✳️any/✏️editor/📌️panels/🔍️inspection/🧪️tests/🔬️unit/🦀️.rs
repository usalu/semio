use super::*;
use crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;
use crate::editor::bitmap::modes::edit::tools::fill::{pack_records, BitmapFillCell, BitmapFillFolds, BitmapFillPayload};
use crate::schema::snapshot::BitmapPixel;
use semio_ui_locale::Terminology;

fn view(locale: Locale) -> ViewModel {
    ViewModel::new(locale, Terminology::Native)
}

fn keys(node: &BuiltNode, found: &mut Vec<String>) {
    found.push(node.key.as_str().to_owned());
    for child in node.children.iter() {
        keys(child, found);
    }
}

fn rendered(selection: Option<&DomainSelection>, locale: Locale) -> Vec<String> {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = BitmapSnapshot::reference_scene();
    let tree = render(&document, &BitmapTransient::default(), None, None, None, selection, &view(locale)).expect("the inspector builds");
    let mut found = Vec::new();
    keys(&tree, &mut found);
    semio_plugin::retire_unplaced(tree);
    found
}

fn selection(granularity: &str, ids: &[String]) -> DomainSelection {
    DomainSelection { anchor_id: ids.first().cloned(), granularity: granularity.into(), ids: ids.to_vec() }
}

fn has(found: &[String], suffix: &str) -> bool {
    found.iter().any(|key| key == &format!("{ROOT}.{suffix}"))
}

#[test]
fn the_details_tab_is_the_frameworks_inspection_tab() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert_eq!(definition.group, PanelGroup::Details);
    assert_eq!(definition.body_key.as_deref(), Some(WFC_BITMAP_BODY_INSPECTION));
}

#[test]
fn nothing_selected_summarises_the_problem_and_lists_the_patterns() {
    for locale in [Locale::En, Locale::De] {
        let found = rendered(None, locale);
        assert!(has(&found, "status") && has(&found, "model") && has(&found, "pattern.0") && has(&found, "legend"), "{found:?}");
    }
}

#[test]
fn one_pixel_shows_its_state_candidates_neighbours_and_actions() {
    let chosen = selection(interaction::GRANULARITY_PIXEL, &[interaction::pixel_id(1, 1)]);
    let found = rendered(Some(&chosen), Locale::En);
    assert!(has(&found, "state") && has(&found, "entropy") && has(&found, "candidate.0") && has(&found, "candidate.0.pin") && has(&found, "candidate.0.toggle") && has(&found, "collapse.run"), "{found:?}");
    assert!(found.contains(&interaction::pixel_id(2, 1)), "{found:?}");
}

#[test]
fn several_pixels_show_shared_values_and_batch_actions_only() {
    let chosen = selection(interaction::GRANULARITY_PIXEL, &[interaction::pixel_id(0, 0), interaction::pixel_id(1, 0)]);
    let found = rendered(Some(&chosen), Locale::En);
    assert!(has(&found, "state.0") && has(&found, "release.run") && !has(&found, "entropy"), "{found:?}");
    assert!(!found.contains(&interaction::pixel_id(2, 0)), "no neighbours for a batch: {found:?}");
}

#[test]
fn keeping_is_offered_to_selected_pixels_only_when_a_solve_shows_one_of_them() {
    let chosen = selection(interaction::GRANULARITY_PIXEL, &[interaction::pixel_id(0, 0)]);
    let found = rendered(Some(&chosen), Locale::En);
    assert!(has(&found, "collapse.run") && has(&found, "release.run") && !has(&found, "keep.run"), "{found:?}");
}

#[test]
fn colours_and_sample_pixels_have_their_own_rows() {
    let colour = selection(interaction::GRANULARITY_COLOR, &[interaction::color_id(1)]);
    assert!(has(&rendered(Some(&colour), Locale::En), "color.1"));
    let sample = selection(interaction::GRANULARITY_SAMPLE, &[interaction::sample_id(2, 1)]);
    assert!(rendered(Some(&sample), Locale::En).contains(&interaction::sample_id(2, 1)));
}

#[test]
fn the_summary_keeps_a_preview_only_while_one_exists() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = BitmapSnapshot::reference_scene();
    let revision = [7; 32];
    let cells = (document.output.width * document.output.height) as usize;
    let preview = BitmapTransient {
        output_pixels: Some(encode_base64(&vec![0; cells])),
        output_width: document.output.width,
        output_height: document.output.height,
        source_revision: encode_base64(&revision),
        ..BitmapTransient::default()
    };
    for (transient, offered) in [(BitmapTransient::default(), false), (preview.clone(), true), (BitmapTransient { contradiction: true, ..preview }, false)] {
        let tree = render(&document, &transient, Some(revision), None, None, None, &view(Locale::En)).expect("the inspector builds");
        let mut found = Vec::new();
        keys(&tree, &mut found);
        semio_plugin::retire_unplaced(tree);
        assert_eq!(has(&found, "keep.run"), offered, "{found:?}");
    }
}

#[test]
fn the_candidate_list_says_it_shows_what_is_left_after_propagation() {
    let document = BitmapSnapshot::reference_scene();
    for (locale, computed, unknown) in [(Locale::En, "Colours after propagation", "Colours"), (Locale::De, "Farben nach der Ausbreitung", "Farben")] {
        let facts = |found| Facts { document: &document, shown: None, found, contradiction: false, search: None, locale };
        assert_eq!(candidates_heading(&facts(propagation::candidates(&document, None, None))), computed);
        assert_eq!(candidates_heading(&facts(None)), unknown);
    }
}

/// 🌊️ A running search over the reference output: pixel 0 decided and just narrowed, pixel 1 open and taken back, pixel 2 without a colour.
fn running(app_instance_id: u32) -> semio_framework_tool_run::ToolRunId {
    let document = BitmapSnapshot::reference_scene();
    let id = semio_framework_tool_run::ToolRunId { app_instance_id, run: 1 };
    let cells = [(0, BitmapFillCell { decided: true, color: 1, count: 1, blend: [0; 3] }), (1, BitmapFillCell { count: 2, ..Default::default() })];
    let tick = BitmapFillPayload { width: document.output.width, height: document.output.height, revision: 1, cells: encode_base64(&pack_records(cells)), wave: vec![0], backtrack: vec![1], conflict: Some(2), ..Default::default() };
    BitmapFillFolds::take(id, &tick);
    BitmapFillFolds::paint(id, [(0, [0b10, 0, 0, 0]), (1, [0b11, 0, 0, 0]), (2, [0, 0, 0, 0])].into_iter().collect());
    BitmapFillFolds::view(id, u64::MAX);
    id
}

fn values(run: semio_framework_tool_run::ToolRunId, pixels: &[u32], locale: Locale) -> Vec<(String, String)> {
    let document = BitmapSnapshot::reference_scene();
    let search = BitmapFillFolds::inspect(run, pixels).expect("the run has ticked");
    let facts = Facts { document: &document, shown: None, found: None, contradiction: false, search: Some(search.clone()), locale };
    search_rows(&facts, &search).into_iter().map(|row| (row.key.trim_start_matches(&format!("{ROOT}.")).to_owned(), row.value)).collect()
}

fn value<'a>(rows: &'a [(String, String)], key: &str) -> Option<&'a str> {
    rows.iter().find(|row| row.0 == key).map(|row| row.1.as_str())
}

#[test]
fn the_running_search_follows_the_selection_in_both_languages() {
    let run = running(9001);
    let decided = values(run, &[0], Locale::En);
    assert_eq!((value(&decided, "search.state"), value(&decided, "search.step")), (Some("Decided by the search"), Some("≈ narrowed just now")));
    assert!(value(&decided, "search.colors").is_some_and(|colors| colors.starts_with("1 · Colour 1")), "{decided:?}");
    let open = values(run, &[1], Locale::De);
    assert_eq!((value(&open, "search.state"), value(&open, "search.step")), (Some("Offen"), Some("↶ zurückgenommen")));
    assert!(value(&open, "search.colors").is_some_and(|colors| colors.starts_with("2 · ")), "{open:?}");
    let empty = values(run, &[2], Locale::En);
    assert_eq!((value(&empty, "search.state"), value(&empty, "search.step")), (Some("Contradicted"), Some("⚠ no colour fits")));
    let several = values(run, &[0, 1, 2], Locale::En);
    assert_eq!([value(&several, "search.decided"), value(&several, "search.open"), value(&several, "search.contradicted")], [Some("1"), Some("1"), Some("1")]);
    let document = BitmapSnapshot::reference_scene();
    let rewound = BitmapFillPayload { width: document.output.width, height: document.output.height, revision: 2, base: 1, conflict: Some(2), ..Default::default() };
    BitmapFillFolds::take(run, &rewound);
    BitmapFillFolds::paint(run, [(2, [0b11, 0, 0, 0])].into_iter().collect());
    assert_eq!(value(&values(run, &[2], Locale::En), "search.state"), Some("Contradicted"), "a tick no reader holds yet changes nothing");
    BitmapFillFolds::view(run, 2);
    let restored = values(run, &[2], Locale::En);
    assert_eq!((value(&restored, "search.state"), value(&restored, "search.step")), (Some("Open"), Some("⚠ contradicted, taken back · 2 possible again")));
    assert_eq!(value(&values(run, &[2], Locale::De), "search.step"), Some("⚠ Widerspruch, zurückgenommen · 2 wieder möglich"));
}

#[test]
fn the_search_rows_are_there_only_while_a_run_is_live() {
    let run = running(9002);
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = BitmapSnapshot::reference_scene();
    let chosen = selection(interaction::GRANULARITY_PIXEL, &[interaction::pixel_id(0, 0)]);
    for (live, offered) in [(Some(run), true), (None, false)] {
        let tree = render(&document, &BitmapTransient::default(), None, None, live, Some(&chosen), &view(Locale::En)).expect("the inspector builds");
        let mut found = Vec::new();
        keys(&tree, &mut found);
        semio_plugin::retire_unplaced(tree);
        assert_eq!(has(&found, "search.state"), offered, "a finished or cancelled run leaves only the document's own rows: {found:?}");
        assert_eq!(has(&found, "entropy"), !offered, "the run's rows replace the document's: {found:?}");
    }
}

#[test]
fn a_solve_stopped_at_its_limit_stays_readable_until_it_is_kept_or_discarded() {
    let document = BitmapSnapshot::reference_scene();
    let cells = (document.output.width * document.output.height) as usize;
    let mut decided = vec![0u8; cells];
    decided[0] = 1;
    let revision = [7u8; 32];
    let stopped = BitmapTransient { output_pixels: Some(encode_base64(&vec![0; cells])), output_decided: Some(encode_base64(&decided)), output_width: document.output.width, output_height: document.output.height, source_revision: encode_base64(&revision), ..BitmapTransient::default() };
    let shown = propagation::shown_assignment(&document, &stopped, Some(revision));
    let facts = Facts { document: &document, shown, found: None, contradiction: false, search: None, locale: Locale::En };
    assert_eq!((facts.state(BitmapPixel { x: 0, y: 0 }), facts.state(BitmapPixel { x: 1, y: 0 })), ("Collapsed", "Open"));
}
