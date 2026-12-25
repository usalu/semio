use super::*;
use crate::inferences::{bitmap_blend, bitmap_color_shares};
use crate::schema::snapshot::{BitmapColor, BitmapPinnedPixel, BitmapRestrictedPixel};

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().unwrap() as u32
}

#[test]
fn propagated_candidates_shares_and_blends_match_the_reference_solver() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🌊️candidates/🔣️.json")).expect("candidate vectors");
    for case in fixture["cases"].as_array().unwrap() {
        let mut snapshot = BitmapSnapshot::reference_scene();
        snapshot.input.width = number(&fixture["sample"]["width"]);
        snapshot.input.height = number(&fixture["sample"]["height"]);
        snapshot.input.pixels = fixture["sample"]["indices"].as_array().unwrap().iter().map(|index| number(index) as u8).collect();
        snapshot.input.palette = fixture["palette"].as_array().unwrap().iter().map(|color| BitmapColor { r: number(&color[0]), g: number(&color[1]), b: number(&color[2]), a: number(&color[3]) }).collect();
        snapshot.output.width = number(&fixture["output"]["width"]);
        snapshot.output.height = number(&fixture["output"]["height"]);
        snapshot.output.periodic = false;
        snapshot.model.pattern_size = number(&fixture["patternSize"]);
        snapshot.model.symmetry = 1;
        snapshot.model.periodic_input = true;
        snapshot.pinned = case["pinned"].as_array().unwrap().iter().map(|row| BitmapPinnedPixel { x: number(&row[0]), y: number(&row[1]), color: number(&row[2]) }).collect();
        snapshot.restricted = case["restricted"].as_array().unwrap().iter().map(|row| BitmapRestrictedPixel { x: number(&row[0]), y: number(&row[1]), color: number(&row[2]) }).collect();
        let assigned: Option<Vec<Option<u32>>> = case["assigned"].as_array().map(|cells| cells.iter().map(|cell| cell.as_u64().map(|color| color as u32)).collect());
        let found = bitmap_propagation(&snapshot, assigned.as_deref()).expect("the sample is learnable");
        let contradiction = case["contradiction"].as_bool().unwrap();
        assert_eq!(found.contradiction.is_some(), contradiction, "{}", case["id"]);
        if contradiction {
            continue;
        }
        for (cell, (domain, expected)) in found.domains.iter().zip(case["pixels"].as_array().unwrap()).enumerate() {
            let shares = bitmap_color_shares(&found.model, &found.decoder, domain);
            let rows = expected["colors"].as_array().unwrap();
            assert_eq!(shares.len(), rows.len(), "{} pixel {cell}", case["id"]);
            for (share, row) in shares.iter().zip(rows) {
                assert_eq!((share.color, share.patterns), (number(&row[0]), number(&row[2])), "{} pixel {cell}", case["id"]);
                assert!((share.share - row[1].as_f64().unwrap()).abs() < 1e-6, "{} pixel {cell}", case["id"]);
            }
            let blend: Vec<u32> = bitmap_blend(&snapshot.input.palette, &shares).iter().map(|channel| u32::from(*channel)).collect();
            assert_eq!(blend, expected["blend"].as_array().unwrap().iter().map(number).collect::<Vec<_>>(), "{} pixel {cell}", case["id"]);
        }
    }
}

#[test]
fn pins_that_no_colouring_satisfies_are_reported_as_a_contradiction_at_an_emptied_pixel() {
    let mut snapshot = crate::examples::flowers_24::snapshot();
    let ground = u32::from(crate::examples::flowers_24::GROUND);
    snapshot.pinned = (2..8).flat_map(|x| (6..11).map(move |y| BitmapPinnedPixel { x, y, color: ground })).collect();
    let found = bitmap_propagation(&snapshot, None).expect("the sample is learnable");
    assert!(found.contradiction.is_some(), "ground in mid air has no colouring");
}
