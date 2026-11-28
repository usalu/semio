use semio_plugin::BuiltNode;

use crate::editor::sourcing::config::SourcingCurationConfig;
use semio_plugin::SurfaceKind;
use crate::editor::sourcing::modes::edit::windows::grid::{SOURCING_CURATION_BODY_GRID, definition, render};
use crate::editor::sourcing::modes::edit::windows::grid::config::{GridWindowConfig, GRID_INSTANCE_DISPLAY_REPRESENTATIVE, GRID_INSTANCE_DISPLAY_REPRESENTATIVE_WITH_COUNT};
use crate::editor::sourcing::SourcingCurationCommand;
use crate::editor::sourcing::commands::curation_add;
use crate::editor_unit_tests::context::{dispatch, new_app};
use crate::schema::{box_parts, curation_set, filtered_stock};
use crate::Filters;

fn scene_instance_count(node: &semio_plugin::BuiltNode) -> usize {
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(node).expect("assemble world3d scene");
    serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap().as_array().unwrap().len()
}

/// 🎬️ Default `line-behind` stacks copies along −Z instead of filling the sqrt grid.
#[semio_framework_async_macros::async_test]
async fn grid_instance_count_matches_curated_counts_and_normalizes_scale() {
    let mut document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    curation_set(&mut document, "slab-clt-160", 2);
    let cfg = SourcingCurationConfig { filters: Filters { module_ids: vec!["slabs".into()], ..Default::default() }, ..Default::default() };
    let window = GridWindowConfig::default();
    let node = render(&document, &cfg, &window, &[], None, semio_plugin::Locale::En).expect("bounded grid");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
    assert!(filtered_stock(&document, &cfg.filters).len() > 1, "stock still has more slabs than the curated subset");
    let parts: usize = 2 * box_parts(&crate::stock_of(&document).iter().find(|kind| kind.id == "slab-clt-160").expect("stock kind").geometry).map_or(1, |parts| parts.len());
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap().as_array().unwrap().len(), parts);
    assert!(scene.meshes_json.contains(crate::schema::SOURCING_UNIT_BOX_MESH_ID), "box-built stock shares the unit box mesh");
    assert!(scene.instances_json.contains("slab-clt-160"), "curated kind must contribute instances");
}

#[semio_framework_async_macros::async_test]
async fn representative_mode_shows_one_mesh_per_curated_row() {
    let mut document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    curation_set(&mut document, "slab-clt-160", 2);
    let cfg = SourcingCurationConfig { filters: Filters { module_ids: vec!["slabs".into()], ..Default::default() }, ..Default::default() };
    let window = GridWindowConfig { instance_display: GRID_INSTANCE_DISPLAY_REPRESENTATIVE.into() };
    let node = render(&document, &cfg, &window, &[], None, semio_plugin::Locale::En).expect("bounded grid");
    let parts: usize = box_parts(&crate::stock_of(&document).iter().find(|kind| kind.id == "slab-clt-160").expect("stock kind").geometry).map_or(1, |parts| parts.len());
    assert_eq!(scene_instance_count(&node), parts);
}

#[semio_framework_async_macros::async_test]
async fn representative_with_count_adds_glyph_instances() {
    let mut document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    curation_set(&mut document, "slab-clt-160", 2);
    let cfg = SourcingCurationConfig { filters: Filters { module_ids: vec!["slabs".into()], ..Default::default() }, ..Default::default() };
    let window = GridWindowConfig { instance_display: GRID_INSTANCE_DISPLAY_REPRESENTATIVE_WITH_COUNT.into() };
    let node = render(&document, &cfg, &window, &[], None, semio_plugin::Locale::En).expect("bounded grid");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
    let parts: usize = box_parts(&crate::stock_of(&document).iter().find(|kind| kind.id == "slab-clt-160").expect("stock kind").geometry).map_or(1, |parts| parts.len());
    assert!(scene_instance_count(&node) > parts);
    assert!(scene.instances_json.contains("count-glyph"), "count digits are instanced geometry");
}

/// 🧺️ A fresh curation renders an empty grid — stock lives in the pool, not the grid.
#[semio_framework_async_macros::async_test]
async fn grid_renders_empty_when_nothing_is_curated() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    let cfg = SourcingCurationConfig::default();
    let node = render(&document, &cfg, &GridWindowConfig::default(), &[], None, semio_plugin::Locale::En).expect("bounded empty grid");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.meshes_json).unwrap().as_array().unwrap().len(), 0);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap().as_array().unwrap().len(), 0);
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world3d_surface_and_body_key() {
    let def = definition();
    assert_eq!(def.body_key, SOURCING_CURATION_BODY_GRID);
    assert!(matches!(def.surface_kind, SurfaceKind::World3d));
}

#[semio_framework_async_macros::async_test]
async fn renders_via_the_app() {
    let mut app = new_app().await;
    let object_id = "beam-glulam-gl24h";
    dispatch(&mut app, SourcingCurationCommand::CurationAdd(curation_add::CurationAdd { object_id: object_id.into() })).await;
    let mut scene = None;
    crate::editor_unit_tests::context::observe(&mut app, SOURCING_CURATION_BODY_GRID, &mut |root| scene = Some(semio_plugin::artifact_app_laws::built_surface_scene(root).expect("assemble world3d scene"))).await;
    let scene: semio_ui_scene::World3dScene = scene.expect("render");
    assert!(scene.meshes_json.contains(crate::schema::SOURCING_UNIT_BOX_MESH_ID));
    assert!(scene.instances_json.contains(object_id));
}

/// 🔑️ Every curated copy draws under its own instance id, so the React scene never sees two children with one key.
#[semio_framework_async_macros::async_test]
async fn grid_instance_ids_stay_unique_across_curated_copies() {
    let mut document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    curation_set(&mut document, "slab-clt-160", 3);
    let cfg = SourcingCurationConfig { filters: Filters { module_ids: vec!["slabs".into()], ..Default::default() }, ..Default::default() };
    let node = render(&document, &cfg, &GridWindowConfig::default(), &[], None, semio_plugin::Locale::En).expect("bounded grid");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
    let ids: Vec<String> = serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap().as_array().unwrap().iter().map(|instance| instance["id"].as_str().unwrap().to_string()).collect();
    let unique: std::collections::BTreeSet<&String> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate instance ids: {ids:?}");
}

/// 🖍️ A hover on a kind names every instance drawn for it (one per copy), and no other kind's, in the scene's selection lane.
#[semio_framework_async_macros::async_test]
async fn a_hovered_kind_highlights_every_instance_drawn_for_it() {
    let mut document = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
    curation_set(&mut document, "slab-clt-160", 3);
    curation_set(&mut document, "beam-kvh-c24", 2);
    let cfg = SourcingCurationConfig::default();
    let window = GridWindowConfig::default();
    let hovered = |id: Option<&str>| {
        let node = render(&document, &cfg, &window, &[], id, semio_plugin::Locale::En).expect("bounded grid");
        let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
        (serde_json::from_str::<serde_json::Value>(&scene.selection_json).unwrap(), serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap())
    };
    let (selection, instances) = hovered(Some("beam-kvh-c24"));
    let expected: Vec<String> = instances.as_array().unwrap().iter().filter(|instance| instance["interactionId"] == "beam-kvh-c24").map(|instance| instance["id"].as_str().unwrap().to_string()).collect();
    assert!(expected.len() >= 2, "two copies are drawn");
    assert_eq!(selection["hoveredId"], "beam-kvh-c24");
    assert_eq!(selection["hoveredIds"], serde_json::json!(expected));
    let (idle, _) = hovered(None);
    assert!(idle["hoveredId"].is_null() && idle.get("hoveredIds").is_none(), "no hover names no instance");
}
