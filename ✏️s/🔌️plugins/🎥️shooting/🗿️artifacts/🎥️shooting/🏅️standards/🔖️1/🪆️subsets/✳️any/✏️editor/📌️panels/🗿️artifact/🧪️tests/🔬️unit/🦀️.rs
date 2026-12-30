use crate::editor::shooting::terminology::ShootingLabels;
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::SHOOTING_INTERACTION_DOMAIN;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use crate::editor::shooting::panels::document::*;
use crate::editor::shooting::unit_tests::context::{render as render_body, shooting_app};

#[semio_framework_async_macros::async_test]
async fn document_lists_shots_and_assets() {
    let mut app = shooting_app().await;
    let json = render_body(&mut app, SHOOTING_PLAY_BODY_ARTIFACT).await;
    assert!(json.contains("Overview SVG"));
    assert!(json.contains("Base"));
}

//#region 🪟️WindowLaws
use crate::{ShootingAsset, ShootingShot, ShootingSnapshot};
use semio_plugin::{TreeWindowRequest, TreeWindows, ViewModel};

/// 🪟 The viewport the host reports for these laws. Deliberately small: a first paint is priced in
/// real `UiValue` argument-arena credit, shared process-wide, and a law that materialised a full
/// 48-row viewport starved the sibling panel tests running beside it.
const MEASURED_VIEWPORT_ROWS: u32 = 4;

/// 🪟️ A document an order of magnitude past one viewport — the subject of every window law below.
fn oversized_snapshot(shots: usize, assets: usize) -> ShootingSnapshot {
    ShootingSnapshot {
        shots: (0..shots).map(|index| ShootingShot { id: format!("shot-{index}"), label: format!("Shot {index}"), width: 256, height: 256, format: "png".into(), shape: "rectangle".into(), background: None, camera_id: None, drawing: None, auto_fit: None, resolution: None, scale: None, section: None }).collect(),
        assets: (0..assets).map(|index| ShootingAsset { id: format!("asset-{index}"), name: format!("Asset {index}"), url: String::new(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None }).collect(),
        ..Default::default()
    }
}

/// 🪟️ The panel body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(snapshot: &ShootingSnapshot, requests: Vec<TreeWindowRequest>) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(MEASURED_VIEWPORT_ROWS), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render(snapshot, &[], &ShootingLabels::NATIVE_EN, &TreeWindows::for_body(&view, SHOOTING_PLAY_BODY_ARTIFACT)).expect("render the shooting document tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the shooting document tree")
}

/// 🪟️ Law (a): every container stamps its FULL extent and materialises at most its slice — no `+N`.
#[test]
fn oversized_document_stamps_totals_and_never_a_continuation_row() {
    let snapshot = oversized_snapshot(200, 120);
    let json = window_body(&snapshot, Vec::new());
    assert!(json.contains("\"total\":200"), "shots section stamps its full extent: {json}");
    assert!(json.contains("\"total\":120"), "assets section stamps its full extent: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("shooting-shot:").count() <= MEASURED_VIEWPORT_ROWS as usize, "first paint materialises the measured viewport and stops: {json}");
}

/// 🪟️ Law (b): a container the host closed stamps its total and materialises nothing.
#[test]
fn closed_section_stamps_total_and_materialises_no_children() {
    let snapshot = oversized_snapshot(200, 120);
    let json = window_body(&snapshot, vec![TreeWindowRequest { body_key: SHOOTING_PLAY_BODY_ARTIFACT.into(), node_key: "shooting-play-document.shots".into(), open: Some(false), offset: 0, rows: 0 }]);
    assert!(json.contains("\"total\":200"), "a closed section still stamps its extent: {json}");
    assert!(!json.contains("shooting-shot:"), "a closed section materialises no rows: {json}");
}

/// 🪟️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by raw entry id.
#[test]
fn host_window_materialises_exactly_its_slice() {
    let snapshot = oversized_snapshot(200, 120);
    let json = window_body(&snapshot, vec![TreeWindowRequest { body_key: SHOOTING_PLAY_BODY_ARTIFACT.into(), node_key: "shooting-play-document.shots".into(), open: Some(true), offset: 50, rows: 10 }]);
    assert!(json.contains("\"offset\":50"), "the section reports its offset: {json}");
    for index in 50..60 {
        assert!(json.contains(&format!("shooting-shot:shot-{index}\"")), "row {index} is inside the window: {json}");
    }
    assert!(!json.contains("shooting-shot:shot-49\""), "the row before the window stays out: {json}");
    assert!(!json.contains("shooting-shot:shot-60\""), "the row after the window stays out: {json}");
}

/// 🪟️ Law (d): the tree binds the `assets` domain ONCE; asset rows are raw-id pick targets of it and shot rows,
/// which the domain does not cover, only name their entity and activate their shot through `setActiveShot`.
#[test]
fn asset_rows_are_domain_picks_and_shot_rows_only_name_their_selection_verb() {
    let snapshot = oversized_snapshot(2, 2);
    let json = window_body(&snapshot, Vec::new());
    assert!(json.contains("\"interactionDomain\":\"assets\""), "the tree binds the assets domain: {json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "exactly one tree-level interactionSelect binding: {json}");
    assert!(json.contains("\"granularity\":\"asset\""), "asset rows are pick targets: {json}");
    assert!(json.contains("\"asset-0\""), "asset rows are keyed by their raw id: {json}");
    assert!(!json.contains("shooting-asset:"), "no namespaced asset id survives: {json}");
    assert!(!json.contains("\"targets\""), "no per-row target argument map survives: {json}");
    assert!(json.contains("\"setActiveShot\""), "shot rows activate their shot: {json}");
}

/// 🏷️ Law (f): a row's verbs stay in its context menu, so its name is never squeezed out, and the active rows say so.
#[test]
fn rows_keep_their_verbs_in_the_menu_and_mark_the_active_entry() {
    let snapshot = oversized_snapshot(2, 2);
    let json = window_body(&snapshot, Vec::new());
    assert!(json.contains("\"placement\":\"menu\""), "row verbs live in the context menu: {json}");
    assert!(!json.contains("\"placement\":\"row\""), "no verb takes the width of the name: {json}");
    assert_eq!(json.matches("\"Active\"").count(), 2, "one active shot and one active asset: {json}");
}

/// 🌳️ Law (e): the artifact panel is the entity tree only — no action-bound row constructors, buttons or controls.
#[test]
fn the_artifact_panel_source_holds_no_command_or_control_constructors() {
    let source = include_str!("../../🦀️.rs");
    for forbidden in ["tree_item_with_action", "tree_item_with_icon", "activation_target(", "button(", "toggle(", "checkbox("] {
        assert!(!source.contains(forbidden), "the artifact panel must not use {forbidden}");
    }
    assert_eq!((source.matches("shooting_action(").count(), source.matches(".drop_action(shooting_action(\"dropShots\"").count()), (1, 1), "the one action the panel builds is the tree's drop of dragged shot rows");
}
//#endregion 🪟️WindowLaws
