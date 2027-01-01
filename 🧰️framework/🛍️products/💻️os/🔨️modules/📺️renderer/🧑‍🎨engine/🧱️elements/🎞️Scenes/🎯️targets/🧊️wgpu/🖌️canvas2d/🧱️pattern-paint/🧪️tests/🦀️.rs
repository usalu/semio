use super::*;

fn square(size: f64) -> [Trapezoid; 1] {
    [Trapezoid { top: 0.0, bottom: size, top_left: 0.0, top_right: size, bottom_left: 0.0, bottom_right: size }]
}

fn quads(paint: &str) -> Vec<([f32; 4], [f32; 4])> {
    let paint: CanvasFillJson = serde_json::from_str(paint).unwrap();
    let mut draw = semio_ui_draw_contract::DrawList::default();
    push_canvas_pattern(&mut draw, "tile", &square(10.0), Rect::new(0.0, 0.0, 100.0, 100.0), &paint, &Affine::IDENTITY, 1.0);
    draw.layers.iter().flat_map(|layer| layer.raster_instances.iter().map(|(_, instance)| (instance.uv_rect, instance.rect))).collect()
}

#[test]
fn a_pattern_is_one_quad_counting_its_repeats_however_fine_it_is() {
    assert_eq!(quads(r#"{"kind":"pattern","asset":"a","width":5,"height":5}"#)[0].0, [0.0, 0.0, 2.0, 2.0]);
    assert_eq!(quads(r#"{"kind":"pattern","asset":"a","width":5,"height":5,"transform":[1,0,0,1,1,1]}"#)[0].0, [0.0, 0.0, 3.0, 3.0]);
    let fine = quads(r#"{"kind":"pattern","asset":"a","width":0.05,"height":0.05}"#);
    assert_eq!((fine.len(), fine[0].0), (1, [0.0, 0.0, 200.0, 200.0]));
}

#[test]
fn a_degenerate_pattern_paints_nothing() {
    assert!(quads(r#"{"kind":"pattern","asset":"a","width":0,"height":5}"#).is_empty());
}

#[test]
fn a_conic_turn_starts_at_the_angle_and_runs_clockwise_on_screen() {
    let turn = |x, y, angle| super::super::scene_nodes_and_image_upload::canvas_conic_turn([x, y], [0.0, 0.0], angle);
    assert_eq!(turn(1.0, 0.0, 0.0), 0.0);
    assert_eq!(turn(0.0, 1.0, 0.0), 0.25);
    assert_eq!(turn(0.0, -1.0, 0.0), 0.75);
    assert_eq!(turn(0.0, 1.0, std::f64::consts::FRAC_PI_2), 0.0);
}

#[test]
fn pattern_opacity_multiplies_layer_opacity() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("opacity.json")).unwrap();
    for row in rows {
        let mut paint = row["pattern"].clone();
        paint["kind"] = "pattern".into();
        paint["width"] = 5.into();
        paint["height"] = 5.into();
        let paint: CanvasFillJson = serde_json::from_value(paint).unwrap();
        let mut draw = semio_ui_draw_contract::DrawList::default();
        push_canvas_pattern(&mut draw, "tile", &square(10.0), Rect::new(0.0, 0.0, 100.0, 100.0), &paint, &Affine::IDENTITY, 0.5);
        let alpha = draw.layers.iter().flat_map(|layer| layer.raster_instances.iter()).next().unwrap().1.color[3];
        assert!((alpha - row["expected"].as_f64().unwrap() as f32).abs() < 1e-6);
    }
}
