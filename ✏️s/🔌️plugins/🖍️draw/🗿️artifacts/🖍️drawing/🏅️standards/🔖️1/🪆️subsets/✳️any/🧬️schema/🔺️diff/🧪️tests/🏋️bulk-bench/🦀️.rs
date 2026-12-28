//! 🏋️ Many layers at once: one delta with 10 000 rows against 10 000 deltas of one row on one working copy.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_path_layer, identity::DrawingIdentity, PathSegment};

const LAYERS: usize = 10_000;
/// ⏭️ Single-row deltas timed when `DRAW_BENCH_FULL` is unset; the whole edit is extrapolated from them.
const SAMPLE: usize = 200;

fn identity(name: &str) -> DrawingIdentity {
    DrawingIdentity::admit(name.to_string().into()).expect("identity")
}

fn document() -> DrawingSnapshot {
    let mut document = DrawingSnapshot::default();
    for layer in 0..LAYERS {
        let segments = (0..20).map(|at| if at == 0 { PathSegment::Move { to: [0.0, layer as f64] } } else { PathSegment::Line { to: [at as f64, layer as f64] } }).collect();
        document.layers.push(create_drawing_path_layer(identity(&format!("l{layer}")), "layer", segments));
    }
    document
}

fn delta(layers: DrawingLayersDelta) -> DrawingDiff {
    DrawingDiff { layers: Some(layers), ..Default::default() }
}

fn patch(at: usize, patch: DrawingLayerPatch) -> DrawingLayerModification {
    DrawingLayerModification { id: format!("l{at}"), patch }
}

fn once(label: &str, document: &DrawingSnapshot, diff: &DrawingDiff) {
    let started = std::time::Instant::now();
    let inverse = protocol::ColdDiffAlgebra::inverse(diff, document);
    let next = protocol::apply_diff_cold(diff, document).expect("diff applies");
    println!("{label}, one operation: {:.1} ms (budget 100)", started.elapsed().as_secs_f64() * 1e3);
    drop((inverse, next));
}

fn each(label: &str, document: &DrawingSnapshot, rows: impl Iterator<Item = DrawingDiff>) {
    let taken = if std::env::var("DRAW_BENCH_FULL").is_ok() { LAYERS } else { SAMPLE };
    let mut working = document.clone();
    let started = std::time::Instant::now();
    for diff in rows.take(taken) {
        let inverse = protocol::ColdDiffAlgebra::inverse(&diff, &working);
        protocol::apply_diff_cold_into(&diff, &mut working).expect("diff applies");
        drop(inverse);
    }
    println!("{label}, {LAYERS} mutations: {:.1} ms from {taken} of them (budget 100)", started.elapsed().as_secs_f64() * 1e3 * LAYERS as f64 / taken as f64);
}

#[test]
#[ignore = "benchmark; run explicitly in release"]
fn bulk_bench() {
    let document = document();
    let base = document.layers.iter().next().expect("a layer");
    let moved = semio_s_artifact_draw_drawing_model::DrawingTransform { x: 5.0, ..layer_base(base).transform.clone() };
    let coloured = Some(DrawingFillPatch { value: Some(FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }) });
    let moving = || DrawingLayerPatch { transform: Some(moved.clone()), ..Default::default() };
    let colouring = || DrawingLayerPatch { fill: coloured.clone(), ..Default::default() };
    let removal = |at: usize, index: usize| DrawingLayerRemoval { id: format!("l{at}"), parent_id: None, index };

    once("delete", &document, &delta(DrawingLayersDelta { removed: (0..LAYERS).map(|at| removal(at, at)).collect(), ..Default::default() }));
    each("delete", &document, (0..LAYERS).map(|at| delta(DrawingLayersDelta { removed: vec![removal(at, 0)], ..Default::default() })));
    once("move", &document, &delta(DrawingLayersDelta { modified: (0..LAYERS).map(|at| patch(at, moving())).collect(), ..Default::default() }));
    each("move", &document, (0..LAYERS).map(|at| delta(DrawingLayersDelta { modified: vec![patch(at, moving())], ..Default::default() })));
    once("recolour", &document, &delta(DrawingLayersDelta { modified: (0..LAYERS).map(|at| patch(at, colouring())).collect(), ..Default::default() }));
    each("recolour", &document, (0..LAYERS).map(|at| delta(DrawingLayersDelta { modified: vec![patch(at, colouring())], ..Default::default() })));

    let row = |at: usize, to: usize, parent: Option<&str>| DrawingLayerRelocation { id: format!("l{at}"), from: DrawingLayerAddress { parent_id: None, index: at }, to: DrawingLayerAddress { parent_id: parent.map(str::to_string), index: to } };
    let tail = LAYERS - 1_000;
    once("reorder 1000", &document, &delta(DrawingLayersDelta { moved: (0..1_000).map(|at| row(tail + at, at, None)).collect(), ..Default::default() }));
    let group = DrawingLayerInsertion { parent_id: None, index: 0, layer: create_drawing_group_layer(identity("group"), "group") };
    once("regroup 1000", &document, &delta(DrawingLayersDelta { inserted: vec![group], moved: (0..1_000).map(|at| row(tail + at, at, Some("group"))).collect(), ..Default::default() }));
}
