//! 🧪️ The shared thumbnail fixture, and the cache's reuse, eviction and budget.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn pixels(case: &serde_json::Value) -> Vec<u8> {
    let palette = case["colors"].as_array().expect("colors");
    case["rows"].as_array().expect("rows").iter().flat_map(|row| row.as_str().expect("row").chars()).flat_map(|letter| {
        let color = &palette[letter.to_digit(36).expect("color digit") as usize];
        (0..4).map(move |channel| color[channel].as_u64().expect("channel") as u8)
    }).collect()
}

#[test]
fn every_case_renders_the_shared_url_and_reads_back() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let width = case["rows"][0].as_str().expect("row").len();
        let height = case["rows"].as_array().expect("rows").len();
        let rgba = pixels(case);
        let url = render(&rgba, width, height).expect("thumbnail");
        assert_eq!(url, case["url"].as_str().expect("url"), "{}", case["name"]);
        assert!(url.len() <= 512, "{}", case["name"]);
        let cells = sample(&rgba, width, height).expect("cells");
        if case["exact"].as_bool().expect("exact") {
            assert_eq!(decode(&url), Some(cells), "{}", case["name"]);
        }
    }
    assert_eq!(render(&[0; 3], 1, 1), None);
    assert_eq!(render(&[], 0, 4), None);
    assert_eq!(decode("data:image/png;base64,QUJD"), None);
}

#[test]
fn the_cache_reuses_evicts_and_respects_the_budget() {
    let mut cache = Cache::new(2);
    let mut budget = 3;
    let mut made = 0;
    let mut get = |cache: &mut Cache, budget: &mut usize, key: &str| cache.resolve(key, budget, || {
        made += 1;
        Some(key.to_uppercase())
    });
    assert_eq!(get(&mut cache, &mut budget, "a").as_deref(), Some("A"));
    assert_eq!(get(&mut cache, &mut budget, "a").as_deref(), Some("A"));
    assert_eq!(get(&mut cache, &mut budget, "b").as_deref(), Some("B"));
    assert_eq!(get(&mut cache, &mut budget, "c").as_deref(), Some("C"));
    assert_eq!(budget, 0);
    assert_eq!(get(&mut cache, &mut budget, "a"), None);
    assert_eq!(get(&mut cache, &mut budget, "b").as_deref(), Some("B"));
    assert_eq!(made, 3);
}

#[test]
fn many_color_palette_preserves_visible_and_transparent_cells() {
    let input = fixture();
    let law = &input["occupancy"];
    let visible = law["visibleCells"].as_u64().unwrap() as usize;
    let alpha = law["alpha"].as_u64().unwrap() as u8;
    let scales = law["multipliers"].as_array().unwrap();
    let background = std::array::from_fn(|i| law["background"][i].as_u64().unwrap() as u8);
    let mut cells = [background; SIDE * SIDE];
    for (i, cell) in cells.iter_mut().take(visible).enumerate() {
        *cell = [i as u8 * scales[0].as_u64().unwrap() as u8, i as u8 * scales[1].as_u64().unwrap() as u8, i as u8 * scales[2].as_u64().unwrap() as u8, alpha];
    }
    let decoded = decode(&data_url(&cells)).unwrap();
    assert!(decoded.iter().zip(cells).all(|(actual, expected)| (actual[3] != 0) == (expected[3] != 0)));
}


#[test]
fn progressive_work_keeps_its_borrow_and_publishes_only_complete_cells() {
    let input = fixture();
    let law = &input["progressive"];
    let width = law["width"].as_u64().unwrap() as usize;
    let height = law["height"].as_u64().unwrap() as usize;
    let pixel = law["pixel"].as_array().unwrap();
    let expected = law["expectedCell"].as_array().unwrap();
    let mut image = vec![0; width * height * 4];
    let at = (pixel[1].as_u64().unwrap() as usize * width + pixel[0].as_u64().unwrap() as usize) * 4;
    for i in 0..4 { image[at + i] = pixel[i + 2].as_u64().unwrap() as u8; }
    for budget in law["budgets"].as_array().unwrap() {
        let budget = budget.as_u64().unwrap() as usize;
        let mut work = SparseThumbnailWork::new(image.as_slice(), width, height).unwrap();
        assert!(!work.is_complete());
        assert_eq!(work.advance(0), 0);
        while !work.is_complete() {
            let spent = work.advance(budget);
            assert!(spent > 0 && spent <= budget && spent <= law["maxWork"].as_u64().unwrap() as usize);
        }
        let target = expected[1].as_u64().unwrap() as usize * SIDE + expected[0].as_u64().unwrap() as usize;
        let captured = law["ownerEpochs"]["captured"].as_u64().unwrap();
        let replacement = law["ownerEpochs"]["replacement"].as_u64().unwrap();
        let mut current = replacement;
        assert!(work.take_if(|source| source.as_ptr() == image.as_ptr() && current == captured).is_none());
        current = captured;
        let completed = work.take_if(|source| source.as_ptr() == image.as_ptr() && current == captured).unwrap();
        assert_eq!(completed.source().as_ptr(), image.as_ptr());
        assert_eq!(completed.cells()[target], std::array::from_fn(|i| expected[i + 2].as_u64().unwrap() as u8));
        let (source, cells) = completed.into_parts();
        assert_eq!(cells[target], std::array::from_fn(|i| expected[i + 2].as_u64().unwrap() as u8));
        assert_eq!(cells.iter().filter(|cell| cell[3] != 0).count(), 1);
        assert_eq!(source.as_ptr(), image.as_ptr());
    }
    let mut before_work = SparseThumbnailWork::new(image.as_slice(), width, height).unwrap();
    assert!(law["cancelBeforeWork"].as_bool().unwrap());
    assert!(!before_work.is_complete());
    assert_eq!(before_work.cancel().unwrap().as_ptr(), image.as_ptr());
    assert!(before_work.take_if(|_| true).is_none());
    let mut cancelled = SparseThumbnailWork::new(image.as_slice(), width, height).unwrap();
    assert_eq!(cancelled.advance(1), 1);
    assert!(!cancelled.is_complete());
    assert!(law["sourceHandback"].as_bool().unwrap());
    assert_eq!(cancelled.cancel().unwrap().as_ptr(), image.as_ptr());
    image[at..at + 4].fill(0);
    let mut cleared = SparseThumbnailWork::new(image.as_slice(), width, height).unwrap();
    while !cleared.is_complete() { assert!(cleared.advance(4096) > 0); }
    let (_, cells) = cleared.take_if(|_| true).unwrap().into_parts();
    assert!(cells.iter().all(|cell| cell[3] == 0));
}


#[test]
fn retained_indexed_encoder_matches_neutral_urls_with_single_actions() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let width = case["rows"][0].as_str().expect("row").len();
        let height = case["rows"].as_array().expect("rows").len();
        let cells = sample(&pixels(case), width, height).expect("sample");
        let mut quantizer = IndexedQuantizer::default();
        for _ in 0..1_000_000 {
            if quantizer.is_complete() { break; }
            assert_eq!(quantizer.advance(&cells, 1), 1);
        }
        assert!(quantizer.is_complete());
        let mut encoder = IndexedPng::default();
        for _ in 0..10_000 {
            if encoder.result().is_some() { break; }
            assert_eq!(encoder.advance(&quantizer, 1), 1);
        }
        assert_eq!(encoder.result(), case["url"].as_str(), "{}", case["name"]);
    }
}

    #[test]
    fn one_action_quantization_matches_existing_indexed_thumbnail() {
        let cases: [Cells; 4] = [
            [[235, 45, 19, 64]; 256],
            std::array::from_fn(|i| if i % 2 == 0 { [12, 24, 36, 0] } else { [235, 45, 19, 64] }),
            std::array::from_fn(|i| [i as u8, (i * 3) as u8, (i * 17) as u8, if i % 5 == 0 { 0 } else { 190 }]),
            std::array::from_fn(|i| [(i % 7) as u8 * 31, (i % 11) as u8 * 19, (i % 13) as u8 * 17, (i % 4) as u8 * 63]),
        ];
        for cells in &cases {
            let expected = decode(&data_url(cells)).unwrap();
            for budget in [1, 17, 4096] {
                let mut work = IndexedQuantizer::default();
                assert_eq!(work.advance(cells, 0), 0);
                assert!(work.result().is_none());
                for _ in 0..1_000_000 {
                    if work.is_complete() { break; }
                    assert!(work.advance(cells, budget) > 0);
                }
                let (palette, indices) = work.result().expect("quantizer terminates");
                let actual: Cells = std::array::from_fn(|i| palette[usize::from(indices[i])]);
                assert_eq!(actual, expected);
                let mut png = IndexedPng::default();
                assert_eq!(png.advance(&work, 0), 0);
                for _ in 0..1_000_000 {
                    if png.result().is_some() { break; }
                    assert!(png.advance(&work, budget) > 0);
                }
                let uri = png.result().expect("indexed PNG terminates");
                assert!(uri.len() <= 512);
                assert_eq!(decode(uri).unwrap(), expected);
                assert_eq!(uri, data_url(cells));
            }
        }
    }

#[test]
fn indexed_cursor_refuses_changed_cell_owner() {
    let a: Cells = [[1, 2, 3, 4]; 256];
    let b: Cells = [[1, 2, 3, 4]; 256];
    let mut work = IndexedQuantizer::default();
    assert_eq!(work.advance(&a, 1), 1);
    assert_eq!(work.advance(&b, 1), 0);
    assert!(work.is_invalid());
    assert!(work.result().is_none());
}

#[test]
fn indexed_work_reaches_the_neutral_uri_with_one_action_turns() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let width = case["rows"][0].as_str().expect("row").len();
        let height = case["rows"].as_array().expect("rows").len();
        let cells = sample(&pixels(case), width, height).expect("sample");
        let mut work = IndexedWork::default();
        for _ in 0..1_000_000 {
            if work.result().is_some() { break; }
            assert_eq!(work.advance(&cells, 1), 1);
        }
        assert_eq!(work.result(), case["url"].as_str(), "{}", case["name"]);
    }
}
