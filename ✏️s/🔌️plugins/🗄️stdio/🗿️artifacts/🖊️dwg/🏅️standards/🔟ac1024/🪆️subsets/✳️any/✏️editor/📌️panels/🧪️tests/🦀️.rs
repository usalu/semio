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

#[test]
fn sheet_tabs_wrap_and_keep_the_active_layout_first() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("🧫️sheet-strip.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut snapshot = demo::snapshot();
    let template = snapshot.drawing.objects.iter().find(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::Layout(_)))).expect("layout template").clone();
    snapshot.drawing.objects.retain(|object| !matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::Layout(_))));
    for number in 0..15_u16 {
        let mut object = template.clone();
        object.handle = 10_000 + u64::from(number);
        let Some(DwgLogicalObjectBody::Layout(layout)) = object.body.as_mut() else { unreachable!() };
        layout.name = format!("Sheet {number}");
        layout.tab_order = number;
        snapshot.drawing.objects.push(object);
    }
    for locale in [Locale::En, Locale::De] {
        let root = sheet_tabs("test", &snapshot, 10_014, locale).expect("sheet strip");
        let tabs = if root.key.as_str() == "dwg-sheets" { &root } else { root.children.iter().find(|child| child.key.as_str() == "dwg-sheets").expect("tab row") };
        let ui::LayoutSpec::Stack(layout) = &tabs.layout else { panic!("tab row must be a stack"); };
        assert_eq!(layout.wrap, fixture.get("wrap").and_then(semio_framework_value::DslValue::as_bool).unwrap());
        assert_eq!(layout.gap, ui::SpaceToken::None);
        assert_eq!(tabs.children.len(), TAB_LIMIT + 2);
        let ui::Component::Button(active) = &tabs.children[1].component else { panic!("active tab must be a button"); };
        assert_eq!(active.label.0.as_str(), fixture.get("active").and_then(semio_framework_value::DslValue::as_str).unwrap());
        let binding = format!("{:?}", tabs.children[1].bindings);
        assert!(binding.contains("switch-space") && binding.contains("10014"), "{binding}");
        if root.key.as_str() != "dwg-sheets" { assert!(root.children.iter().any(|child| child.key.as_str() == "dwg-sheets-warnings")); }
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
