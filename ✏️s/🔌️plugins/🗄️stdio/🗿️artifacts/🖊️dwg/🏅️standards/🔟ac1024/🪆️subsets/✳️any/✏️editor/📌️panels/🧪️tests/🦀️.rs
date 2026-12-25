use super::*;
use semio_s_artifact_stdio_dwg_examples::examples::demo;

#[test]
fn every_panel_builds_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = demo::snapshot();
    let handles: Vec<u64> = snapshot.drawing.objects.iter().filter(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Circle(_))))).map(|object| object.handle).collect();
    for locale in [Locale::En, Locale::De] {
        assert!(layers("test", &snapshot, &DwgSession::default(), &handles, locale).is_ok());
        assert!(properties("test", &snapshot, &DwgSession::default(), &handles, locale).is_ok());
        assert!(drawing("test", &snapshot, &DwgSession::default(), locale).is_ok());
    }
}

#[test]
fn differing_values_read_as_mixed() {
    assert_eq!(mixed(["2".to_string(), "2".to_string()], Locale::En), "2");
    assert_eq!(mixed(["2".to_string(), "3".to_string()], Locale::En), "*varies*");
    assert_eq!(mixed(["2".to_string(), "3".to_string()], Locale::De), "*verschieden*");
}

#[test]
fn a_block_preview_is_an_svg_data_address() {
    let snapshot = semio_s_artifact_stdio_dwg_examples::examples::architectural::snapshot();
    for (handle, ..) in blocks(&snapshot).into_iter().take(1) {
        assert!(block_preview(&snapshot, handle).starts_with("data:image/svg+xml;base64,"));
    }
}

#[test]
fn the_sheet_tabs_build_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = demo::snapshot();
    for locale in [Locale::En, Locale::De] {
        assert!(sheet_tabs("test", &snapshot, 0, locale).is_ok());
    }
}

/// 🗂️ A window body holds 128 nodes: a drawing with many layers, layouts and blocks still builds every side window.
#[test]
fn many_layers_are_paged_and_filtered() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = demo::snapshot();
    for number in 0..100 {
        let edit = semio_s_artifact_stdio_dwg_edits::add_layer(&snapshot.drawing, &snapshot.header, &format!("Layer {number}"), semio_s_artifact_stdio_dwg_edits::DwgEditColor::Aci(1)).expect("layer");
        for mutation in &edit.mutations { semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, mutation); }
    }
    let mut session = DwgSession::default();
    for (filter, page, open) in [("", 0, 0), ("", 9, 0), ("layer 4", 0, 0), ("nothing", 0, 0)] {
        (session.options.layer_filter, session.options.layer_page, session.options.layer_open) = (filter.into(), page, open);
        assert!(layers("test", &snapshot, &session, &[], Locale::De).is_ok(), "{filter} {page}");
    }
    session.options.layer_open = layer_records(&snapshot).nth(1).expect("a second layer").0;
    assert!(layers("test", &snapshot, &session, &[1], Locale::En).is_ok());
}
