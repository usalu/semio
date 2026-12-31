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
        let (source, cells) = work.take_if(|source| source.as_ptr() == image.as_ptr() && current == captured).unwrap();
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
    let (_, cells) = cleared.take_if(|_| true).unwrap();
    assert!(cells.iter().all(|cell| cell[3] == 0));
}
