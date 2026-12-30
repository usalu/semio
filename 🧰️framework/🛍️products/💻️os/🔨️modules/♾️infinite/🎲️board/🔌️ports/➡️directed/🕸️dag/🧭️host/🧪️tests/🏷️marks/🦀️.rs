//! 🧪️ dag-host tests (🏷️marks): every tone on nodes, wires and ports in both themes, precedence, selection, hover text and the opted-in rows.

use semio_framework_canvas::draw_list::{scene_draw_list_json, DrawListOptions};
use semio_framework_canvas::Scene;
use semio_framework_test_fixtures::repo_text;
use semio_os_infinite_board_dag_host::DagHost;
use semio_os_infinite_board_dag_model::{computation_node_height, computation_node_width, dag_graph_edit_rows_json, DagDropRows, DagMarkTone, DagMarks, DagWireInsert};
use semio_os_infinite_board_engine::CanvasPalette;
use semio_os_infinite_directed_presentation::*;
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(repo_text!("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json")).expect("node graph marks fixture")
}

fn node(id: &str, x: f64) -> DagNodeSpec {
    let inputs = vec![IoPortSpec { id: "in".into(), label: "in".into(), ..Default::default() }];
    let outputs = vec![IoPortSpec { id: "out".into(), label: "out".into(), ..Default::default() }];
    let width = computation_node_width(id, &inputs, &outputs);
    let height = computation_node_height(1, 1, false, false);
    DagNodeSpec::computation(id.into(), id, id, "emoji:🔢️".into(), inputs, outputs, false, false, x, 0.0, width, height)
}

fn host(dark: bool) -> DagHost {
    let edges = vec![DagHostSnapshotEdge { id: "wire".into(), source: dag_endpoint("a", "out"), target: dag_endpoint("b", "in"), ..Default::default() }];
    let mut host = DagHost::from_host_snapshot_without_layout(DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes: vec![node("a", -200.0), node("b", 200.0)], edges });
    host.viewport.set_viewport(1000, 600, 1.0);
    host.viewport.canvas_theme = CanvasPalette::from_board_palette(if dark { &ui_styling::BOARD_DARK } else { &ui_styling::BOARD_LIGHT });
    host
}

fn marks(rows: &[(&str, &str)]) -> DagMarks {
    DagMarks::from_json(&Value::from(rows.iter().map(|(target, tone)| json!({ "target": target, "tone": tone, "label": format!("{target} is {tone}") })).collect::<Vec<_>>()).to_string())
}

fn strokes(host: &DagHost) -> Vec<(Vec<u64>, Vec<f64>)> {
    let mut scene = Scene::new();
    host.paint_scene(&mut scene, 1000, 600, 1.0);
    let list: Value = serde_json::from_str(&scene_draw_list_json(&scene, DrawListOptions::default())).expect("draw list");
    list["commands"].as_array().expect("commands").iter().filter(|command| command[0] == "s").map(|command| {
        let dash = command[4].as_array().expect("dash").iter().filter_map(Value::as_f64).collect();
        let color = command[6].as_array().expect("color").iter().filter_map(Value::as_u64).collect();
        (color, dash)
    }).collect()
}

fn drawn(host: &DagHost, tone: DagMarkTone) -> usize {
    let style = tone.style(host.viewport.canvas_theme.raster_clear);
    let rgba = style.color.to_rgba8();
    let color = vec![u64::from(rgba.r), u64::from(rgba.g), u64::from(rgba.b), u64::from(rgba.a)];
    strokes(host).iter().filter(|(found, dash)| *found == color && dash.as_slice() == style.dash).count()
}

#[test]
fn every_tone_outlines_nodes_wires_and_ports_in_both_themes() {
    for dark in [false, true] {
        for tone in DagMarkTone::ALL {
            let mut host = host(dark);
            let bare = drawn(&host, tone);
            let mut counts = vec![bare];
            for target in ["a", "wire", "a@out"] {
                host.set_marks(marks(&[(target, tone.code())]));
                counts.push(drawn(&host, tone) - bare);
            }
            assert!(counts[1..].iter().all(|added| *added >= 1), "{tone:?} dark={dark}: {counts:?}");
        }
    }
}

#[test]
fn the_cues_of_the_tones_differ_without_colour() {
    let ground = host(false).viewport.canvas_theme.raster_clear;
    let cues: Vec<String> = DagMarkTone::ALL.iter().map(|tone| tone.style(ground)).map(|style| format!("{:?}", (style.dash, style.glyph, style.double))).collect();
    assert_eq!(cues.iter().collect::<std::collections::BTreeSet<_>>().len(), cues.len());
    let dark = host(true).viewport.canvas_theme.raster_clear;
    for tone in DagMarkTone::ALL {
        assert_ne!(tone.style(ground).color.to_rgba8(), tone.style(dark).color.to_rgba8());
    }
}

#[test]
fn several_marks_on_one_target_resolve_by_precedence() {
    let fixture = fixture();
    let resolved = DagMarks::from_json(&fixture["resolution"]["marks"].to_string());
    let found: Vec<Value> = resolved.iter().map(|mark| json!({ "target": mark.target, "tone": mark.tone.code(), "label": mark.label })).collect();
    assert_eq!(Value::from(found), fixture["resolution"]["expected"]);
}

#[test]
fn a_mark_leaves_the_selection_ring_and_hover_shows_its_label() {
    let mut host = host(false);
    host.set_marks(marks(&[("a", "removed")]));
    host.graph.set_selection(&["a".to_string()]);
    let selected = host.viewport.canvas_theme.node_stroke_selected.to_rgba8();
    assert!(strokes(&host).iter().any(|(color, _)| color[..3] == [u64::from(selected.r), u64::from(selected.g), u64::from(selected.b)]));
    assert!(drawn(&host, DagMarkTone::Removed) >= 1);
    assert!(!host.label_overlay_paint_state_json().expect("rows").contains("a is removed"));
    host.graph.set_hover(Some("a"));
    assert!(host.label_overlay_paint_state_json().expect("rows").contains("a is removed"));
}

fn rows(host: &mut DagHost) -> Vec<Value> {
    let edits = host.graph.take_graph_edits();
    serde_json::from_str::<Value>(&dag_graph_edit_rows_json(&edits, None)).expect("rows")["operations"].as_array().expect("operations").clone()
}

fn drag_port_to_empty_canvas(host: &mut DagHost, endpoint: &str) {
    let handle = host.graph.handle_key_map.iter().find(|(_, key)| key.as_str() == endpoint).map(|(id, _)| *id).expect("handle");
    let world = host.graph.engine.render_snapshot().handles.iter().find(|(id, _, _)| *id == handle).map(|(_, point, _)| *point).expect("painted handle");
    host.pointer_down_screen(world.x + 500.0, world.y + 300.0, 0, false, false, false, false);
    host.pointer_move_screen(500.0, 560.0, false, false, false);
    host.pointer_up_screen(500.0, 560.0, false, false, false);
}

#[test]
fn drop_rows_are_sent_only_when_declared() {
    let mut host = host(false);
    drag_port_to_empty_canvas(&mut host, "b@out");
    let pending = &fixture()["pendingWireAfterRelease"];
    assert_eq!(host.take_wire_drop().is_some(), pending["undeclared"]);
    assert!(!host.drop_palette_item("atom", 512.0, 296.0));
    host.graph.set_selection(&["a".to_string()]);
    assert!(!host.delete_selection_row());
    assert_eq!(rows(&mut host), Vec::<Value>::new());

    host.pointer.drop_rows = DagDropRows { insert: true, insert_wired: Some(DagWireInsert { neuron_kind: "node".into(), input_port: Some("in".into()), output_port: None }), delete: true };
    drag_port_to_empty_canvas(&mut host, "b@out");
    assert_eq!(rows(&mut host), vec![json!({ "operation": "insertWired", "neuronKind": "node", "x": 0.0, "y": 260.0, "nodeId": "b", "portId": "out", "direction": "output", "newPortId": "in" })]);
    assert_eq!(host.take_wire_drop().is_some(), pending["inserted"]);
    drag_port_to_empty_canvas(&mut host, "a@in");
    assert_eq!(host.take_wire_drop().is_some(), pending["undeclaredPort"]);
    assert_eq!(rows(&mut host), Vec::<Value>::new(), "no port is declared for a drag from an input");
    for case in fixture()["palette"].as_array().expect("palette") {
        let sent = host.drop_palette_item(case["payload"].as_str().expect("payload"), 512.0, 296.0);
        assert_eq!(sent, !case["row"].is_null());
        let expected: Vec<Value> = case["row"].as_object().map(|row| {
            let mut row = row.clone();
            row.insert("x".into(), json!(12.0));
            row.insert("y".into(), json!(-4.0));
            Value::Object(row)
        }).into_iter().collect();
        assert_eq!(rows(&mut host), expected);
    }
    host.graph.set_selection(&["a".to_string()]);
    assert!(host.delete_selection_row());
    assert_eq!(rows(&mut host), vec![json!({ "operation": "delete", "nodeIds": ["a"], "synapseIds": [] })]);
}
