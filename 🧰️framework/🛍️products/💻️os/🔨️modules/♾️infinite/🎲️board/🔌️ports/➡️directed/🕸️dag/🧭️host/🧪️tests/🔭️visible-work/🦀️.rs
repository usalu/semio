//! 🔭️ Work a frame does must not grow with the invisible part of a graph, and nodes never end up on top of each other.

use semio_framework_canvas::Scene;
use semio_framework_test_fixtures::fixture_text;
use semio_os_infinite_board_dag_graph::DagFrameWork;
use semio_os_infinite_board_dag_host::DagHost;
use semio_os_infinite_directed_presentation::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../🧫️fixtures/🔭️visible-work/🔣️.json")).expect("fixture")
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().expect("number")
}

fn node(id: String, x: f64, y: f64) -> DagNodeSpec {
    DagNodeSpec { id, name: "Addition".into(), abbreviation: "Add".into(), icon: "emoji:➕️".into(), x, y, width: 120.0, height: 58.0, kind: DagNodeKind::Computation { inputs: vec![IoPortSpec::named("A", "A", "a", "First"), IoPortSpec::named("B", "B", "b", "Second")], outputs: vec![IoPortSpec::named("S", "Sum", "sum", "Sum")], variadic_inputs: false, variadic_outputs: false }, ..Default::default() }
}

fn host(nodes: Vec<DagNodeSpec>, edges: Vec<DagHostSnapshotEdge>) -> DagHost {
    let mut host = DagHost::from_host_snapshot_without_layout(DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges });
    host.viewport.set_viewport(1600, 1000, 1.0);
    host
}

fn wire(index: usize, source: &str, target: &str) -> DagHostSnapshotEdge {
    DagHostSnapshotEdge { id: format!("e{index}"), source: format!("{source}@sum"), target: format!("{target}@a"), ..Default::default() }
}

fn scene_of(fixture: &Value, invisible: usize) -> DagHost {
    let (columns, rows) = (number(fixture, "visibleColumns") as usize, number(fixture, "visibleRows") as usize);
    let (column_step, row_step, far) = (number(fixture, "columnStep"), number(fixture, "rowStep"), number(fixture, "invisibleOrigin"));
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for column in 0..columns {
        for row in 0..rows {
            nodes.push(node(format!("v{column}-{row}"), (column as f64 - 1.5) * column_step, (row as f64 - 2.0) * row_step));
            if column > 0 {
                edges.push(wire(edges.len(), &format!("v{}-{row}", column - 1), &format!("v{column}-{row}")));
            }
        }
    }
    for index in 0..invisible {
        nodes.push(node(format!("h{index}"), far + (index / 50) as f64 * column_step, far + (index % 50) as f64 * row_step));
        if index >= 50 {
            edges.push(wire(edges.len(), &format!("h{}", index - 50), &format!("h{index}")));
        }
    }
    host(nodes, edges)
}

fn frame(host: &mut DagHost, zoom: f64) -> (DagFrameWork, usize) {
    host.graph.set_camera(0.0, 0.0, zoom);
    host.graph.take_frame_work();
    let mut scene = Scene::new();
    host.paint_scene(&mut scene, 1600, 1000, 1.0);
    let labels = host.label_overlay_paint_state_json().expect("labels");
    let labels: Value = serde_json::from_str(&labels).expect("json");
    (host.graph.take_frame_work(), labels["labels"].as_array().expect("rows").len())
}

#[test]
fn frame_work_does_not_grow_with_the_invisible_part() {
    let fixture = fixture();
    for zoom in fixture["zooms"].as_array().expect("zooms").iter().filter_map(Value::as_f64) {
        let mut found = Vec::new();
        for invisible in fixture["invisible"].as_array().expect("invisible").iter().filter_map(Value::as_u64) {
            let mut host = scene_of(&fixture, invisible as usize);
            found.push(frame(&mut host, zoom));
        }
        assert!(found[0].0.nodes > 0, "nothing painted at {zoom}");
        assert!(found.windows(2).all(|pair| pair[0] == pair[1]), "work grew with the invisible part at {zoom}: {found:?}");
    }
}

#[test]
fn a_second_frame_lays_out_nothing_again() {
    let mut host = scene_of(&fixture(), 0);
    frame(&mut host, 1.0);
    let (work, rows) = frame(&mut host, 1.0);
    assert!(rows > 0);
    assert_eq!(work.layouts, 0);
}

#[test]
fn a_drag_step_copies_only_the_dragged_node_in_a_large_graph() {
    let fixture = fixture();
    let mut host = scene_of(&fixture, 2000);
    frame(&mut host, 1.0);
    let (x, y) = host.graph.node_index("v1-2").map(|index| (host.graph.host_snapshot.nodes[index].x + 800.0, host.graph.host_snapshot.nodes[index].y + 500.0)).expect("node");
    host.pointer_down_screen(x, y, 0, false, false, false, false);
    host.pointer_move_screen(x + 20.0, y + 8.0, false, false, false);
    host.graph.take_frame_work();
    host.pointer_move_screen(x + 44.0, y + 16.0, false, false, false);
    let work = host.graph.take_frame_work();
    assert_eq!(work.positions, 1, "{work:?}");
    assert_eq!((work.engine_nodes, work.engine_edges), (0, 0), "{work:?}");
}

fn covering(host: &DagHost, gap: f64) -> Vec<(String, String)> {
    let nodes = &host.graph.host_snapshot.nodes;
    let mut found = Vec::new();
    for (index, a) in nodes.iter().enumerate() {
        for b in &nodes[index + 1..] {
            if (a.x - b.x).abs() < (a.width + b.width) * 0.5 + gap - 0.001 && (a.y - b.y).abs() < (a.height + b.height) * 0.5 + gap - 0.001 {
                found.push((a.id.clone(), b.id.clone()));
            }
        }
    }
    found
}

#[test]
fn a_node_dropped_on_another_moves_to_the_nearest_free_place() {
    let fixture = fixture();
    let drop = &fixture["drop"];
    let nodes = drop["nodes"].as_array().expect("nodes").iter().map(|entry| node(entry["id"].as_str().expect("id").into(), number(entry, "x"), number(entry, "y"))).collect::<Vec<_>>();
    let dragged = drop["dragged"].as_str().expect("dragged");
    for target in drop["onto"].as_array().expect("onto").iter().filter_map(Value::as_str) {
        let mut host = host(nodes.clone(), Vec::new());
        let at = |host: &DagHost, id: &str| host.graph.host_snapshot.nodes.iter().find(|node| node.id == id).map(|node| (node.x + 800.0, node.y + 500.0)).expect("node");
        let (from, to) = (at(&host, dragged), at(&host, target));
        host.pointer_down_screen(from.0, from.1, 0, false, false, false, false);
        host.pointer_move_screen((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5, false, false, false);
        host.pointer_move_screen(to.0, to.1, false, false, false);
        host.pointer_up_screen(to.0, to.1, false, false, false);
        assert_ne!(at(&host, dragged), from, "the drag did not move the node");
        assert_eq!(covering(&host, 0.0), Vec::new(), "dropped onto {target}");
    }
}

#[test]
fn a_node_placed_on_others_finds_a_free_position_with_its_gap() {
    let gap = number(&fixture(), "placementGap");
    let mut host = host((0..9).map(|index| node(format!("n{index}"), f64::from(index % 3) * 8.0, f64::from(index / 3) * 8.0)).collect(), Vec::new());
    for index in 1..9 {
        let pending: Vec<usize> = (index + 1..9).collect();
        let (x, y) = host.graph.free_position(index, &pending).expect("position");
        let id = host.graph.host_snapshot.nodes[index].id.clone();
        host.graph.set_widget_position(&id, x, y).expect("moved");
    }
    assert_eq!(covering(&host, gap), Vec::new());
}

#[test]
fn an_automatic_layout_never_overlaps() {
    let nodes: Vec<DagNodeSpec> = (0..12).map(|index| node(format!("n{index}"), 0.0, 0.0)).collect();
    let edges: Vec<DagHostSnapshotEdge> = (4..12).map(|index| wire(index, &format!("n{}", index - 4), &format!("n{index}"))).collect();
    let mut host = DagHost::from_host_snapshot(DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges });
    host.viewport.set_viewport(1600, 1000, 1.0);
    assert_eq!(covering(&host, 0.0), Vec::new());
}
