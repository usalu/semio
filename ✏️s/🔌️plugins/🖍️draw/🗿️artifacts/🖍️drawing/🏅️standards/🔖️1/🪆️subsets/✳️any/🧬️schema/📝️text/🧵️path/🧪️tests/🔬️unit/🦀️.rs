use super::*;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
fn pair(value: &serde_json::Value) -> [f64; 2] { [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()] }
fn measured(vertices: &[([f64; 2], bool)]) -> Vec<[f64; 5]> { vertices.iter().fold(Vec::new(), |mut line, &(point, jump)| { let vertex = measure_vertex(&line, point, jump, [0.0, 0.0]); line.push(vertex); line }) }
fn close(law: &serde_json::Value, actual: [f64; 2], expected: [f64; 2]) { let tolerance = law["tolerance"].as_f64().unwrap(); assert!((actual[0] - expected[0]).abs() < tolerance && (actual[1] - expected[1]).abs() < tolerance, "{actual:?} {expected:?}"); }

#[test]
fn text_path_points_and_glyph_placements_match_the_fixture() {
    let law = law();
    let line = measured(&law["line"].as_array().unwrap().iter().map(|point| (pair(point), false)).collect::<Vec<_>>());
    for row in law["points"].as_array().unwrap() {
        let (point, tangent) = point_at(&line, row["at"].as_f64().unwrap()).unwrap();
        close(&law, point, pair(&row["point"]));
        close(&law, tangent, pair(&row["tangent"]));
    }
    for at in law["outside"].as_array().unwrap() { assert!(point_at(&line, at.as_f64().unwrap()).is_none()); }
    let glyph = &law["glyph"];
    for row in law["placements"].as_array().unwrap() {
        let path = DrawingTextPath { layer_id: "path".into(), start_offset: row["startOffset"].as_f64().unwrap(), side: DrawingTextPathSide::parse(row["side"].as_str().unwrap()).unwrap() };
        let placement = GlyphPlacement::on(&line, &path, pair(&glyph["textOrigin"]), glyph["x"].as_f64().unwrap(), glyph["advance"].as_f64().unwrap());
        match placement { Some(placement) => close(&law, placement.apply(pair(&glyph["probe"])), pair(&row["probe"])), None => assert!(row["probe"].is_null(), "{}", row["name"]) }
    }
    let jump = &law["jump"];
    let jumped = measured(&jump["vertices"].as_array().unwrap().iter().map(|vertex| (pair(vertex), vertex[2].as_bool().unwrap())).collect::<Vec<_>>());
    assert_eq!(jumped.iter().map(|vertex| vertex[2]).collect::<Vec<_>>(), jump["lengths"].as_array().unwrap().iter().map(|length| length.as_f64().unwrap()).collect::<Vec<_>>());
    close(&law, point_at(&jumped, jump["at"].as_f64().unwrap()).unwrap().0, pair(&jump["point"]));
}
