//! 🖱️ The context menu, the palette, the inspector's selection rows and the camera fallback against the editor surface fixture.

use crate::panels::inspection::{self, BLOCK3D_INSPECTOR_METADATA, BLOCK3D_INSPECTOR_SELECTION};
use crate::unit_tests::context::{app_with_registry, load_example, world_view_state};
use crate::*;
use semio_plugin::PluginApp;
use semio_s_artifact_block_3d_editor_modes::BLOCK3D_PLAY_SURFACE_ID;
use semio_plugin::{ContextMenuHit, ContextMenuRequest, ContextMenuSurfaceTarget, TreeWindowRequest, TreeWindows, ViewModel};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🖱️editor-surface.json")).unwrap()
}

fn strings(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_string()).collect()
}

fn block(app: &mut crate::unit_tests::context::Block3dAppFixture) -> Block3dSnapshot {
    let mut snapshot = app.snapshot().expect("snapshot");
    let ids = strings(&fixture()["vortices"]);
    snapshot.vortices.truncate(ids.len());
    for (vortex, id) in snapshot.vortices.iter_mut().zip(ids) {
        vortex.id = id;
    }
    snapshot.representations[0].id = "r0".into();
    snapshot
}

/// 📤️ The format of every export entry of a menu and its submenus, `None` for an entry that would choose one itself.
fn exported_formats(items: &[semio_plugin::ContextMenuItemSpec], formats: &mut Vec<Option<String>>) {
    for item in items {
        if item.action.as_deref() == Some("exportSnapshot") {
            formats.push(item.args.as_ref().and_then(|args| semio_framework_pack_json::from_dsl_value(args).get("format").and_then(|format| format.as_str()).map(str::to_string)));
        }
        exported_formats(item.children.as_deref().unwrap_or_default(), formats);
    }
}

/// 🗂️ Every level of a menu shows all its rows under their own words: nothing is folded into a generated group.
fn assert_readable(items: &[semio_plugin::ContextMenuItemSpec], name: &str) {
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

fn labelled(items: &[semio_plugin::ContextMenuItemSpec], id: &str) -> Option<String> {
    items.iter().find_map(|item| if item.id == id { item.label.clone() } else { labelled(item.children.as_deref().unwrap_or_default(), id) })
}

#[semio_framework_async_macros::async_test]
async fn the_context_menu_offers_what_fits_the_pointed_row() {
    let mut app = app_with_registry().await;
    load_example(&mut app, "hexagonal-cut-concrete-forest-left").await;
    let held = app.snapshot().expect("snapshot");
    for case in fixture()["menus"].as_array().unwrap() {
        let hit = case["hit"].as_str().map(|hit| match hit.split_once(':').unwrap() {
            ("vortex", _) => ContextMenuHit { domain: "vortex".into(), id: format!("vortex:{}", held.vortices[0].id), label: None },
            _ => ContextMenuHit { domain: "vortex".into(), id: format!("surface:{}", held.representations[0].id), label: None },
        });
        let surface = hit.map(|hit| ContextMenuSurfaceTarget { surface_id: BLOCK3D_PLAY_SURFACE_ID.into(), kind: "world3d".into(), hits: vec![hit], selection: Vec::new(), text: None });
        let request = ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "world3d".into(), args: None }, surface, window_instance_id: None, point: None };
        let items = app.context_menu(&request, &world_view_state(BLOCK3D_DEFAULT_WINDOW_ID)).await;
        let menu = serde_json::to_string(&items).unwrap();
        let name = case["name"].as_str().unwrap();
        let mut formats = Vec::new();
        exported_formats(&items, &mut formats);
        let offered = if strings(&case["present"]).iter().any(|action| action == "exportSnapshot") { strings(&fixture()["exportFormats"]) } else { Vec::new() };
        assert_eq!(formats, offered.into_iter().map(Some).collect::<Vec<_>>(), "{name}: every export entry states the format it writes");
        for (language, locale) in [("en", semio_ui_locale::Locale::En), ("de", semio_ui_locale::Locale::De)] {
            let view = ViewModel { locale, ..world_view_state(BLOCK3D_DEFAULT_WINDOW_ID) };
            let items = app.context_menu(&request, &view).await;
            assert_readable(&items, name);
            if let Some((entity, _)) = case["hit"].as_str().and_then(|hit| hit.split_once(':')) {
                assert_eq!(labelled(&items, "delete").as_deref(), fixture()["deleteOne"][entity][language].as_str(), "{name}");
            }
            if !formats.is_empty() {
                assert_eq!(labelled(&items, "export-more").as_deref(), fixture()["moreFormats"][language].as_str(), "{name}");
            }
        }
        for action in strings(&case["present"]) {
            assert!(menu.contains(&format!("\"{action}\"")), "{name}: {action} is missing from {menu}");
        }
        for action in strings(&case["absent"]) {
            assert!(!menu.contains(&format!("\"{action}\"")), "{name}: {action} is in {menu}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn verbs_that_need_arguments_are_not_listed_in_the_actions_menu() {
    let definition = create_block3d_app();
    let listed: Vec<(String, bool)> = definition
        .window_kinds
        .iter()
        .flat_map(|window| window.actions.iter().map(|action| (action.id.clone(), action.in_palette)))
        .chain(definition.modes.iter().flat_map(|mode| mode.commands.iter().map(|command| (command.id.clone(), command.in_palette))))
        .chain(definition.commands.iter().map(|command| (command.id.clone(), command.in_palette)))
        .collect();
    for (id, in_palette) in &listed {
        if BLOCK3D_UNLISTED_ACTIONS.contains(&id.as_str()) {
            assert!(!in_palette, "{id} must not be listed");
        }
    }
    for id in strings(&fixture()["listed"]) {
        assert!(listed.iter().any(|(action, in_palette)| *action == id && *in_palette), "{id} must be listed");
    }
}

/// 🚫️ The Semio BRep import accepts sources of at most 4 KiB, so no menu, palette or drop offers it; the exact-source export stays.
#[semio_framework_async_macros::async_test]
async fn semio_brep_import_is_withheld_and_its_export_stays_offered() {
    let definition = create_block3d_app();
    let withheld = &fixture()["withheld"];
    for id in strings(&withheld["actions"]) {
        let command = definition.commands.iter().find(|command| command.id == id).unwrap_or_else(|| panic!("{id} is declared"));
        assert!(!command.in_palette, "{id} must not be listed");
    }
    for command in &definition.commands {
        for extension in strings(&withheld["dropTypes"]) {
            assert!(!format!("{:?}", command.args).contains(&format!("\"{extension}\"")), "{} must not take {extension}", command.id);
        }
    }
    assert!(definition.commands.iter().any(|command| command.id == "exportBrepSource" && command.in_palette));
}

#[semio_framework_async_macros::async_test]
async fn the_inspector_shows_the_fields_of_what_is_selected() {
    let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
    let mut app = app_with_registry().await;
    load_example(&mut app, "hexagonal-cut-concrete-forest-left").await;
    let document = block(&mut app);
    let labels = semio_s_artifact_block_3d_editor_terminology::block3d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    for case in fixture()["inspector"].as_array().unwrap() {
        let view = ViewModel {
            tree_windows: [BLOCK3D_INSPECTOR_SELECTION, BLOCK3D_INSPECTOR_METADATA].map(|node_key| TreeWindowRequest { body_key: inspection::BLOCK3D_BODY_INSPECTOR.into(), node_key: node_key.into(), open: Some(true), offset: 0, rows: 64 }).to_vec(),
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let node = inspection::render(&document, None, &strings(&case["selected"]), labels, &TreeWindows::for_body(&view, inspection::BLOCK3D_BODY_INSPECTOR)).expect("inspector renders");
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projection");
        let name = case["name"].as_str().unwrap();
        for key in strings(&case["present"]) {
            assert!(json.contains(&format!("\"{key}\"")), "{name}: {key} is missing");
        }
        for key in strings(&case["absent"]) {
            assert!(!json.contains(&format!("\"{key}\"")), "{name}: {key} is shown");
        }
        assert!(json.contains("block3d-play-inspector.author-new"), "{name}: the metadata section adds authors");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_pose_that_looks_from_its_own_target_opens_on_an_isometric_one() {
    let expected = &fixture()["cameraFallback"];
    let mut document = Block3dSnapshot::default();
    let target = [0, 1, 2].map(|axis| expected["target"][axis].as_f64().unwrap());
    document.camera3d.position = target;
    document.camera3d.target = target;
    let camera: serde_json::Value = serde_json::from_str(&semio_s_artifact_block_3d_editor_modes::world::world_camera_json(&document, &Default::default())).unwrap();
    for axis in 0..3 {
        assert_eq!(camera["position"][axis].as_f64(), expected["position"][axis].as_f64());
    }
}
