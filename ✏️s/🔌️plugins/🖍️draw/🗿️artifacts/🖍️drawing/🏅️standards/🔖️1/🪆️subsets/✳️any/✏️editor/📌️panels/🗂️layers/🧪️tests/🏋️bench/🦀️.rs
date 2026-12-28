//! 🏋️ Time of one layer panel pass over a large drawing: the root rows and a search.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, identity::DrawingIdentity};

#[test]
#[ignore = "benchmark; run explicitly in release"]
fn panel_bench() {
    let labels = &DrawingPlayLabels::NATIVE_EN;
    for layers in [1_000usize, 10_000, 16_384] {
        let mut document = DrawingSnapshot::default();
        for at in 0..layers {
            document.layers.push(create_drawing_shape_layer_rect(DrawingIdentity::admit(format!("l{at}").into()).expect("identity"), "layer"));
        }
        let started = std::time::Instant::now();
        let rows = layers_rows(&document).len();
        let rows_time = started.elapsed();
        let started = std::time::Instant::now();
        let kept = matching_layers(&document, labels, "no such layer").map_or(0, |kept| kept.len());
        println!("layers={layers}: {rows} rows in {:.3} ms, search kept {kept} in {:.3} ms (budget 100 ms per edit)", rows_time.as_secs_f64() * 1e3, started.elapsed().as_secs_f64() * 1e3);
    }
}
