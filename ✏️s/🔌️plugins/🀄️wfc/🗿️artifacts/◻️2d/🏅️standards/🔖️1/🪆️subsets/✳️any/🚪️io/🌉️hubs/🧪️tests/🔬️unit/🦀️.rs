use super::*;
use pack::snapshot::ArtifactPack;

fn document() -> Wfc2dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let slots = fixture["slots"].as_array().unwrap().iter().map(|slot| Wfc2dSlot { id: slot["id"].as_str().unwrap().into(), x: number(&slot["x"]), y: number(&slot["y"]), width: number(&slot["width"]), height: number(&slot["height"]), pinned_tile_id: slot["pinned"].as_str().map(Into::into), allowed_tile_ids: Vec::new() }).collect();
    let segments = fixture["wedge"].as_array().unwrap().iter().enumerate().map(|(at, point)| {
        let to = [number(&point[0]), number(&point[1])];
        if at == 0 { Wfc2dPathSegment::Move(Wfc2dSegmentTo { to }) } else { Wfc2dPathSegment::Line(Wfc2dSegmentTo { to }) }
    }).chain([Wfc2dPathSegment::Close]).collect();
    let path = Wfc2dVectorPath { segments, fill: Some(Wfc2dColor { r: 10, g: 128, b: 255, a: 255 }), stroke: Some(Wfc2dColor { r: 0, g: 0, b: 0, a: 128 }), stroke_width: 0.125 };
    let tiles = vec![Wfc2dTile { id: "wedge".into(), label: None, weight: 1.0, media: Wfc2dTileMedia::Vector(Wfc2dVectorMedia { paths: vec![path] }) }];
    Wfc2dSnapshot { slots, tiles, ..Default::default() }
}

#[test]
fn slots_and_pinned_vectors_round_trip_through_the_drawing() {
    let source = document();
    let exported = drawing_of(&source);
    assert!(!exported.diagnostics.is_empty());
    let drawing = SemioDrawingSnapshot::decode_pack(&exported.value.encode_pack()).unwrap();
    let imported = slots_of(&drawing).unwrap().value;
    assert_eq!(imported, source);
}

#[test]
fn an_independent_svg_reader_sees_the_exported_geometry() {
    let drawing = drawing_of(&document()).value;
    let bytes = semio_s_artifact_stdio_semio_drawing_export::encode_drawing(&drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Svg).unwrap();
    let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).unwrap();
    let mut boxes = Vec::new();
    let mut stack = vec![tree.root()];
    while let Some(group) = stack.pop() {
        for node in group.children() {
            match node {
                usvg::Node::Group(group) => stack.push(group),
                usvg::Node::Path(_) => {
                    let area = node.abs_bounding_box();
                    boxes.push([area.left(), area.top(), area.right(), area.bottom()]);
                }
                _ => {}
            }
        }
    }
    for expected in [[1.0, 2.0, 5.0, 4.0], [6.0, 5.0, 7.0, 8.0]] {
        assert!(boxes.iter().any(|area| area.iter().zip(expected).all(|(a, b)| (a - b as f32).abs() < 1e-3)), "{boxes:?}");
    }
}

#[test]
fn text_is_exact_and_four_rows_are_registered() {
    let source = document();
    let IoPayload::Text(text) = serialize_dsl_txt(&source).unwrap().value else { panic!("text expected") };
    assert_eq!(deserialize_dsl_txt::<Wfc2dSnapshot>(&IoPayload::Text(text)).unwrap().value, source);
    assert!(slots_of(&SemioDrawingSnapshot::default()).is_err());
    assert_eq!(entries().len(), 4);
}

fn texts(data: &str) -> (String, String, String) {
    let value: serde_json::Value = serde_json::from_str(data).expect("notice data");
    let field = |value: &serde_json::Value| value.as_str().expect("text").to_string();
    (field(&value["0"]["code"]), field(&value["0"]["text"]["en"]), field(&value["0"]["text"]["de"]))
}

/// 🚫️ What a drawing loses or refuses is data with its code and both texts, never two languages in one string.
#[test]
fn drawing_losses_and_refusals_keep_their_languages_apart() {
    let mut restricted = document();
    restricted.slots[0].allowed_tile_ids = vec!["wedge".into()];
    let diagnostics: Vec<_> = drawing_of(&restricted).diagnostics.into_iter().chain(slots_of(&drawing_of(&restricted).value).unwrap().diagnostics).collect();
    assert!(diagnostics.len() >= 3);
    for diagnostic in &diagnostics {
        let (code, en, de) = texts(&diagnostic.message);
        assert_eq!(code, diagnostic.code.0);
        assert_ne!(en, de, "{code}");
        assert!(!en.contains(" / ") && !de.contains(" / "), "{code}");
    }
    let blank = slots_of(&SemioDrawingSnapshot::default()).err().expect("a blank drawing is refused");
    let message = format!("{blank:?}");
    assert!(message.contains("wfc2d.import.drawing-blank"), "{message}");
}
