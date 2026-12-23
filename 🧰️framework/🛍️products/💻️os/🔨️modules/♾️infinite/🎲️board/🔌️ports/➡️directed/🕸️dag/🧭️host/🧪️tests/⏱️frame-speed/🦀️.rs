//! ⏱️ Frame speed probe of the DAG host: load, paint and label publication for 200, 2,000 and 10,000 nodes at every level. Runs only when `SEMIO_CANVAS_BENCH_REPORT` names the report file.

use semio_framework_canvas::Scene;
use semio_os_infinite_board_dag_host::DagHost;
use semio_os_infinite_directed_presentation::*;
use std::fmt::Write as _;
use std::time::Instant;

const ZOOMS: [(&str, f64); 6] = [("minimap", 0.2), ("overview", 0.5), ("compact", 0.7), ("normal", 1.0), ("detail", 2.0), ("micro", 3.0)];
const COLUMN_STEP: f64 = 260.0;
const ROW_STEP: f64 = 140.0;

/// 🕸️ A grid of two-input, one-output nodes wired column to column.
fn grid_snapshot(count: usize, wires: usize) -> DagHostSnapshot {
    let rows = ((count as f64).sqrt().ceil() as usize).max(1);
    let nodes = (0..count)
        .map(|index| DagNodeSpec {
            id: format!("n{index}"),
            name: format!("Operator{index}"),
            abbreviation: "Op".into(),
            icon: "emoji:🔀️".into(),
            x: (index / rows) as f64 * COLUMN_STEP,
            y: (index % rows) as f64 * ROW_STEP,
            width: 120.0,
            height: 58.0,
            kind: DagNodeKind::Computation { inputs: vec![IoPortSpec::named("A", "Aaa", "a", "First"), IoPortSpec::named("B", "Bbb", "b", "Second")], outputs: vec![IoPortSpec::named("S", "Sum", "sum", "Summe")], variadic_inputs: false, variadic_outputs: false },
            ..Default::default()
        })
        .collect();
    let edges = (0..wires)
        .filter_map(|index| {
            let target = rows + index / 2;
            let source = (index / 2 + index % 2 * 3) % count;
            (target < count && source / rows < target / rows).then(|| DagHostSnapshotEdge { id: format!("e{index}"), source: format!("n{source}@sum"), target: format!("n{target}@{}", if index % 2 == 0 { "a" } else { "b" }), ..Default::default() })
        })
        .collect();
    DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges }
}

#[test]
fn canvas_frame_speed_probe() {
    let Ok(report) = std::env::var("SEMIO_CANVAS_BENCH_REPORT") else {
        return;
    };
    let mut out = String::from("nodes\twires\tload_ms\tlevel\tzoom\tpaint_ms\tlabels_ms\tlabel_bytes\n");
    for (count, wires) in [(200, 400), (2_000, 4_000), (10_000, 10_000)] {
        let snapshot = grid_snapshot(count, wires);
        let wired = snapshot.edges.len();
        let rows = ((count as f64).sqrt().ceil() as usize).max(1);
        let started = Instant::now();
        let mut host = DagHost::from_host_snapshot_without_layout(snapshot);
        let load_ms = started.elapsed().as_secs_f64() * 1000.0;
        host.viewport.set_viewport(1600, 1000, 1.0);
        for (level, zoom) in ZOOMS {
            let center = (rows as f64 * COLUMN_STEP * 0.5, rows as f64 * ROW_STEP * 0.5);
            host.graph.set_camera(center.0, center.1, zoom);
            let (mut paint_ms, mut labels_ms, mut bytes) = (f64::INFINITY, f64::INFINITY, 0);
            for frame in 0..4 {
                host.graph.set_camera(center.0 + f64::from(frame), center.1, zoom);
                let started = Instant::now();
                let mut scene = Scene::new();
                host.paint_scene(&mut scene, 1600, 1000, 1.0);
                paint_ms = paint_ms.min(started.elapsed().as_secs_f64() * 1000.0);
                let started = Instant::now();
                bytes = host.label_overlay_paint_state_json().expect("labels").len();
                labels_ms = labels_ms.min(started.elapsed().as_secs_f64() * 1000.0);
            }
            writeln!(out, "{count}\t{wired}\t{load_ms:.1}\t{level}\t{zoom}\t{paint_ms:.3}\t{labels_ms:.3}\t{bytes}").expect("row");
            std::fs::write(&report, &out).expect("report");
        }
    }
}
