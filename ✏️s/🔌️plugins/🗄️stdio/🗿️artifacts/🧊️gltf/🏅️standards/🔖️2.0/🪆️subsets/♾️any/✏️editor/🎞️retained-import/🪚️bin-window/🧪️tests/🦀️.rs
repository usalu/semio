//! 🧪️ Physical GLB buffer compaction moves only a funded prefix of the original allocation each turn.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn bin_window_preserves_original_backing_and_matches_neutral_ranges() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("window.json")).unwrap();
    let seed: Vec<u8> = corpus["seed"].as_array().unwrap().iter()
        .map(|value| value.as_u64().unwrap() as u8).collect();
    for case in corpus["cases"].as_array().unwrap() {
        let extent = case["source"].as_u64().unwrap() as usize;
        let lo = case["range"][0].as_u64().unwrap() as usize;
        let hi = case["range"][1].as_u64().unwrap() as usize;
        let declared = case["declared"].as_u64().unwrap() as usize;
        let mut bytes: Vec<u8> = seed.iter().copied().cycle().take(extent).collect();
        let pointer = bytes.as_ptr();
        let capacity = bytes.capacity();
        let count = case["bytes"].as_u64().unwrap() as usize;
        let mut caller = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut window = caller.work_turn(grant, 1, |cx| BinWindow::begin(&bytes, lo..hi, declared, cx)).unwrap().unwrap();
        let mut foreign = bytes.clone();
        let error = caller.work_turn(grant, 100, |cx| window.advance(&mut foreign, cx)).unwrap_err();
        caller.retire_owned(error, grant);
        for at in 0..100_000 {
            let ready = caller.work_turn(grant, 127, |cx| window.advance(&mut bytes, cx)).unwrap();
            assert_eq!(pointer, bytes.as_ptr());
            assert_eq!(capacity, bytes.capacity());
            if ready {
                break;
            }
            assert!(at < 99_999, "bounded GLB binary copy did not finish");
            assert_eq!(bytes.len(), extent, "a partial binary is never yielded");
        }
        let prefix: Vec<u8> = case["prefix"].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect();
        let suffix: Vec<u8> = case["suffix"].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect();
        assert_eq!(bytes.len(), count);
        assert!(bytes.starts_with(&prefix));
        assert!(bytes.ends_with(&suffix));
        assert!(bytes.iter().enumerate().all(|(at, &byte)| byte == seed[(lo + at) % seed.len()]));
        caller.retire_owned(bytes, grant);
        caller.finish();
    }
}

#[test]
fn cancelled_bin_window_keeps_partial_bytes_unpublished() {
    let mut bytes: Vec<u8> = (0..100).collect();
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut window = caller.work_turn(grant, 1, |cx| BinWindow::begin(&bytes, 10..100, 89, cx)).unwrap().unwrap();
    assert!(!caller.work_turn(grant, 7, |cx| window.advance(&mut bytes, cx)).unwrap());
    assert_eq!(window.copied, 7);
    caller.cancel().cancel_now();
    assert!(!caller.turn(grant, |cx| window.advance(&mut bytes, cx)).unwrap());
    assert_eq!(window.copied, 7);
    assert_eq!(bytes.len(), 100);
    caller.retire_owned(bytes, grant);
    caller.finish();
}
