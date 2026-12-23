//! 🧪️ A clone or heal stroke without a source is refused with its notice; with a source, or for the other tools, it is not.
use super::*;

fn stroke(kind: &str, offset_x: f64) -> RetouchStroke {
    RetouchStroke { layer_id: "a".into(), kind: kind.into(), offset_x, offset_y: 0.0, range: "midtones".into(), xs: vec![1.0, 2.0], ys: vec![1.0, 1.0] }
}

#[test]
fn a_clone_or_heal_stroke_without_a_source_says_so() {
    let config = RasterConfig::default();
    for kind in ["clone", "heal"] {
        assert_eq!(retouch_leaf(&stroke(kind, 0.0), &config, None).err(), Some("raster.paint.no-source"));
        assert!(retouch_leaf(&stroke(kind, 3.0), &config, None).is_ok());
    }
    assert!(retouch_leaf(&stroke("smudge", 0.0), &config, None).is_ok());
}
