//! 🏋️ Time and requested bytes of publishing one move and one colour change: decide nothing, invert and apply a ready diff.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_path_layer, identity::DrawingIdentity, DrawingImageAsset, PathSegment};
use std::cell::Cell;

thread_local! { static REQUESTED: Cell<Option<usize>> = const { Cell::new(None) }; }
fn requested(layout: std::alloc::Layout) { let _ = REQUESTED.try_with(|bytes| bytes.set(bytes.get().map(|sum| sum + layout.size()))); }
fn released(_: *mut u8, _: std::alloc::Layout) {}

fn document(layers: usize, image: u32) -> DrawingSnapshot {
    let mut document = DrawingSnapshot::default();
    for layer in 0..layers {
        let segments = (0..20).map(|at| if at == 0 { PathSegment::Move { to: [0.0, layer as f64] } } else { PathSegment::Line { to: [at as f64, layer as f64] } }).collect();
        document.layers.push(create_drawing_path_layer(DrawingIdentity::admit(format!("l{layer}").into()).expect("identity"), "layer", segments));
    }
    if image > 0 {
        let samples = (0..image * image).map(|at| [at as u8, 0, 0, 255]).collect();
        document.assets.insert("bitmap".to_string().into(), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(image,image,samples).unwrap());
    }
    document
}

fn measure(label: &str, document: &DrawingSnapshot, diff: &DrawingDiff) {
    REQUESTED.with(|bytes| bytes.set(Some(0)));
    let started = std::time::Instant::now();
    let inverse = protocol::ColdDiffAlgebra::inverse(diff, document);
    let next = protocol::apply_diff_cold(diff, document).expect("diff applies");
    let elapsed = started.elapsed();
    let bytes = REQUESTED.with(|bytes| bytes.replace(None)).expect("measured");
    println!("{label}: {:.3} ms, {bytes} bytes requested", elapsed.as_secs_f64() * 1e3);
    drop((inverse, next));
}

#[test]
#[ignore = "benchmark; run explicitly in release"]
fn copy_bench() {
    semio_framework_value_testing_allocator::install_allocation_tap(requested, released);
    for (layers, image) in [(1_000usize, 0u32), (10_000, 0), (50_000, 0), (1, 4_096)] {
        let document = document(layers, image);
        let first = "l0".to_string();
        let moved = semio_s_artifact_draw_drawing_model::DrawingTransform { x: 5.0, ..layer_base(document.layers.iter().next().expect("a layer")).transform.clone() };
        measure(&format!("layers={layers} image={image} move"), &document, &diff_set_layer_transform(&first, &moved));
        measure(&format!("layers={layers} image={image} colour"), &document, &diff_set_fill(&first, &Some(FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] })));
    }
}
