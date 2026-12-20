use super::{PathSegment, SemioRgba, SvgRectangle};

#[test]
fn frames_the_transformed_stroked_rectangle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let decode = |row: &str| serde_json::from_value(fixture[row].clone()).unwrap();
    let color = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: fixture["strokeAlpha"].as_f64().unwrap() as f32 };
    let frame = SvgRectangle::frame(decode("rectangle"), serde_json::from_value(fixture["affine"].clone()).unwrap(), fixture["opacity"].as_f64().unwrap(), Some((color, 1.0))).unwrap();
    let expected = &fixture["expected"];
    assert_eq!([frame.canvas.width, frame.canvas.height], serde_json::from_value::<[f64; 2]>(expected["canvas"].clone()).unwrap());
    assert_eq!([frame.origin.x, frame.origin.y], serde_json::from_value::<[f64; 2]>(expected["translation"].clone()).unwrap());
    let corners: Vec<_> = frame.segments.iter().filter_map(|segment| match segment {
        PathSegment::MoveTo { to } | PathSegment::LineTo { to } => Some([to.x, to.y]),
        PathSegment::Close => None,
        _ => panic!("rectangle has an unexpected segment"),
    }).collect();
    assert_eq!(corners, serde_json::from_value::<Vec<[f64; 2]>>(expected["corners"].clone()).unwrap());
    assert!(matches!(frame.segments.last(), Some(PathSegment::Close)));
    assert_eq!(f64::from(frame.stroke.unwrap().0.a), expected["strokeAlpha"].as_f64().unwrap());
}
