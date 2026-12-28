//! 📊️ LAW: a table is ONE column grid on the wgpu target — its header, its painted cells and an editable row's cell children
//! share `layout::table_column_rect`, and a row's actions are its `RowAction` props only: painted, hit and announced at
//! `layout::tree_row_action_rect`, each firing its own versioned binding.
//!
//! The defect: the reconcile painted a childless `TableRow` as ONE button labelled `cells.join(" · ")` and a row with children as a
//! bare horizontal stack (cells dropped, no header), and never painted `TableRowProps::row_actions` — so the SDK duplicated every
//! row action as a `row-action-<i>` child button and Home's 32-row window ran out of its item budget after 27 rows (ticket
//! 26/09/23/END-TO-END-OS-HUB-COLLABORATION-MCP session 14, the WG11 × LB2 TableRow agreement).
//!
//! Oracle: `🖱️ui/🧪️tests/🧫️fixtures/📊️table-row-grid/🔣️.json`; the editable row's cell rects are also solved by taffy.

use semio_ui_wgpu_hosting::accessibility::{accessibility_projection, row_accessibility_action};
use semio_ui_arena::NodeId;
use semio_ui_draw_contract::{DrawList, KIND_GLYPH};
use semio_ui_wgpu_events::{AccessibilityUiEvent, EventRouter, PointerButton, UiCommand, UiEvent};
use semio_ui_wgpu_layout::layout::{table_actions_width, table_column_rect, tree_row_action_rect, TreeRowMetrics};
use semio_ui_wgpu_mounted_layout::layout_tree_now;
use semio_ui_wgpu_paint::{paint_node_step_with_driver, RetainedNodePaintCursor, RetainedNodePaintStep};
use semio_ui_retained_tree::reconcile::{UiDocumentReconcileCursor, UiDocumentReconcileStep};
use semio_ui_text::FontAtlas;
use semio_ui_theme::Theme;
use semio_ui_retained_tree::tree::{UiDocumentTree, UiTree};
use serde_json::Value;
use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};

const GENERATION: u64 = 1;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📊️table-row-grid/🔣️.json")).expect("📊️ the table-row-grid fixture parses")
}

fn number(value: &Value, key: &str) -> f32 {
    value[key].as_f64().unwrap_or_else(|| panic!("fixture number {key}")) as f32
}

fn close(left: f32, right: f32) -> bool {
    (left - right).abs() <= 1e-3
}

/// 📃️ Publishes the fixture document, reconciles it to completion and lays it out in the fixture viewport — the path a live
/// window takes (document → arena → mounted layout).
fn mounted(law: &Value) -> (UiTree, NodeId) {
    let source = &law["document"];
    let nodes = source["nodes"].as_array().expect("fixture nodes");
    let header = UiDocumentLeaseHeader {
        generation: GENERATION,
        surface: SurfaceId::try_from(source["surface"].as_str().expect("fixture surface")).expect("fixture surface id"),
        revision: UiRevision(source["revision"].as_u64().expect("fixture revision")),
        root: UiNodeId(source["root"].as_u64().expect("fixture root")),
        layout_epoch: source["layoutEpoch"].as_u64().expect("fixture layout epoch"),
        node_count: nodes.len(),
    };
    let mut document = UiDocumentTree::new(header).expect("fixture header admits");
    for node in nodes {
        let record: UiNodeRecord = serde_json::from_value(node.clone()).expect("fixture record deserializes against the contract");
        document.try_upsert_record(record).expect("fixture record admits");
    }
    let surface = source["surface"].as_str().expect("fixture surface");
    let controller = source["controller"].as_str().expect("fixture controller");
    let mut tree = UiTree::new();
    tree.publish_document(document);
    let mut cursor = UiDocumentReconcileCursor::default();
    cursor.rearm(GENERATION);
    let mut complete = false;
    for _ in 0..4096 {
        match tree.step_document_reconcile(&mut cursor, surface, controller) {
            UiDocumentReconcileStep::Pending => {}
            UiDocumentReconcileStep::Complete => {
                complete = true;
                break;
            }
            UiDocumentReconcileStep::Fault(fault) => panic!("the table document must mount cleanly, got {fault:?}"),
        }
    }
    assert!(complete, "document reconcile terminates inside its node budget");
    let root = tree.root.expect("mounted table root");
    let viewport = &law["viewport"];
    assert!(layout_tree_now(&mut tree, root, Theme::default(), number(viewport, "width"), number(viewport, "height")), "layout pass");
    (tree, root)
}

fn mounted_node(tree: &UiTree, record: &Value) -> NodeId {
    let id = record["record"].as_u64().expect("fixture record id");
    tree.document_node(UiNodeId(id)).unwrap_or_else(|| panic!("record {id} mounted"))
}

fn fired(commands: &[UiCommand]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|command| match command {
            UiCommand::App { intent, .. } => Some(intent.action.name.as_str().to_string()),
            _ => None,
        })
        .collect()
}

fn glyphs_in(draw: &DrawList, x: f32, y: f32, width: f32, height: f32) -> usize {
    draw.layers
        .iter()
        .flat_map(|layer| layer.ui_instances.iter())
        .filter(|instance| (instance.params[2] - KIND_GLYPH).abs() < 0.01)
        .filter(|instance| {
            let (center_x, center_y) = (instance.rect[0] + instance.rect[2] * 0.5, instance.rect[1] + instance.rect[3] * 0.5);
            center_x >= x && center_x <= x + width && center_y >= y && center_y <= y + height
        })
        .count()
}

#[test]
fn the_grid_metrics_are_the_ones_the_fixture_was_pinned_against() {
    let law = law();
    let pinned = &law["metrics"];
    let theme = Theme::default();
    let metrics = TreeRowMetrics::from_theme(&theme);
    assert!(close(metrics.row_height, number(pinned, "rowHeightPx")));
    assert!(close(metrics.gap, number(pinned, "gapPx")));
    assert!(close(table_actions_width(1, &metrics), number(pinned, "actionPitchPx")));
    assert!(close(metrics.drag_handle_extent, number(pinned, "actionIconPx")));
    assert!(close(metrics.action_gap, number(pinned, "actionGapPx")));
    assert!(close(theme.control_height_small, number(pinned, "controlHeightSmallPx")));
    assert!(close(metrics.control_height, number(pinned, "sizeMediumPx")), "size-medium is the control height");
}

#[test]
fn rows_columns_and_editable_cells_are_laid_out_on_one_grid() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let expected = &law["expected"];
    let (tree, _) = mounted(&law);
    let metrics = TreeRowMetrics::from_theme(&Theme::default());
    let width = number(&law["viewport"], "width");
    let actions = table_actions_width(expected["actionSlots"].as_array().expect("action slots").len(), &metrics);
    assert!(close(actions, number(expected, "actionsWidth")), "actions column {actions}");
    assert!(close(semio_ui_wgpu_layout::table::table_content_width(2, actions), number(expected, "contentWidth")), "content width");
    let columns = expected["columns"].as_array().expect("columns");
    for (index, column) in columns.iter().enumerate() {
        let rect = table_column_rect(width, metrics.row_height, index, &metrics);
        assert!(close(rect.x, number(column, "x")) && close(rect.w, number(column, "width")), "column {index}: ({}, {})", rect.x, rect.w);
    }
    for row in expected["rows"].as_array().expect("rows") {
        let (x, y, w, h) = tree.mounted_layout(mounted_node(&tree, row)).expect("row layout");
        assert!(close(x, 0.0) && close(y, number(row, "y")) && close(w, width) && close(h, number(row, "height")), "{}: ({x}, {y}, {w}, {h})", row["key"]);
    }
    for cell in expected["editableCells"].as_array().expect("editable cells") {
        let (x, y, w, h) = tree.mounted_layout(mounted_node(&tree, cell)).expect("cell layout");
        assert!(close(x, number(cell, "x")) && close(y, number(cell, "y")) && close(w, number(cell, "width")) && close(h, number(cell, "height")), "{}: ({x}, {y}, {w}, {h})", cell["key"]);
    }
}

#[test]
fn taffy_lays_the_editable_rows_cells_where_the_grid_does() {
    use taffy::style_helpers::length;
    let law = law();
    let metrics = TreeRowMetrics::from_theme(&Theme::default());
    let width = number(&law["viewport"], "width");
    let actions = number(&law["expected"], "actionsWidth");
    let cells = law["expected"]["editableCells"].as_array().expect("editable cells");
    let mut solver: taffy::TaffyTree<()> = taffy::TaffyTree::new();
    solver.disable_rounding();
    let leaves = cells
        .iter()
        .map(|cell| solver.new_leaf(taffy::Style { flex_grow: 0.0, flex_shrink: 0.0, size: taffy::geometry::Size { width: length(number(&law["metrics"], "columnWidthPx") - 2.0 * metrics.gap), height: length(number(cell, "height")) }, ..taffy::Style::default() }).expect("taffy leaf"))
        .collect::<Vec<_>>();
    let row = solver
        .new_with_children(
            taffy::Style {
                display: taffy::style::Display::Flex,
                flex_direction: taffy::style::FlexDirection::Row,
                align_items: Some(taffy::style::AlignItems::Center),
                gap: taffy::geometry::Size { width: length(2.0 * metrics.gap), height: length(0.0) },
                padding: taffy::geometry::Rect { left: length(metrics.gap), right: length(actions), top: length(0.0), bottom: length(0.0) },
                size: taffy::geometry::Size { width: length(width), height: length(metrics.row_height) },
                ..taffy::Style::default()
            },
            &leaves,
        )
        .expect("taffy row");
    solver.compute_layout(row, taffy::geometry::Size { width: taffy::style::AvailableSpace::MaxContent, height: taffy::style::AvailableSpace::MaxContent }).expect("taffy solves the row");
    for (cell, leaf) in cells.iter().zip(leaves) {
        let solved = solver.layout(leaf).expect("taffy layout");
        assert!(
            close(solved.location.x, number(cell, "x")) && close(solved.location.y, number(cell, "y")) && close(solved.size.width, number(cell, "width")) && close(solved.size.height, number(cell, "height")),
            "taffy {}: ({}, {}, {}, {})",
            cell["key"],
            solved.location.x,
            solved.location.y,
            solved.size.width,
            solved.size.height
        );
    }
}

#[test]
fn every_action_slot_sits_at_the_inline_end_of_its_row() {
    let law = law();
    let metrics = TreeRowMetrics::from_theme(&Theme::default()).with_table(true);
    let width = number(&law["viewport"], "width");
    for slot in law["expected"]["actionSlots"].as_array().expect("action slots") {
        let rect = tree_row_action_rect(width, metrics.row_height, slot["slot"].as_u64().expect("slot") as usize, 0.0, &metrics);
        assert!(close(rect.x, number(slot, "x")) && close(rect.y, number(slot, "y")) && close(rect.w, number(slot, "size")) && close(rect.h, number(slot, "size")), "slot {}: ({}, {}, {}, {})", slot["slot"], rect.x, rect.y, rect.w, rect.h);
    }
}

#[test]
fn a_click_on_an_action_icon_fires_that_action_and_a_double_click_anywhere_else_on_the_row_its_activation() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let (mut tree, root) = mounted(&law);
    for click in law["expected"]["clicks"].as_array().expect("clicks") {
        let (x, y) = (number(click, "x"), number(click, "y"));
        let mut router = EventRouter::new("main");
        let mut commands = Vec::new();
        for press in 0..click["count"].as_u64().expect("count") {
            router.advance_clock(&mut tree, 0.1 * press as f64);
            router.dispatch(&mut tree, root, &UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() });
            commands.extend(router.dispatch(&mut tree, root, &UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers: Default::default() }));
        }
        let expected: Vec<String> = click["fires"].as_array().expect("fires").iter().map(|verb| verb.as_str().expect("verb").to_string()).collect();
        assert_eq!(fired(&commands), expected, "click x{} ({x}, {y}): {}", click["count"], click["why"]);
    }
}

#[test]
fn two_clicks_further_apart_than_the_os_interval_or_slop_are_two_single_clicks_and_never_activate() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let (mut tree, root) = mounted(&law);
    let (x, y) = (100.0, 36.0);
    let click = |router: &mut EventRouter, tree: &mut UiTree, x: f32| {
        router.dispatch(tree, root, &UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() });
        fired(&router.dispatch(tree, root, &UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers: Default::default() }))
    };
    let mut router = EventRouter::new("main");
    assert!(click(&mut router, &mut tree, x).is_empty());
    router.advance_clock(&mut tree, 0.6);
    assert!(click(&mut router, &mut tree, x).is_empty(), "past the double-click interval");
    router.advance_clock(&mut tree, 0.7);
    assert!(click(&mut router, &mut tree, x + 10.0).is_empty(), "past the double-click slop");
    router.advance_clock(&mut tree, 0.8);
    assert_eq!(click(&mut router, &mut tree, x + 12.0), vec!["open-space".to_string()], "within both: the second click activates");
}

#[test]
fn the_table_paints_its_header_and_plain_cells_once_in_their_columns_and_leaves_editable_cells_to_their_children() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let (tree, root) = mounted(&law);
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let layout = tree.accepted_layout(root).expect("table layout");
    let absolute = tree.absolute_rect(root).expect("table bounds");
    let mut draw = DrawList::default();
    let mut cursor = RetainedNodePaintCursor::default();
    let mut complete = false;
    for _ in 0..16_384 {
        match paint_node_step_with_driver(&tree, root, absolute.x - layout.x, absolute.y - layout.y, &theme, &mut atlas, None, false, semio_ui_wgpu_paint::RetainedPaintPresentation::default(), false, ui_contract::FlowInline::Ltr, None, &mut draw, &mut cursor) {
            RetainedNodePaintStep::Pending => {}
            RetainedNodePaintStep::Complete => {
                complete = true;
                break;
            }
            RetainedNodePaintStep::Fault => panic!("table paint fault"),
        }
    }
    assert!(complete, "the table paints inside its fixed budget");
    for text in law["expected"]["paintedText"].as_array().expect("painted text") {
        let value = text["text"].as_str().expect("text");
        let glyphs = glyphs_in(&draw, number(text, "x"), number(text, "y"), number(text, "width"), number(text, "height"));
        assert_eq!(glyphs, value.chars().filter(|scalar| !scalar.is_whitespace()).count(), "{value} paints once, in its column");
    }
    let band = &law["expected"]["unpaintedBand"];
    assert_eq!(glyphs_in(&draw, 0.0, number(band, "y"), number(&law["viewport"], "width"), number(band, "height")), 0, "{}", band["why"]);
}

#[test]
fn every_row_action_is_an_announced_button_that_fires_its_own_binding() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let (mut tree, _) = mounted(&law);
    let projection = accessibility_projection(&tree, None);
    for expected in law["expected"]["accessibility"].as_array().expect("accessibility") {
        let key = expected["key"].as_str().expect("key");
        let node = projection.iter().find(|node| node.key == key).unwrap_or_else(|| panic!("{key} is projected"));
        assert_eq!((node.role.as_str(), node.label.as_deref(), node.actionable), (expected["role"].as_str().expect("role"), expected["label"].as_str(), true), "{key}");
    }
    let activation = &law["expected"]["accessibilityActivation"];
    let key = activation["key"].as_str().expect("activation key");
    let record_id = UiNodeId(activation["record"].as_u64().expect("activation record"));
    let index = {
        let record = tree.document().and_then(|document| document.record(record_id)).expect("row record");
        assert_eq!(row_accessibility_action(record, &format!("{}::row-action::9", record.key.as_str())), None, "a key naming no action activates nothing");
        row_accessibility_action(record, key).expect("the virtual key names one of the row's actions")
    };
    let row = mounted_node(&tree, activation);
    let mut router = EventRouter::new("main");
    let commands = router.dispatch_accessibility_row_action(&mut tree, row, index, &AccessibilityUiEvent::Activate);
    assert_eq!(fired(&commands), vec![activation["fires"].as_str().expect("fires").to_string()]);
}

/// 🎯️ LAW (ticket 26/09/23 session 14, U6 T4): a tree row and a table row with the same `RowTarget` dispatch identically —
/// the activation and every row action fire their verb with the target's scope, version and ONE argument map, whichever row
/// carries them. Oracle: the contract's `🎯️row-target` fixture, shared with the React host's law.
#[test]
fn a_tree_row_and_a_table_row_with_one_target_dispatch_identically() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: Value = serde_json::from_str(include_str!("../../🧬️contract/🧪️tests/🧫️fixtures/🎯️row-target/🔣️.json")).expect("🎯️ the row-target fixture parses");
    let row = |case: &str| fixture["rows"].as_array().expect("fixture rows").iter().find(|row| row["case"] == case).unwrap_or_else(|| panic!("fixture row {case}"))["component"].clone();
    let stack = serde_json::json!({ "kind": "stack", "axis": "vertical", "gap": "none", "padding": { "all": "none" }, "align": "stretch", "justify": "start", "wrap": false, "grow": false });
    let record = |id: u64, key: &str, component: Value, children: Vec<u64>| serde_json::json!({ "id": id, "key": key, "component": component, "children": children, "layout": stack, "style": {}, "activity": "idle", "accessibility": {} });
    let document = serde_json::json!({
        "document": {
            "surface": "row.target", "revision": 1, "root": 0, "layoutEpoch": 0, "controller": fixture["target"]["scope"],
            "nodes": [
                record(0, "root", serde_json::json!({ "type": "container" }), vec![1, 4]),
                record(1, "tree", serde_json::json!({ "type": "tree" }), vec![2]),
                record(2, "section", serde_json::json!({ "type": "treeSection", "label": "Spaces" }), vec![3]),
                record(3, "tree-row", row("tree-row"), vec![]),
                record(4, "table", serde_json::json!({ "type": "table", "label": "Spaces", "columns": ["Name", "Kind"], "actionsLabel": "Actions" }), vec![5]),
                record(5, "table-row", row("table-row"), vec![]),
            ]
        },
        "viewport": { "width": 800.0, "height": 600.0 }
    });
    let (mut tree, _) = mounted(&document);
    let fired = |commands: Vec<UiCommand>| -> Vec<Value> {
        commands
            .iter()
            .filter_map(|command| match command {
                UiCommand::App { intent, .. } => Some(serde_json::json!({
                    "verb": intent.action.name.as_str(),
                    "binding": { "trigger": "activate", "action": { "scope": intent.action.scope.as_str(), "name": intent.action.name.as_str(), "version": intent.action.version }, "args": intent.args.clone().map(Value::from) }
                })),
                _ => None,
            })
            .collect()
    };
    let dispatched = |tree: &mut UiTree, id: u64| -> Vec<Value> {
        let node = tree.document_node(UiNodeId(id)).unwrap_or_else(|| panic!("row {id} mounted"));
        let mut router = EventRouter::new("main");
        let mut outcomes = fired(router.dispatch_accessibility(tree, node, &AccessibilityUiEvent::Activate));
        for (index, action) in fixture["rowActions"].as_array().expect("fixture row actions").iter().enumerate() {
            let commands = fired(router.dispatch_accessibility_row_action(tree, node, index, &AccessibilityUiEvent::Activate));
            if action["disabled"] == true {
                assert!(commands.is_empty(), "row {id}: a disabled row action dispatches nothing: {commands:?}");
                outcomes.push(serde_json::json!({ "verb": action["verb"], "refusal": "disabled" }));
            } else {
                outcomes.extend(commands);
            }
        }
        outcomes
    };
    let tree_row = dispatched(&mut tree, 3);
    let table_row = dispatched(&mut tree, 5);
    assert_eq!(tree_row, table_row, "one target dispatches identically from a tree row and a table row");
    assert_eq!(Value::from(tree_row), fixture["dispatch"], "the activation and every row action fire the fixture's bindings, a disabled one nothing");
    let projection = accessibility_projection(&tree, None);
    let disabled = fixture["rowActions"].as_array().expect("fixture row actions").iter().position(|action| action["disabled"] == true).expect("the fixture's disabled row action");
    let button = projection.iter().find(|node| node.key == format!("table-row::row-action::{disabled}")).expect("the disabled action is announced");
    assert!(button.disabled && !button.actionable && !button.focusable, "a disabled row action is announced disabled and unreachable: {button:?}");
}

/// ♿️ The closed language-neutral focus corpus preserves explained disabled actions and refuses unexplained ones.
#[test]
fn disabled_row_action_focus_matches_its_explanation_corpus() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/♿️disabled-row-action/🔣️.json")).expect("focus corpus");
    for case in cases.as_array().expect("cases") {
        let mut action = serde_json::json!({ "icon": "package-x", "label": case["label"], "verb": "edit", "disabled": case["disabled"] });
        if let Some(reason) = case["reason"].as_str() {
            action["reason"] = reason.into();
        }
        let component = serde_json::json!({ "type": "tableRow", "cells": [case["label"]], "target": { "scope": "s.space.home@1/*#editor", "version": 1, "args": {}, "activation": "open" }, "rowActions": [action] });
        let stack = serde_json::json!({ "kind": "stack", "axis": "vertical", "gap": "none", "padding": { "all": "none" }, "align": "stretch", "justify": "start", "wrap": false, "grow": false });
        let document = serde_json::json!({ "document": { "surface": "row.focus", "revision": 1, "root": 0, "layoutEpoch": 0, "controller": "s.space.home@1/*#editor", "nodes": [{ "id": 0, "key": "table", "component": { "type": "table", "label": case["label"], "columns": [case["label"]], "actionsLabel": case["label"] }, "children": [1], "layout": stack, "style": {}, "activity": "idle", "accessibility": {} }, { "id": 1, "key": "row", "component": component, "children": [], "layout": ui_contract::LayoutSpec::default(), "style": {}, "activity": "idle", "accessibility": {} }] }, "viewport": { "width": 800.0, "height": 600.0 } });
        let (mut tree, _) = mounted(&document);
        let projection = accessibility_projection(&tree, None);
        let button = projection.iter().find(|node| node.key == "row::row-action::0").expect("projected action");
        assert_eq!((button.disabled, button.focusable, button.tabbable, button.actionable, button.description.as_deref()), (case["disabled"].as_bool().unwrap(), case["focusable"].as_bool().unwrap(), case["focusable"].as_bool().unwrap(), case["actionable"].as_bool().unwrap(), case["description"].as_str()), "{}", case["id"]);
        let node = tree.document_node(UiNodeId(1)).expect("row mounted");
        let commands = EventRouter::new("main").dispatch_accessibility_row_action(&mut tree, node, 0, &AccessibilityUiEvent::Activate);
        assert_eq!(commands.iter().any(|command| matches!(command, UiCommand::App { .. })), case["actionable"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn a_viewport_narrower_than_the_columns_keeps_every_row_content_wide_and_scrolls() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut law = law();
    let narrow = law["expected"]["narrowViewportWidth"].clone();
    law["viewport"]["width"] = narrow;
    let (mut tree, root) = mounted(&law);
    let content = number(&law["expected"], "contentWidth");
    for row in law["expected"]["rows"].as_array().expect("rows") {
        let (x, _, w, _) = tree.mounted_layout(mounted_node(&tree, row)).expect("row layout");
        assert!(close(x, 0.0) && close(w, content), "{}: a fixed-width row is content wide, got width {w}", row["key"]);
    }
    let viewport = number(&law["viewport"], "width");
    let mut router = EventRouter::new("main");
    router.dispatch(&mut tree, root, &UiEvent::Scroll { x: 10.0, y: 30.0, delta_x: 1000.0, delta_y: 0.0, modifiers: Default::default() });
    let scrolled = tree.node(root).expect("table node").state.scroll_offset;
    assert!(close(scrolled.0, content - viewport) && close(scrolled.1, 0.0), "horizontal wheel scrolls the table to its maximum, got {scrolled:?}");
}

#[test]
fn fixed_table_rows_keep_their_absolute_origin_when_the_table_scrolls() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut fixture = law();
    fixture["document"]["nodes"][0]["component"]["frozenRows"] = serde_json::json!(1);
    fixture["document"]["nodes"][0]["component"]["window"]["offset"] = serde_json::json!(1);
    fixture["viewport"]["height"] = serde_json::json!(48);
    fixture["document"]["nodes"][2]["component"]["target"]["activation"] = serde_json::json!("other-action");
    let (mut tree, root) = mounted(&fixture);
    let fixed = tree.document_node(UiNodeId(1)).expect("fixed row");
    let scrolling = tree.document_node(UiNodeId(2)).expect("scrolling row");
    let before_fixed = tree.absolute_rect(fixed).unwrap().y;
    let before_scrolling = tree.absolute_rect(scrolling).unwrap().y;
    tree.node_mut(root).unwrap().state.scroll_offset.1 = 24.0;
    assert!(close(tree.absolute_rect(fixed).unwrap().y, before_fixed));
    assert!(close(tree.absolute_rect(scrolling).unwrap().y, before_scrolling - 24.0));
    let fixed_rect = tree.absolute_rect(fixed).unwrap();
    let (x, y) = (fixed_rect.x + 100.0, fixed_rect.y + fixed_rect.h * 0.5);
    let mut router = EventRouter::new("main");
    let mut commands = Vec::new();
    for press in 0..2 {
        router.advance_clock(&mut tree, 0.1 * press as f64);
        router.dispatch(&mut tree, root, &UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() });
        commands.extend(router.dispatch(&mut tree, root, &UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers: Default::default() }));
    }
    assert_eq!(fired(&commands), ["open-space".to_owned()]);
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let layout = tree.accepted_layout(root).unwrap();
    let absolute = tree.absolute_rect(root).unwrap();
    let mut draw = DrawList::default();
    let mut cursor = RetainedNodePaintCursor::default();
    let mut complete = false;
    for _ in 0..16_384 {
        match paint_node_step_with_driver(&tree, root, absolute.x - layout.x, absolute.y - layout.y, &theme, &mut atlas, None, false, semio_ui_wgpu_paint::RetainedPaintPresentation::default(), false, ui_contract::FlowInline::Ltr, None, &mut draw, &mut cursor) {
            RetainedNodePaintStep::Pending => (),
            RetainedNodePaintStep::Complete => { complete = true; break; }
            RetainedNodePaintStep::Fault => panic!("frozen table paint fault"),
        }
    }
    assert!(complete);
    let fixed_bottom = (fixed_rect.y + fixed_rect.h).ceil() as u32;
    assert!(draw.layers.iter().any(|layer| layer.scissor.is_some_and(|clip| clip.y >= fixed_bottom)), "scrolling row output has a clip below the fixed band");
}

#[test]
fn fixed_table_columns_keep_their_viewport_band_during_horizontal_scroll() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut fixture = law();
    fixture["document"]["nodes"][0]["component"]["frozenColumns"] = serde_json::json!(1);
    fixture["document"]["nodes"][0]["component"]["columnWindow"] = serde_json::json!({"total": 2, "offset": 1, "rowExtent": "standard"});
    fixture["viewport"]["width"] = serde_json::json!(200);
    let (mut tree, root) = mounted(&fixture);
    let fixed = tree.document_node(UiNodeId(4)).unwrap();
    let scrolling = tree.document_node(UiNodeId(5)).unwrap();
    let fixed_before = tree.absolute_rect(fixed).unwrap();
    let scrolling_before = tree.absolute_rect(scrolling).unwrap();
    tree.node_mut(root).unwrap().state.scroll_offset.0 = 100.0;
    let fixed_after = tree.absolute_rect(fixed).unwrap();
    let scrolling_after = tree.absolute_rect(scrolling).unwrap();
    assert!(close(fixed_after.x, fixed_before.x));
    assert!(close(scrolling_after.x, scrolling_before.x - 100.0));
    let (x, y) = (fixed_after.x + fixed_after.w * 0.5, fixed_after.y + fixed_after.h * 0.5);
    let mut router = EventRouter::new("main");
    router.dispatch(&mut tree, root, &UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() });
    assert!(tree.node(fixed).unwrap().flags.contains(semio_ui_retained_tree::tree::NodeFlags::FOCUSED));
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let layout = tree.accepted_layout(root).unwrap();
    let absolute = tree.absolute_rect(root).unwrap();
    let mut draw = DrawList::default();
    let mut cursor = RetainedNodePaintCursor::default();
    let mut complete = false;
    for _ in 0..16_384 {
        match paint_node_step_with_driver(&tree, root, absolute.x - layout.x, absolute.y - layout.y, &theme, &mut atlas, None, false, semio_ui_wgpu_paint::RetainedPaintPresentation::default(), false, ui_contract::FlowInline::Ltr, None, &mut draw, &mut cursor) {
            RetainedNodePaintStep::Pending => (),
            RetainedNodePaintStep::Complete => { complete = true; break; }
            RetainedNodePaintStep::Fault => panic!("frozen column paint fault"),
        }
    }
    assert!(complete);
    assert!(draw.layers.iter().any(|layer| layer.scissor.is_some_and(|clip| clip.x == 0 && clip.w == 192)), "fixed band is clipped to its viewport track");
    assert!(draw.layers.iter().any(|layer| layer.scissor.is_some_and(|clip| clip.x == 192 && clip.w == 8)), "scrolling band cannot paint over the fixed track");
}

#[test]
fn cancelling_a_frozen_cell_paint_restores_the_parent_scissor() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut fixture = law();
    fixture["document"]["nodes"][0]["component"]["frozenColumns"] = serde_json::json!(1);
    fixture["document"]["nodes"][0]["component"]["columnWindow"] = serde_json::json!({"total": 2, "offset": 1, "rowExtent": "standard"});
    fixture["viewport"]["width"] = serde_json::json!(200);
    let (tree, root) = mounted(&fixture);
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let layout = tree.accepted_layout(root).unwrap();
    let absolute = tree.absolute_rect(root).unwrap();
    let mut draw = DrawList::default();
    let mut cursor = RetainedNodePaintCursor::default();
    let mut clipped = false;
    for _ in 0..16_384 {
        let step = paint_node_step_with_driver(&tree, root, absolute.x - layout.x, absolute.y - layout.y, &theme, &mut atlas, None, false, semio_ui_wgpu_paint::RetainedPaintPresentation::default(), false, ui_contract::FlowInline::Ltr, None, &mut draw, &mut cursor);
        assert_ne!(step, RetainedNodePaintStep::Fault);
        if draw.layers.last().and_then(|layer| layer.scissor).is_some_and(|clip| clip.x == 0 && clip.w == 192) { clipped = true; break; }
        assert_ne!(step, RetainedNodePaintStep::Complete);
    }
    assert!(clipped);
    cursor.cancel_draw_route(&mut draw);
    assert_eq!(draw.layers.last().and_then(|layer| layer.scissor).map(|clip| (clip.x, clip.w)), Some((0, 200)));
}

#[test]
fn authored_header_track_preserves_compact_column_geometry() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️table-row-headers/🔣️.json")).expect("neutral row headers");
    let gutter = semio_ui_wgpu_layout::table::table_row_header_width(true);
    assert!(close(gutter, number(&fixture, "gutterPx")));
    assert!(close(semio_ui_wgpu_layout::table::table_row_header_width(false), 0.0));
    let metrics = TreeRowMetrics::from_theme(&Theme::default());
    for rtl in [false, true] {
        let baseline = semio_ui_wgpu_layout::table::table_column_text_span(640.0, 0, metrics.gap, rtl);
        let shifted = semio_ui_wgpu_layout::table::table_column_text_span_with_gutter(640.0, 0, metrics.gap, rtl, gutter);
        assert!(close(shifted.0, baseline.0 + if rtl { -gutter } else { gutter }));
        assert!(close(shifted.1, baseline.1));
    }
}

#[test]
fn authored_headers_are_projected_as_row_headers() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut law = law();
    let headers: Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️table-row-headers/🔣️.json")).expect("neutral row headers");
    let mut row = 0;
    for node in law["document"]["nodes"].as_array_mut().expect("nodes") {
        match node["component"]["type"].as_str() {
            Some("table") => node["component"]["rowHeaders"] = Value::Bool(true),
            Some("tableRow") if row < 2 => {
                node["component"]["header"] = headers["headers"][row].clone();
                row += 1;
            }
            _ => {}
        }
    }
    let (tree, root) = mounted(&law);
    let theme = Theme::default();
    let projection = accessibility_projection(&tree, Some((ui_contract::UiFlow::default(), TreeRowMetrics::from_theme(&theme))));
    let row_headings: Vec<_> = projection.iter().filter(|node| node.role == "rowheader").collect();
    let gutter = number(&headers, "gutterPx");
    for (heading, expected) in row_headings.iter().zip(law["expected"]["rows"].as_array().unwrap()) {
        let [x, y, width, height] = heading.rect.expect("a painted row heading has platform bounds");
        assert!(close(x, 0.0) && close(width, gutter));
        assert!(close(y, number(expected, "y")) && close(height, number(expected, "height")));
    }
    let column = projection.iter().find(|node| node.key.ends_with("::column-header::0")).unwrap();
    let [x, y, width, height] = column.rect.expect("a painted column heading has platform bounds");
    assert!(close(x, gutter) && close(y, 0.0));
    assert!(close(width, semio_ui_wgpu_layout::table::TABLE_COLUMN_WIDTH_PX));
    assert!(close(height, TreeRowMetrics::from_theme(&theme).header_height));
    let actual: Vec<_> = projection.iter().filter(|node| node.role == "rowheader").filter_map(|node| node.label.as_deref()).collect();
    assert_eq!(actual, vec!["1", "3"]);
    let mut atlas = FontAtlas::builtin();
    let layout = tree.accepted_layout(root).expect("table layout");
    let absolute = tree.absolute_rect(root).expect("table bounds");
    let mut draw = DrawList::default();
    let mut cursor = RetainedNodePaintCursor::default();
    let mut complete = false;
    for _ in 0..16_384 {
        match paint_node_step_with_driver(&tree, root, absolute.x - layout.x, absolute.y - layout.y, &theme, &mut atlas, None, false, semio_ui_wgpu_paint::RetainedPaintPresentation::default(), false, ui_contract::FlowInline::Ltr, None, &mut draw, &mut cursor) {
            RetainedNodePaintStep::Pending => {}
            RetainedNodePaintStep::Complete => { complete = true; break; }
            RetainedNodePaintStep::Fault => panic!("table paint fault"),
        }
    }
    assert!(complete);
    for expected in law["expected"]["rows"].as_array().unwrap().iter().take(2) {
        assert_eq!(glyphs_in(&draw, 0.0, number(expected, "y"), number(&headers, "gutterPx"), number(expected, "height")), 1);
    }
}

#[test]
fn taffy_confirms_the_row_header_gutter_offsets_the_data_track() {
    use taffy::style_helpers::length;
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️table-row-headers/🔣️.json")).expect("neutral row headers");
    let gutter = number(&fixture, "gutterPx");
    let metrics = TreeRowMetrics::from_theme(&Theme::default());
    let (_, width) = semio_ui_wgpu_layout::table::table_column_text_span_with_gutter(640.0, 0, metrics.gap, false, gutter);
    let mut solver: taffy::TaffyTree<()> = taffy::TaffyTree::new();
    solver.disable_rounding();
    let cell = solver.new_leaf(taffy::Style { size: taffy::geometry::Size { width: length(width), height: length(metrics.row_height) }, ..taffy::Style::default() }).unwrap();
    let row = solver.new_with_children(taffy::Style {
        display: taffy::style::Display::Flex,
        flex_direction: taffy::style::FlexDirection::Row,
        padding: taffy::geometry::Rect { left: length(gutter + metrics.gap), right: length(0.0), top: length(0.0), bottom: length(0.0) },
        size: taffy::geometry::Size { width: length(640.0), height: length(metrics.row_height) },
        ..taffy::Style::default()
    }, &[cell]).unwrap();
    solver.compute_layout(row, taffy::geometry::Size { width: taffy::style::AvailableSpace::MaxContent, height: taffy::style::AvailableSpace::MaxContent }).unwrap();
    let expected = semio_ui_wgpu_layout::table::table_column_text_span_with_gutter(640.0, 0, metrics.gap, false, gutter);
    let solved = solver.layout(cell).unwrap();
    assert!(close(solved.location.x, expected.0));
    assert!(close(solved.size.width, expected.1));
}
