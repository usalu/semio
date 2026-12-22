use super::*;

#[derive(serde::Deserialize)]
struct Fixture {
    legible: Vec<Case>,
    #[serde(rename = "customSurfaces")]
    custom_surfaces: Vec<[u8; 3]>,
}

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    ink: [u8; 3],
    surface: [u8; 3],
    expected: [u8; 3],
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🖋️ink/🔣️.json")).expect("the ink corpus")
}

#[test]
fn inks_resolve_like_the_shared_corpus() {
    for case in fixture().legible {
        assert_eq!(legible_ink(case.ink, case.surface), case.expected, "{}", case.name);
    }
}

#[test]
fn every_ink_reaches_the_floor_on_every_surface() {
    for surface in fixture().custom_surfaces {
        for ink in [[0, 0, 0], [255, 255, 255], surface, [255, 52, 79]] {
            assert!(contrast_ratio(legible_ink(ink, surface), surface) >= CONTRAST_FLOOR, "{ink:?} on {surface:?}");
        }
    }
}
