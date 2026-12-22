//! 🧪️ Paged prelude follows the same decoded frontier as the original fixture.
use super::*;
use semio_framework_value::{paged::PagedBytes, retained_clone::AuthoringWallet, RetainedCloneGrant};

#[test]
fn paged_prelude_matches_original_borrowed_pipeline() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../📦️container/paged-webp.json")).unwrap();
    let hex = fixture["bytes_hex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 100000);
    {
        let (mut original, _) = wallet.run(grant, 1, |effect| WebpPreludeJob::admit(&bytes, 4, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while original.outcome().is_none() { wallet.run(grant, 5, |effect| original.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let expected = original.outcome().unwrap().unwrap();
        let (mut paged, _) = wallet.run(grant, 2, |effect| PagedWebpPreludeJob::admit(&source, 4, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
        assert!(wallet.run(denied, paged.work_demand(), |effect| paged.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        let mut saw_handoff = false;
        while paged.outcome().is_none() { let demand = paged.demand().unwrap(); let items = paged.items_demand(); saw_handoff |= items == 1; let quoted = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant }; let work = paged.work_demand(); wallet.run(quoted, work, |effect| paged.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        assert!(saw_handoff);
        let actual = paged.outcome().unwrap().unwrap();
        assert_eq!(actual.header, expected.header); assert_eq!(actual.cache_bits, expected.cache_bits); assert_eq!(actual.subtract_green, expected.subtract_green);
        assert_eq!(actual.next_bit, 20 * 8 + expected.next_bit);
        assert_eq!((actual.payload_start, actual.payload_end), (fixture["payloadStart"].as_u64().unwrap() as usize, fixture["payloadEnd"].as_u64().unwrap() as usize));
    }
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}

#[test]
fn detached_prelude_preserves_padding_and_source() {
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../📦️container/paged-webp.json")).unwrap();
    let hex = fixture["bytes_hex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 100000);
    let pages = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let mut donor = ControlledRetirement::retain(pages);
    let (mut owner, _) = wallet.run(grant, 3, |effect| OwnedPagedWebpPrelude::admit(&mut donor, 4, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
    assert!(!donor.original_is_untouched());
    let mut saw_handoff = false;
    while owner.outcome().is_none() {
        let work = owner.work_demand().unwrap(); assert!(work <= 64);
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
        assert!(wallet.run(denied, work, |effect| owner.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        let items = owner.items_demand().unwrap(); saw_handoff |= items == 2;
        let quoted = RetainedCloneGrant { maximum_items: items, ..grant };
        let turn = wallet.run(quoted, work, |effect| owner.advance(false, effect)).unwrap().unwrap(); assert!(turn.performed <= 64); turn.output.unwrap().unwrap().unwrap();
    }
    assert!(saw_handoff);
    let result = owner.outcome().unwrap().unwrap();
    assert_eq!((result.payload_start, result.payload_end), (20, 4133));
    let (mut source, _) = wallet.run(grant, 1, |effect| owner.take_source(effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert_eq!(source.original().unwrap().len(), bytes.len());
    while !source.terminal_is_empty() { let work = source.next_computational_work(8192).unwrap().max(1); wallet.run(grant, work, |effect| source.step(8192, effect)).unwrap().unwrap(); }
    let mut invalid = bytes.clone(); *invalid.last_mut().unwrap() = 1;
    let mut donor = ControlledRetirement::retain(PagedBytes::<8192>::try_from_slice(&invalid).unwrap());
    let (mut owner, _) = wallet.run(grant, 3, |effect| OwnedPagedWebpPrelude::admit(&mut donor, 4, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
    while owner.outcome().is_none() { let work = owner.work_demand().unwrap(); wallet.run(grant, work, |effect| owner.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
    assert_eq!(owner.outcome(), Some(Err(WebpPreludeError::Container(crate::container::ContainerError::Padding))));
    owner.begin_close();
    for _ in 0..10000 { if owner.terminal_is_empty() { break; } wallet.run(grant, 64, |effect| owner.close_step(8192, effect)).unwrap().unwrap(); } assert!(owner.terminal_is_empty());
}
