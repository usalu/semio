//! 🧪️ Owned raster selection survives paid turns and a move of its containing owner.
use super::*;
use semio_framework_value::{retained_clone::AuthoringWallet, retirement::controlled::ControlledRetirement, RetainedCloneGrant};

#[test]
fn owned_output_preserves_frontier_and_overlap() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️output.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut image = PagedRaster::default(); image.width = 4; image.height = 1;
    let mut donor = ControlledRetirement::retain(image);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(wallet.run(denied, 1, |effect| OwnedPagedRasterOutput::admit(&mut donor, 4, effect)).unwrap().unwrap().output.unwrap().is_none());
    assert!(donor.original_is_untouched());
    let (mut owner, _) = wallet.run(grant, 1, |effect| OwnedPagedRasterOutput::admit(&mut donor, 4, effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert!(!donor.original_is_untouched());
    let mut pixel = Some([23,0,67,255]); let (_, work, _) = owner.demand(None).unwrap();
    assert!(wallet.run(grant, work - 1, |effect| owner.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().is_none());
    assert_eq!(owner.written().unwrap(), 0); assert!(pixel.is_some());
    wallet.run(grant, work, |effect| owner.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert_eq!(owner.written().unwrap(), 0); assert!(pixel.is_some());
    let mut owner = Box::new(owner);
    while pixel.is_some() { let (_, work, _) = owner.demand(None).unwrap(); assert!(work <= 64); wallet.run(grant, work, |effect| owner.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().unwrap(); }
    for _ in 0..3 { let before = owner.written().unwrap(); while owner.written().unwrap() == before { let (_, work, _) = owner.demand(Some(1)).unwrap(); assert!(work <= 64); wallet.run(grant, work, |effect| owner.copy_one(1, effect)).unwrap().unwrap().output.unwrap().unwrap(); } }
    let (mut raster, _) = wallet.run(grant, 1, |effect| owner.take_completed(effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert_eq!(serde_json::json!(raster.original().unwrap().samples.iter().copied().collect::<Vec<_>>()), fixture["overlap"]["rgba_row"]);
    while !raster.terminal_is_empty() { let d = raster.next_demand(1_000_000).unwrap(); let work = raster.next_computational_work(1_000_000).unwrap().max(1); let close = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }; let (turn, _) = wallet.run_settled(close, work, |effect| raster.step(1_000_000, effect)).unwrap().unwrap(); turn.result.unwrap(); }
}

#[test]
fn cancelled_owner_retires_original_after_selection() {
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut image = PagedRaster::default(); image.width = 4; image.height = 1;
    let mut donor = ControlledRetirement::retain(image);
    let (mut owner, _) = wallet.run(grant, 1, |effect| OwnedPagedRasterOutput::admit(&mut donor, 4, effect)).unwrap().unwrap().output.unwrap().unwrap();
    let mut pixel = Some([23,0,67,255]); let (_, work, _) = owner.demand(None).unwrap();
    wallet.run(grant, work, |effect| owner.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert!(pixel.is_some()); assert_eq!(owner.written().unwrap(), 0);
    owner.begin_close();
    for _ in 0..10000 { if owner.terminal_is_empty() { break; } let work=owner.close_work(8192).unwrap().max(1); assert!(work<=64); wallet.run(grant, work, |effect| owner.close_step(8192, effect)).unwrap().unwrap(); }
    assert!(owner.terminal_is_empty()); assert!(pixel.is_some());
}
