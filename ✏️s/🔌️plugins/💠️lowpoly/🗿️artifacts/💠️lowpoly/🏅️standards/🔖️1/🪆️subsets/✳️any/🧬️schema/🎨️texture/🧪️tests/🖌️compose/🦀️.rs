//! 🧪️ The compositor and the brush against the independent Pillow/NumPy oracle's cases (`🔣️.json`).

use super::*;

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect()
}

fn close(id: &str, held: &[u8], expected: &[u8], tolerance: u8) {
    assert_eq!(held.len(), expected.len(), "{id}");
    let worst = held.iter().zip(expected).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
    assert!(worst <= tolerance, "{id}: off by {worst}");
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

#[test]
fn blend_modes_match_the_oracle() {
    for case in fixture()["compose"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let side = case["side"].as_u64().unwrap() as usize;
        let held: Vec<(Vec<u8>, f32, PaintBlend)> = case["sheets"].as_array().unwrap().iter().map(|sheet| (bytes(&sheet["pixels"]), sheet["opacity"].as_f64().unwrap() as f32, PaintBlend::from_id(sheet["blend"].as_str().unwrap()))).collect();
        let sheets: Vec<PaintSheet<'_>> = held.iter().map(|(pixels, opacity, blend)| PaintSheet { pixels, opacity: *opacity, blend: *blend }).collect();
        let mut out = vec![0; side * side * 4];
        composite_paint_rect(&sheets, side, PaintRect { x: 0, y: 0, width: side, height: side }, &mut out);
        close(id, &out, &bytes(&case["expected"]), 2);
    }
}

#[test]
fn strokes_match_the_oracle() {
    for case in fixture()["strokes"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let side = case["side"].as_u64().unwrap() as usize;
        let brush = &case["brush"];
        let number = |key: &str| brush[key].as_f64().unwrap() as f32;
        let color = bytes(&brush["color"]);
        let points: Vec<[f32; 2]> = brush["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap() as f32, point[1].as_f64().unwrap() as f32]).collect();
        let mut pixels = bytes(&case["under"]).repeat(side * side);
        paint_brush_stroke(&mut pixels, side, &BrushStroke { color: [color[0], color[1], color[2]], radius: number("radius"), hardness: number("hardness"), opacity: number("opacity"), spacing: number("spacing"), square: brush["square"].as_bool().unwrap(), eraser: brush["eraser"].as_bool().unwrap(), points: &points, chart: None });
        close(id, &pixels, &bytes(&case["expected"]), 1);
    }
}

#[test]
fn a_tolerant_flood_stays_inside_its_mask() {
    let side = 4;
    let mut pixels = [10, 10, 10, 255].repeat(side * side);
    pixels[4..8].copy_from_slice(&[14, 10, 10, 255]);
    let mask: Vec<bool> = (0..side * side).map(|index| index % side < 2).collect();
    flood_paint_region(&mut pixels, side, (0, 0), [200, 0, 0, 255], 4, Some(&mask));
    let filled: Vec<bool> = pixels.chunks_exact(4).map(|pixel| pixel[0] == 200).collect();
    assert_eq!(filled, mask);
}

#[test]
fn islands_join_over_shared_uv_edges_only() {
    let square = |x: f32| [[[x, 0.0], [x + 0.25, 0.0], [x, 0.25]], [[x + 0.25, 0.0], [x + 0.25, 0.25], [x, 0.25]]];
    let triangles: Vec<[[f32; 2]; 3]> = square(0.0).into_iter().chain(square(0.5)).collect();
    assert_eq!(uv_island(&triangles, 1), vec![0, 1]);
    assert_eq!(uv_island(&triangles, 2), vec![2, 3]);
    assert_eq!(uv_triangle_at(&triangles, [0.6, 0.05]), Some(2));
    let mask = uv_mask(&triangles, &uv_island(&triangles, 0), 17, 0.0);
    let set: Vec<(usize, usize)> = (0..17 * 17).filter(|index| mask[*index]).map(|index| (index % 17, index / 17)).collect();
    assert_eq!(set.len(), 25, "the pixel centres of u, v in 0..=0.25 on a 17 pixel texture");
    assert!(set.iter().all(|(x, y)| *x <= 4 && *y >= 12));
}

#[test]
fn only_allowed_sides_are_textures() {
    assert!(validate_paint_pixels(&[]).is_ok());
    for side in LOWPOLY_PAINT_TEXTURE_SIZES.map(|side| side as usize) {
        assert_eq!(paint_side(side * side * 4), Some(side));
    }
    assert!(validate_paint_pixels(&[0; 256]).is_err());
    assert!(validate_paint_pixels(&vec![0; 512 * 512 * 4]).is_err());
}
