//! 🖱️ Every level of the context menu of both windows in both languages, and that its rows keep their targets.

use crate::unit_tests::context::{app_with_registry, dispatch};
use crate::*;
use semio_plugin::{ContextMenuHit, ContextMenuItemSpec, ContextMenuRequest, ContextMenuSurfaceTarget, PluginApp, ViewModel};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

/// 🗂️ Every level shows all its rows under their own words: nothing is folded into a generated group.
fn assert_readable(items: &[ContextMenuItemSpec], name: &str) {
    let rows = items.iter().filter(|item| item.separator != Some(true)).count();
    assert!(rows as u64 <= fixture()["menuRows"].as_u64().unwrap(), "{name}: {rows} rows on one level are folded");
    for item in items {
        assert!(!item.id.starts_with("menu.group."), "{name}: {} is a generated group", item.id);
        if item.separator != Some(true) {
            assert!(item.label.as_deref().is_some_and(|label| !label.is_empty()), "{name}: {} has no label", item.id);
        }
        assert_readable(item.children.as_deref().unwrap_or_default(), name);
    }
}

fn found<'a>(items: &'a [ContextMenuItemSpec], id: &str) -> Option<&'a ContextMenuItemSpec> {
    items.iter().find_map(|item| if item.id == id { Some(item) } else { found(item.children.as_deref().unwrap_or_default(), id) })
}

fn label(items: &[ContextMenuItemSpec], id: &str) -> Option<String> {
    found(items, id).and_then(|item| item.label.clone())
}

fn request(hit: Option<&str>, selection: &[String]) -> ContextMenuRequest {
    let hits = hit.map(|hit| ContextMenuHit { domain: BLOCK5D_INTERACTION_GRIP.into(), id: hit.into(), label: None }).into_iter().collect();
    let selection = if selection.is_empty() { Vec::new() } else { vec![semio_plugin::ContextMenuSelectionGroup { domain: BLOCK5D_INTERACTION_GRIP.into(), ids: selection.to_vec() }] };
    ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "world3d".into(), args: None }, surface: Some(ContextMenuSurfaceTarget { surface_id: "block5d-play-world".into(), kind: "world3d".into(), hits, selection, text: None }), window_instance_id: None, point: None }
}

#[semio_framework_async_macros::async_test]
async fn every_level_is_readable_in_both_languages_and_names_what_it_deletes() {
    let mut app = app_with_registry().await;
    for (language, locale) in [("en", semio_ui_locale::Locale::En), ("de", semio_ui_locale::Locale::De)] {
        let empty = app.context_menu(&request(None, &[]), &ViewModel::new(locale, semio_ui_locale::Terminology::Native)).await;
        assert_readable(&empty, "empty space");
        assert!(found(&empty, "deleteSelection").is_none());
        assert_eq!(label(&empty, "export-more").as_deref(), fixture()["languages"][language]["moreFormats"].as_str());
        let imports = found(&empty, "import").expect("the import group");
        assert_eq!(imports.label.as_deref(), fixture()["languages"][language]["importGroup"].as_str());
        let rows = imports.children.as_deref().expect("the import choices");
        assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["openImportMesh", "openImportSnapshot", "openImportBrep"]);
        let brep = found(rows, "openImportBrep").unwrap();
        assert_eq!(brep.label.as_deref(), fixture()["languages"][language]["importBrep"].as_str());
        assert_eq!(brep.action.as_deref(), Some("openImportBrep"));

    }
    for _ in 0..fixture()["kindCount"].as_u64().unwrap() {
        dispatch(&mut app, Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})).await;
    }
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    dispatch(&mut app, Block5dCommand::AddRepresentation(add_representation::AddRepresentation {})).await;
    let held = app.snapshot().expect("snapshot");
    let grips: Vec<String> = held.grips.iter().rev().take(2).map(|grip| format!("grip:{}", grip.id)).collect();
    let representation = format!("representation:{}", held.representations.last().unwrap().id);
    let kind = format!("gripKind:{}", held.grip_kinds.last().unwrap().id);
    for (language, locale) in [("en", semio_ui_locale::Locale::En), ("de", semio_ui_locale::Locale::De)] {
        let words = fixture()["languages"][language].clone();
        let word = |key: &str| words[key].as_str().map(str::to_string);
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);

        let body = app.context_menu(&request(Some("part"), &grips), &view).await;
        assert_readable(&body, "part body");
        assert!(found(&body, "deleteSelection").is_none(), "the part body offers nothing that removes entries");

        let two = app.context_menu(&request(Some(&grips[0]), &grips), &view).await;
        assert_readable(&two, "two grips");
        assert_eq!(label(&two, "deleteSelection"), word("deleteTwo"));
        assert_eq!(label(&two, "duplicateSelection"), word("duplicateTwo"));
        assert_eq!(label(&two, "kind"), word("kind"));
        assert_eq!(label(&two, "more-kinds"), word("moreKinds"));

        let one = app.context_menu(&request(Some(&grips[1]), &[]), &view).await;
        assert_eq!(label(&one, "deleteSelection"), word("deleteOne"));
        assert!(found(&one, "copy").is_none() && found(&one, "cut").is_none(), "the clipboard acts on the selection, which is another grip");
        let mesh = app.context_menu(&request(Some(&representation), &[]), &view).await;
        assert_readable(&mesh, "representation");
        assert_eq!(label(&mesh, "deleteSelection"), word("deleteRepresentation"));
        let catalogued = app.context_menu(&request(Some(&kind), &[]), &view).await;
        assert_readable(&catalogued, "grip kind");
        assert_eq!(label(&catalogued, "deleteSelection"), word("deleteKind"));
    }
}

#[semio_framework_async_macros::async_test]
async fn delete_removes_the_entries_the_menu_was_opened_for_after_the_selection_changed() {
    let mut app = app_with_registry().await;
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    let targets: Vec<String> = app.snapshot().expect("snapshot").grips.iter().rev().take(2).map(|grip| format!("grip:{}", grip.id)).collect();
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let menu = app.context_menu(&request(Some(&targets[0]), &targets), &view).await;
    let row = found(&menu, "deleteSelection").expect("a delete row");
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    let before = app.snapshot().expect("snapshot");
    let later = before.grips.last().unwrap().id.clone();
    let mut args = row.args.clone();
    let command = <Block5dPlayApp as semio_plugin::ArtifactEditor>::command_from_action("deleteSelection", &mut args, &mut None).expect("the row's command");
    dispatch(&mut app, command).await;
    let after = app.snapshot().expect("snapshot");
    assert_eq!(after.grips.len(), before.grips.len() - 2);
    assert!(after.grips.iter().any(|grip| grip.id == later), "the grip selected afterwards stays");
    assert!(after.grips.iter().all(|grip| !targets.contains(&format!("grip:{}", grip.id))));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_grip_offers_kind_duplicate_copy_cut_focus_delete_in_that_order() {
    let mut app = app_with_registry().await;
    dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    let added = format!("grip:{}", app.snapshot().expect("snapshot").grips.last().unwrap().id);
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let menu = app.context_menu(&request(Some(&added), &[]), &view).await;
    let rows: Vec<&str> = menu.iter().filter(|item| item.separator != Some(true)).map(|item| item.id.as_str()).collect();
    let expected: Vec<String> = fixture()["gripRows"].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_string()).collect();
    assert_eq!(rows, expected);
}

#[test]
fn brep_import_menu_command_requires_original_media() {
    let app = create_block5d_app();
    let picker = app.commands.iter().find(|command| command.id == "openImportBrep").expect("declared picker");
    assert!(matches!(picker.required_host_ingress.as_ref(), Some(semio_framework::manifest::HostIngress::OriginalMedia)));
}
