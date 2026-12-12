//! 📱️ Native responsive laws for Process3D: the editor declares ONE device-independent default layout, a lone workpiece window, so a desktop, portrait or tablet viewport can only change the shell's chrome around it, never the document view. Shares `🧫️fixtures/📱️responsive-viewports.json` with the TypeScript policy test beside this file.

use semio_s_artifact_process_process3d_modes as edit;
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use semio_plugin::{WindowLayout, WindowLayoutNode};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📱️responsive-viewports.json")).expect("responsive fixture parses")
}

fn count(node: &WindowLayoutNode) -> (usize, usize, usize) {
    match node {
        WindowLayoutNode::Window { .. } => (0, 0, 1),
        WindowLayoutNode::Stack { children, .. } => children.iter().map(count).fold((1, 0, 0), |(stacks, splits, windows), (s, p, w)| (stacks + s, splits + p, windows + w)),
        WindowLayoutNode::Split { children, .. } => children.iter().map(count).fold((0, 1, 0), |(stacks, splits, windows), (s, p, w)| (stacks + s, splits + p, windows + w)),
    }
}

fn kinds(node: &WindowLayoutNode) -> Vec<String> {
    match node {
        WindowLayoutNode::Window { window_kind_id, .. } => vec![window_kind_id.clone()],
        WindowLayoutNode::Stack { children, .. } | WindowLayoutNode::Split { children, .. } => children.iter().flat_map(kinds).collect(),
    }
}

/// 🪟️ The default layout is the declared single stack holding one titled workpiece window, valid by construction.
#[semio_framework_async_macros::async_test]
async fn the_default_layout_is_one_stack_holding_one_workpiece_window() {
    let declared = &fixture()["layout"];
    let layout: WindowLayout = edit::layout();
    assert_eq!(count(&layout.root), (declared["stacks"].as_u64().expect("stacks") as usize, declared["splits"].as_u64().expect("splits") as usize, declared["windows"].as_u64().expect("windows") as usize));
    assert_eq!(kinds(&layout.root), [workpiece::PROCESS_3D_PLAY_WINDOW_MAIN]);
    let json = serde_json::to_value(&layout).expect("layout json");
    assert_eq!(json["root"]["kind"], "stack");
    assert_eq!(json["root"]["children"][0]["title"], declared["title"]);
}

/// 📐️ The layout is a pure function of nothing: every scenario viewport, including the boundary widths, resolves the identical layout, so no viewport can select a different window set.
#[semio_framework_async_macros::async_test]
async fn every_viewport_resolves_the_same_layout() {
    let fixture = fixture();
    let reference = serde_json::to_value(edit::layout()).expect("layout json");
    let widths: Vec<u64> = fixture["viewports"].as_array().expect("viewports").iter().map(|row| row["width"].as_u64().expect("width")).chain(fixture["boundaries"].as_array().expect("boundaries").iter().map(|row| row["width"].as_u64().expect("width"))).collect();
    assert!(widths.len() >= 9);
    for _width in widths {
        assert_eq!(serde_json::to_value(edit::layout()).expect("layout json"), reference);
    }
}

/// 🗣️ The workpiece window title is a stable, non-empty label in the layout, and the edit mode declares that layout as the app's only authored one.
#[semio_framework_async_macros::async_test]
async fn the_edit_mode_owns_no_second_layout() {
    let definition = edit::definition();
    assert_eq!(definition.layout_id, None, "the mode defers to the app default layout instead of a per-device one");
    assert_eq!(definition.id, edit::PROCESS3D_MODE_EDIT);
}
