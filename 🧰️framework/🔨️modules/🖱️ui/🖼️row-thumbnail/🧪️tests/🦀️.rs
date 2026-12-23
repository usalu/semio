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
