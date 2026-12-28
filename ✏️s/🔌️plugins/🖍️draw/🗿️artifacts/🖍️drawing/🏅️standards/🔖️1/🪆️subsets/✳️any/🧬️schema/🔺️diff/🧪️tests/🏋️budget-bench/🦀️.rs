//! 🏋️ Edit budgets at large sizes: one layer moved, and placing a whole selection, which the canvas does on a pointer press.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_path_layer, identity::DrawingIdentity, PathSegment};

#[test]
#[ignore = "benchmark; run explicitly in release"]
fn budget_bench() {
    for layers in [1_000usize, 10_000, 16_384] {
        let mut document = DrawingSnapshot::default();
        for layer in 0..layers {
            let segments = (0..20).map(|at| if at == 0 { PathSegment::Move { to: [0.0, layer as f64] } } else { PathSegment::Line { to: [at as f64, layer as f64] } }).collect();
            document.layers.push(create_drawing_path_layer(DrawingIdentity::admit(format!("l{layer}").into()).expect("identity"), "layer", segments));
        }
        let moved = semio_s_artifact_draw_drawing_model::DrawingTransform { x: 5.0, ..layer_base(document.layers.iter().next().expect("a layer")).transform.clone() };
        let diff = diff_set_layer_transform(&format!("l{}", layers - 1), &moved);
        let started = std::time::Instant::now();
        let next = protocol::apply_diff_cold(&diff, &document).expect("diff applies");
        let edit = started.elapsed();
        let ids: Vec<String> = (0..layers.min(256)).map(|at| format!("l{at}")).collect();
        let started = std::time::Instant::now();
        let placed = semio_s_artifact_draw_drawing_geometry::drawing_placed_layers(&next, &ids).len();
        println!("layers={layers}: apply one move {:.3} ms (budget 100), place {placed} selected {:.3} ms (budget 16)", edit.as_secs_f64() * 1e3, started.elapsed().as_secs_f64() * 1e3);
    }
}
