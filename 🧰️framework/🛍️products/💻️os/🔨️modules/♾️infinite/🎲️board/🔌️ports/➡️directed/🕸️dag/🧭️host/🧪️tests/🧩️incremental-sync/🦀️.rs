//! 🧩️ Incremental sync: after any edit the engine and the indices equal a build from scratch, and only the nodes and wires concerned are written.

use semio_framework_test_fixtures::fixture_text;
use semio_os_infinite_board_dag_host::DagHost;
use semio_os_infinite_board_dag_model::DagNodeFacts;
use semio_os_infinite_directed_presentation::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../🧫️fixtures/🧩️incremental-sync/🔣️.json")).expect("fixture")
}

fn number(value: &Value, key: &str) -> u64 {
    value[key].as_u64().expect("number")
}

/// 🎲️ A repeatable xorshift sequence.
struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound.max(1) as u64) as usize
    }
}

fn port(id: &str) -> IoPortSpec {
    IoPortSpec::named(id, id, id, id)
}

fn step(serial: usize, x: f64, y: f64) -> DagNodeSpec {
    DagNodeSpec { id: format!("n{serial}"), name: "Addition".into(), abbreviation: "Add".into(), icon: "emoji:➕️".into(), x, y, width: 120.0, height: 58.0, kind: DagNodeKind::Computation { inputs: vec![port("a"), port("b")], outputs: vec![port("sum")], variadic_inputs: false, variadic_outputs: false }, ..Default::default() }
}

fn slider(serial: usize, x: f64, y: f64) -> DagNodeSpec {
    DagNodeSpec { kind: DagNodeKind::Slider { min: 0.0, max: 9.0, step: 1.0, value: 3.0, output: port("sum") }, ..step(serial, x, y) }
}

fn wire(serial: usize, source: &str, target: &str, input: &str) -> DagHostSnapshotEdge {
    DagHostSnapshotEdge { id: format!("e{serial}"), source: format!("{source}@sum"), target: format!("{target}@{input}"), ..Default::default() }
}

fn document(nodes: Vec<DagNodeSpec>, edges: Vec<DagHostSnapshotEdge>) -> DagHostSnapshot {
    DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges }
}

fn serial_of(id: &str) -> usize {
    id[1..].parse().expect("numbered")
}

/// ✏️ One random edit of the document; wires only run from older to newer nodes, so no cycle arises.
fn edit(dice: &mut Dice, next: &mut usize, host: &mut DagHost, document: &mut DagHostSnapshot) {
    let count = document.nodes.len();
    let picked = dice.below(count);
    match dice.below(9) {
        0 => {
            document.nodes[picked].x += dice.below(900) as f64 - 450.0;
            document.nodes[picked].y += dice.below(900) as f64 - 450.0;
        }
        1 => {
            if let Some(DagNodeKind::Slider { value, .. }) = document.nodes.iter_mut().map(|node| &mut node.kind).find(|kind| matches!(kind, DagNodeKind::Slider { .. })) {
                *value = dice.below(10) as f64;
            }
        }
        2 => {
            *next += 1;
            let source = document.nodes[picked].id.clone();
            document.nodes.insert(dice.below(count), step(*next, dice.below(2000) as f64, dice.below(2000) as f64));
            document.edges.push(wire(*next, &source, &format!("n{next}"), "a"));
        }
        3 if count > 2 => {
            let gone = document.nodes.remove(picked).id;
            document.edges.retain(|edge| !edge.source.starts_with(&format!("{gone}@")) && !edge.target.starts_with(&format!("{gone}@")));
        }
        4 => {
            let other = dice.below(count);
            let (a, b) = (serial_of(&document.nodes[picked].id), serial_of(&document.nodes[other].id));
            let (source, target) = (format!("n{}", a.min(b)), format!("n{}", a.max(b)));
            let input = ["a", "b"][dice.below(2)];
            let taken = document.edges.iter().any(|edge| edge.target == format!("{target}@{input}"));
            let computes = document.nodes.iter().any(|node| node.id == target && matches!(node.kind, DagNodeKind::Computation { .. }));
            if a != b && !taken && computes {
                *next += 1;
                document.edges.insert(dice.below(document.edges.len() + 1), wire(*next, &source, &target, input));
            }
        }
        5 if !document.edges.is_empty() => {
            document.edges.remove(dice.below(document.edges.len()));
        }
        6 => {
            let id = document.nodes[picked].id.clone();
            if let DagNodeKind::Computation { inputs, .. } = &mut document.nodes[picked].kind {
                if inputs.len() == 2 {
                    inputs.push(port("c"));
                } else {
                    inputs.pop();
                    document.edges.retain(|edge| edge.target != format!("{id}@c"));
                }
            }
        }
        7 => document.nodes[picked].name = "A much longer operator name".chars().take(3 + dice.below(24)).collect(),
        _ => {
            let title = Some("Title".repeat(1 + dice.below(4)));
            let id = document.nodes[picked].id.clone();
            host.graph.set_node_facts(&id, Some(DagNodeFacts { title, ..Default::default() }));
        }
    }
}

/// 🖼️ Everything the engine and the indices hold, addressed by widget and wire ids.
fn picture(host: &DagHost) -> Vec<String> {
    let graph = &host.graph;
    let key = |hid: u64| graph.handle_key_map.get(&hid).cloned().unwrap_or_default();
    let mut found = vec![format!("{} nodes, {} ports, {} wires", graph.engine.nodes.len(), graph.engine.handles.len(), graph.engine.edges.len())];
    for (index, node) in graph.host_snapshot.nodes.iter().enumerate() {
        let held = graph.engine_node_id_for_index(index).and_then(|nid| graph.engine.nodes.get(&nid)).expect("engine node");
        let ports: Vec<String> = graph.node_handles(index).iter().map(|hid| format!("{} {}", key(*hid), graph.engine.handles.get(hid).expect("engine port").angle)).collect();
        found.push(format!("{} {:?} {} {} {ports:?}", node.id, held.center, held.width, held.height));
    }
    for (index, edge) in graph.host_snapshot.edges.iter().enumerate() {
        let eid = graph.edge_engine_ids[index].expect("engine wire");
        let held = graph.engine.edges.get(&eid).expect("engine wire");
        found.push(format!("{} {} {} {:?}", edge.id, key(held.source), key(held.target), graph.engine.edge_curve(eid)));
    }
    let mut seen = Vec::new();
    for column in -3..6 {
        for row in -3..6 {
            let (x, y) = (f64::from(column) * 400.0, f64::from(row) * 400.0);
            graph.visible_nodes([x, y, x + 400.0, y + 400.0], &mut seen);
            let nodes: Vec<&str> = seen.iter().map(|&index| graph.host_snapshot.nodes[index].id.as_str()).collect();
            found.push(format!("{column},{row} {nodes:?}"));
            graph.visible_edges([x, y, x + 400.0, y + 400.0], &mut seen);
            let wires: Vec<&str> = seen.iter().map(|&index| graph.host_snapshot.edges[index].id.as_str()).collect();
            found.push(format!("{column},{row} {wires:?}"));
        }
    }
    found
}

#[test]
fn synced_edits_equal_a_build_from_scratch() {
    let law = &fixture()["random"];
    let mut dice = Dice(number(law, "seed"));
    for sequence in 0..number(law, "sequences") {
        let mut next = number(law, "nodes") as usize;
        let mut wanted = document((0..next).map(|serial| if serial == 0 { slider(serial, 0.0, 0.0) } else { step(serial, (serial % 6) as f64 * 260.0, (serial / 6) as f64 * 140.0) }).collect(), Vec::new());
        next += 1;
        let mut live = DagHost::from_host_snapshot_without_layout(wanted.clone());
        for turn in 0..number(law, "edits") {
            edit(&mut dice, &mut next, &mut live, &mut wanted);
            live.sync_host_snapshot(wanted.clone());
            let mut fresh = DagHost::from_host_snapshot_without_layout(wanted.clone());
            fresh.graph.set_all_node_facts(live.graph.scene.facts.clone());
            assert_eq!(picture(&live), picture(&fresh), "sequence {sequence}, edit {turn}");
        }
    }
}

#[test]
fn one_edit_in_a_large_graph_writes_only_what_it_concerns() {
    let fixture = fixture();
    let (grid, law) = (&fixture["grid"], &fixture["work"]);
    let (count, rows, column_step, row_step) = (number(grid, "nodes") as usize, number(grid, "rows") as usize, number(grid, "columnStep") as f64, number(grid, "rowStep") as f64);
    let place = |serial: usize| ((serial / rows) as f64 * column_step, (serial % rows) as f64 * row_step);
    let nodes = (0..count).map(|serial| if serial == 0 { slider(serial, 0.0, 0.0) } else { step(serial, place(serial).0, place(serial).1) }).collect();
    let edges = (rows..count).map(|serial| wire(serial, &format!("n{}", serial - rows), &format!("n{serial}"), "a")).collect();
    let mut wanted = document(nodes, edges);
    let mut host = DagHost::from_host_snapshot_without_layout(wanted.clone());
    host.graph.take_frame_work();
    let written = |host: &mut DagHost, wanted: &DagHostSnapshot, kind: &str| {
        host.sync_host_snapshot(wanted.clone());
        let work = host.graph.take_frame_work();
        assert_eq!((work.engine_nodes, work.engine_edges, work.filings), (number(&law[kind], "engineNodes"), number(&law[kind], "engineEdges"), number(&law[kind], "filings")), "{kind}");
    };

    wanted.nodes[25 * rows].x += 30.0;
    written(&mut host, &wanted, "move");
    if let DagNodeKind::Slider { value, .. } = &mut wanted.nodes[0].kind {
        *value = 4.0;
    }
    written(&mut host, &wanted, "slide");
    wanted.nodes.push(step(count, -600.0, -600.0));
    written(&mut host, &wanted, "insert");
    let gone = format!("n{}", 26 * rows + 1);
    wanted.nodes.retain(|node| node.id != gone);
    wanted.edges.retain(|edge| !edge.source.starts_with(&format!("{gone}@")) && !edge.target.starts_with(&format!("{gone}@")));
    written(&mut host, &wanted, "delete");
    wanted.edges.push(wire(count, &format!("n{}", 10 * rows + 3), &format!("n{}", 30 * rows + 5), "b"));
    written(&mut host, &wanted, "connect");
    assert_eq!(picture(&host), picture(&DagHost::from_host_snapshot_without_layout(wanted)));
}
