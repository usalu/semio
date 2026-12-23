use super::*;
use crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;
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
    let tree = render(&document, &BitmapTransient::default(), None, selection, &view(locale)).expect("the inspector builds");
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
        assert!(has(&found, "status") && has(&found, "model") && has(&found, "pattern.0"), "{found:?}");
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
        let tree = render(&document, &transient, Some(revision), None, &view(Locale::En)).expect("the inspector builds");
        let mut found = Vec::new();
        keys(&tree, &mut found);
        semio_plugin::retire_unplaced(tree);
        assert_eq!(has(&found, "keep.run"), offered, "{found:?}");
    }
}
