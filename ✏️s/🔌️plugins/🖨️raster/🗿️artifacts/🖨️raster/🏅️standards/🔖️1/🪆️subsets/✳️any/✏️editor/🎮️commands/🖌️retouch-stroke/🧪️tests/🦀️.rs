//! 🧪️ A clone or heal stroke without a source is refused with its notice; with a source, or for the other tools, it is not.
use super::*;

fn stroke(kind: &str, offset_x: f64) -> RetouchStroke {
    RetouchStroke { layer_id: "a".into(), kind: kind.into(), offset_x, offset_y: 0.0, range: "midtones".into(), xs: vec![1.0, 2.0], ys: vec![1.0, 1.0], path: Vec::new(), press: None }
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

#[test]
fn a_paged_path_is_the_same_stroke_as_its_columns_for_every_brush() {
    let columns: Vec<[f64; 2]> = (0..2048).map(|step| [f64::from(step % 97) * 3.25, f64::from(step % 89) * 2.5]).collect();
    let sixteenths: Vec<[i32; 2]> = columns.iter().map(|[x, y]| [(x * 16.0) as i32, (y * 16.0) as i32]).collect();
    for kind in ["clone", "heal", "smudge", "dodge", "burn"] {
        let offset = if matches!(kind, "clone" | "heal") { 4.0 } else { 0.0 };
        let mut direct = stroke(kind, offset);
        direct.xs = columns.iter().map(|point| point[0]).collect();
        direct.ys = columns.iter().map(|point| point[1]).collect();
        let mut paged = stroke(kind, offset);
        paged.xs.clear();
        paged.ys.clear();
        paged.path = semio_framework_pixels_adjust::encode_path(&sixteenths);
        assert!(paged.path.len() > 1, "{kind}: the path spans several pages");
        let config = RasterConfig { paint_target: "pixels".into(), ..RasterConfig::default() };
        assert_eq!(retouch_leaf(&paged, &config, None).unwrap(), retouch_leaf(&direct, &config, None).unwrap(), "{kind}");
    }
}
