//! 🧫️ The native twin follows the language-neutral law: the faces of each row are those the bundled family ships.
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;

#[test]
fn bundled_families_ship_exactly_the_faces_of_the_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for family in law["families"].as_array().unwrap() {
        let name = DrawingFontFamily::parse(family["family"].as_str().unwrap()).unwrap();
        let faces = family["faces"].as_array().unwrap();
        for weight in [400u16, 700] {
            for italic in [false, true] {
                let shipped = faces.iter().any(|face| face["weight"] == weight && face["italic"] == italic);
                assert_eq!(name.has_face(weight, italic), shipped, "{} {weight} {italic}", name.as_str());
                if shipped { assert_eq!(DrawingFontFamily::from_catalog_family(name.face(weight, italic)), Ok(name)); }
            }
        }
    }
}
