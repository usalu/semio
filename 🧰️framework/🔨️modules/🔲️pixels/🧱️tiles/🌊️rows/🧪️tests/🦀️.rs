//! 🧪️ The row encoding fixture: roots and previews made by independent tools.
use super::*;
use serde_json::Value;
use std::collections::BTreeMap;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("number")).expect("u32")
}

fn stored(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let alpha = if (x / 64 + y / 64) % 5 == 4 { (x + y) as u8 } else { 255 };
            pixels.extend_from_slice(&[x as u8, y as u8, ((x >> 8) * 64 + (y >> 8) * 16) as u8, alpha]);
        }
    }
    pixels
}

#[test]
fn rows_reach_the_tree_and_preview_of_the_upright_picture() {
    for row in fixture()["cases"].as_array().expect("cases") {
        let (width, height) = (number(&row["width"]), number(&row["height"]));
        let pixels = stored(width, height);
        let mut blobs: BTreeMap<[u8; 32], Vec<u8>> = BTreeMap::new();
        let mut job = RowEncodeJob::new(width, height, number(&row["orientation"]) as u8, number(&row["previewSide"])).expect("job");
        let mut rows = pixels.chunks_exact(width as usize * 4);
        while job.result().is_none() {
            while job.wants_row() {
                let Some(next) = rows.next() else { break };
                job.accept(next).expect("row");
            }
            job.step(&mut blobs, 1);
        }
        let result = job.result().expect("result");
        let root: String = result.root.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!((result.width, result.height), (number(&row["upright"]["width"]), number(&row["upright"]["height"])), "{}", row["name"]);
        assert_eq!(root, row["upright"]["root"].as_str().expect("root"), "{}", row["name"]);
        assert_eq!(job.progress().completed, job.progress().total);
        let preview = job.preview();
        let expected: Vec<u8> = row["preview"]["pixels"].as_array().expect("pixels").iter().map(|value| number(value) as u8).collect();
        assert_eq!((preview.width, preview.height, preview.pixels), (number(&row["preview"]["width"]), number(&row["preview"]["height"]), expected), "{}", row["name"]);
    }
}

#[test]
fn a_row_is_refused_while_a_band_waits() {
    let mut job = RowEncodeJob::new(4, 200, 1, 4).expect("job");
    assert_eq!(job.accept(&[0; 15]), Err(TileError::Samples));
    for _ in 0..TILE_SIDE {
        job.accept(&[0; 16]).expect("row");
    }
    assert!(!job.wants_row());
    assert_eq!(job.accept(&[0; 16]), Err(TileError::Samples));
    assert!(RowEncodeJob::new(4, 4, 9, 4).is_err());
}
