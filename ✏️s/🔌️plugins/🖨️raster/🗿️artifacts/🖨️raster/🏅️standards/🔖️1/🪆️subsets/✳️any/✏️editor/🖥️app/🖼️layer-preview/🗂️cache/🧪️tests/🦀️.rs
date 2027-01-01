//! 🧪️ Exact independent rows survive funded insertion and one-entry retirement.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_raster_raster_model::{RasterImagePayload, semio_image_from_rgba8};
use std::sync::Arc;

#[test]
fn exact_rows_are_bounded_and_eviction_is_retryable() {
    let cases = include_str!("cases.tsv");
    assert_eq!(cases.lines().count(), 13);
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let window = include_str!("visible-window.tsv").lines().nth(1).unwrap();
    let [rows, first_pinned, last_pinned, evicted, inserted]: [usize; 5] = window.split('\t').map(|value| value.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
    assert_eq!(rows, ROWS);
    let mut short = grant;
    short.maximum_copy_bytes = 0;
    let image = Arc::new(semio_image_from_rgba8(1, 1, vec![1, 2, 3, 255]));
    let other = Arc::new(semio_image_from_rgba8(1, 1, vec![1, 2, 3, 255]));
    let frontier = VisibleCandidate { snapshot: 7, row: 1, generation: 4, revision: [5; 32], incarnation: 6 };
    let mut cache = ThumbnailCache::default();
    for row in 1..=ROWS {
        let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
        let mut key = [0; 128]; key[..3].copy_from_slice(b"key");
        let mut candidate = Some(ValidatedVisibleCandidate { frontier: VisibleCandidate { row, ..frontier }, key, key_len: 3, image: payload });
        let mut text = UiText::try_from_str("data:image/png;base64,test");
        assert!(!caller.turn(short, |cx| cache.insert(&mut candidate, &mut text, cx)).unwrap());
        assert!(candidate.is_some() && text.is_some());
        assert!(caller.turn(grant, |cx| cache.insert(&mut candidate, &mut text, cx)).unwrap());
    }
    for row in 1..=8 {
        assert!(caller.turn(grant, |cx| Ok(cache.lookup(VisibleCandidate { row, ..frontier }, "key", &image, cx)?.is_some())).unwrap());
    }
    for mismatch in [VisibleCandidate { snapshot: 8, ..frontier }, VisibleCandidate { row: inserted, ..frontier }, VisibleCandidate { generation: 5, ..frontier }, VisibleCandidate { revision: [9; 32], ..frontier }, VisibleCandidate { incarnation: 7, ..frontier }] {
        assert!(!caller.turn(grant, |cx| Ok(cache.lookup(mismatch, "key", &image, cx)?.is_some())).unwrap());
    }
    assert!(!caller.turn(grant, |cx| Ok(cache.lookup(frontier, "other", &image, cx)?.is_some())).unwrap());
    assert!(!caller.turn(grant, |cx| Ok(cache.lookup(frontier, "key", &other, cx)?.is_some())).unwrap());
    let mut enumeration = ThumbnailEnumeration::default();
    let mut count = 0;
    for _ in 0..=ROWS {
        let result = caller.work_turn(grant, 128, |cx| Ok(match cache.enumerate_step(&mut enumeration, cx)? { EnumerationStep::Item(_, _) => 1, EnumerationStep::Done => 2, EnumerationStep::Pending => 0, EnumerationStep::Invalid => 3 })).unwrap();
        if result == 2 { break; }
        assert_ne!(result, 3);
        count += usize::from(result == 1);
    }
    assert_eq!(count, ROWS);
    let mut selected = ThumbnailEnumeration::default();
    caller.work_turn(grant, 128, |cx| { assert!(matches!(cache.enumerate_step(&mut selected, cx)?, EnumerationStep::Item(_, _))); Ok(()) }).unwrap();
    for _ in 0..2 {
        caller.work_turn(grant, 128, |cx| { assert!(matches!(cache.borrow_selection(&selected, cx)?, EnumerationStep::Item(_, _))); Ok(()) }).unwrap();
    }
    let mut invalidated = ThumbnailEnumeration::default();
    caller.work_turn(grant, 128, |cx| { assert!(matches!(cache.enumerate_step(&mut invalidated, cx)?, EnumerationStep::Item(_, _))); Ok(()) }).unwrap();
    let mut cursor = ThumbnailLookup::default();
    let mut hit = false;
    for _ in 0..100 {
        let step = caller.work_turn(grant, 128, |cx| Ok(matches!(cache.lookup_step(&mut cursor, frontier, "key", &image, cx)?, LookupStep::Hit(_)))).unwrap();
        if step { hit = true; break; }
    }
    assert!(hit);
    let mut interrupted = ThumbnailLookup::default();
    caller.work_turn(grant, 128, |cx| { assert!(matches!(cache.lookup_step(&mut interrupted, frontier, "key", &image, cx)?, LookupStep::Pending)); Ok(()) }).unwrap();
    assert!(caller.work_turn(grant, 128, |cx| Ok(matches!(cache.lookup_step(&mut interrupted, VisibleCandidate { incarnation: 7, ..frontier }, "key", &image, cx)?, LookupStep::Miss))).unwrap());
    let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
    let mut key = [0; 128]; key[..3].copy_from_slice(b"key");
    let mut candidate = Some(ValidatedVisibleCandidate { frontier: VisibleCandidate { row: inserted, ..frontier }, key, key_len: 3, image: payload });
    let mut text = UiText::try_from_str("new");
    assert!(!caller.turn(grant, |cx| cache.insert(&mut candidate, &mut text, cx)).unwrap());
    assert!(candidate.is_some() && text.is_some());
    let pinned = (1u128 << (first_pinned - 1)) | (1u128 << (last_pinned - 1));
    caller.turn(grant, |cx| cache.record_visible(pinned, cx)).unwrap();
    assert!(!caller.turn(short, |cx| cache.publish(&mut candidate, &mut text, cx)).unwrap());
    assert_eq!(cache.len(), ROWS);
    let mut done = false;
    for _ in 0..100_000 {
        if caller.turn(grant, |cx| cache.publish(&mut candidate, &mut text, cx)).unwrap() { done = true; break; }
    }
    assert!(done);
    assert!(caller.work_turn(grant, 128, |cx| Ok(matches!(cache.borrow_selection(&selected, cx)?, EnumerationStep::Invalid))).unwrap());
    assert!(caller.work_turn(grant, 128, |cx| Ok(matches!(cache.enumerate_step(&mut invalidated, cx)?, EnumerationStep::Invalid))).unwrap());
    let (projected, count) = cache.current_rows(frontier.snapshot, frontier.generation, frontier.revision, frontier.incarnation);
    assert_eq!(count, ROWS);
    let rows = projected[..count].iter().flatten().map(|(row, _, _)| *row).collect::<Vec<_>>();
    assert_eq!(rows, (1..=inserted).filter(|row| *row != evicted).collect::<Vec<_>>());
    assert_eq!(cache.current_rows(frontier.snapshot, frontier.generation, frontier.revision, frontier.incarnation + 1).1, 0);
    for _ in 0..1_000_000 {
        if cache.is_empty() { break; }
        caller.turn(grant, |cx| cache.retire_step(cx).map(|_| ())).unwrap();
    }
    assert!(cache.is_empty());
    caller.finish();
}
