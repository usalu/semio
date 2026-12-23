//! 🧵️ The seam-aware brush against the independent oracle (`🔣️.json`, `paint-seam-oracle.py`): coverage from the true 3D
//! distance on a flat surface unwrapped into two islands, plus a third island near in the texture but far in space.

use super::*;

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

fn uv(value: &serde_json::Value, at: usize) -> [f32; 2] {
    [number(&value[at]) as f32, number(&value[at + 1]) as f32]
}

#[test]
fn surface_dabs_cross_seams_and_never_leak() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let side = fixture["side"].as_u64().unwrap() as usize;
    let faces: Vec<Vec<(u32, [f32; 2])>> = fixture["faces"].as_array().unwrap().iter().map(|face| face.as_array().unwrap().iter().map(|corner| (corner[0].as_u64().unwrap() as u32, uv(corner, 1))).collect()).collect();
    let chart = UvChart::new(side, &faces);
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let points: Vec<[f32; 2]> = case["points"].as_array().unwrap().iter().map(|point| uv(point, 0)).collect();
        let stroke = BrushStroke { color: [0; 3], radius: number(&case["radius"]) as f32, hardness: number(&case["hardness"]) as f32, opacity: 1.0, spacing: number(&case["spacing"]) as f32, square: false, eraser: false, points: &points, chart: Some(&chart) };
        let mut coverage = vec![0.0; side * side];
        cover_stroke(&mut coverage, side, &stroke).expect("the stroke covers texels");
        let mut expected = vec![0.0; side * side];
        for texel in case["coverage"].as_array().unwrap() {
            expected[number(&texel[1]) as usize * side + number(&texel[0]) as usize] = number(&texel[2]);
        }
        let wrong: Vec<(usize, usize, f64, f64)> = (0..side * side).filter(|&at| (coverage[at] - expected[at]).abs() > 1e-4).map(|at| (at % side, at / side, coverage[at], expected[at])).collect();
        assert!(wrong.is_empty(), "{name}: {} texels differ, first {:?}", wrong.len(), &wrong[..wrong.len().min(6)]);
    }
}

#[test]
fn a_square_brush_covers_exactly_the_texel_under_the_pointer() {
    let side = 16;
    for (u, v) in [(0.0_f32, 1.0_f32), (0.49, 0.51), (0.51, 0.49), (0.999, 0.001), (0.3, 0.7)] {
        let points = [[u, v]];
        let stroke = BrushStroke { color: [0; 3], radius: 0.5, hardness: 1.0, opacity: 1.0, spacing: 1.0, square: true, eraser: false, points: &points, chart: None };
        let mut coverage = vec![0.0; side * side];
        cover_stroke(&mut coverage, side, &stroke).unwrap();
        let set: Vec<usize> = (0..side * side).filter(|&at| coverage[at] > 0.0).collect();
        assert_eq!(set, vec![((1.0 - v) * side as f32) as usize * side + (u * side as f32) as usize], "{u} {v}");
    }
}
