use dxf::entities::EntityType;

const EXPECTED: &str = include_str!("../../../../🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧫️fixtures/expected.dxf");

#[test]
fn an_independent_reader_sees_the_reviewed_drawing_export() {
    let drawing = dxf::Drawing::load(&mut EXPECTED.as_bytes()).expect("dxf-rs reads the reviewed file");
    let entities: Vec<_> = drawing.entities().map(|entity| &entity.specific).collect();
    let [EntityType::Solid(fill), EntityType::Polyline(triangle), EntityType::Polyline(arc), EntityType::Circle(circle), EntityType::Text(text)] = entities[..] else { panic!("{entities:?}") };
    assert_eq!((fill.first_corner.x, fill.first_corner.y, fill.third_corner.x, fill.third_corner.y), (10.0, 70.0, 40.0, 50.0));
    assert_eq!(drawing.entities().map(|entity| entity.common.color.index()).collect::<Vec<_>>()[..4], [Some(11), Some(254), Some(7), Some(7)]);
    assert_eq!((triangle.default_starting_width, triangle.default_ending_width), (2.0, 2.0));
    assert_eq!(triangle.flags & 1, 1);
    assert_eq!(triangle.vertices().map(|v| (v.location.x, v.location.y)).collect::<Vec<_>>(), [(10.0, 70.0), (40.0, 70.0), (40.0, 50.0)]);
    assert_eq!(arc.vertices().map(|v| (v.location.x, v.location.y, v.bulge)).collect::<Vec<_>>(), [(30.0, 30.0, -1.0), (50.0, 30.0, 0.0)]);
    assert_eq!((circle.center.x, circle.center.y, circle.radius), (70.0, 60.0, 8.0));
    assert_eq!((text.location.x, text.location.y, text.text_height, text.rotation), (20.0, 10.0, 10.0, 270.0));
    assert!(text.value == "Grü" || text.value == "Gr\\U+00FC", "{}", text.value);
}
