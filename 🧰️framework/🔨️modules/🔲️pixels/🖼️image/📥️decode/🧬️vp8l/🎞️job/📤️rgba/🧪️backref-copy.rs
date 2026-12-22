//! 🧪️ An owned overlap command publishes only after all original raster copies.
use super::*;
use semio_framework_value::{retained_clone::AuthoringWallet, retirement::controlled::ControlledRetirement, RetainedCloneGrant};

#[test]
fn paid_copy_owns_raster_until_every_overlap_pixel_is_written() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap(); let row = &fixture["overlap"];
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000); let mut image = PagedRaster::default(); image.width = 4; image.height = 1;
    let mut donor = ControlledRetirement::retain(image); let (mut output, _) = wallet.run(grant, 1, |effect| OwnedPagedRasterOutput::admit(&mut donor, 4, effect)).unwrap().unwrap().output.unwrap().unwrap();
    let mut pixel = Some([23,0,67,255]); while pixel.is_some() { let (_, work, _) = output.demand(None).unwrap(); wallet.run(grant, work, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().unwrap(); }
    let command = BackrefCommand { length: row["length"].as_u64().unwrap() as usize, distance: row["distance"].as_u64().unwrap() as usize, end_bit: row["end_bit"].as_u64().unwrap() as usize };
    let mut input = Some(output); let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(wallet.run(denied, 1, |effect| OwnedBackrefCopy::admit(&mut input, command, effect)).unwrap().unwrap().output.unwrap().is_none()); assert!(input.is_some());
    let (mut copy, _) = wallet.run(grant, 1, |effect| OwnedBackrefCopy::admit(&mut input, command, effect)).unwrap().unwrap().output.unwrap().unwrap(); assert!(input.is_none());
    assert!(wallet.run(grant, 1, |effect| copy.finish(effect)).unwrap().unwrap().output.is_err());
    while !copy.complete() { let (_, work, items) = copy.demand().unwrap(); assert!(work <= 64); let before = copy.frontier().unwrap(); let denied = RetainedCloneGrant { maximum_items: items - 1, ..grant }; assert!(wallet.run(denied, work, |effect| copy.advance(effect)).unwrap().unwrap().output.unwrap().is_none()); assert_eq!(copy.frontier().unwrap(), before); wallet.run(grant, work, |effect| copy.advance(effect)).unwrap().unwrap().output.unwrap().unwrap(); }
    let ((mut output, end), _) = wallet.run(grant, 1, |effect| copy.finish(effect)).unwrap().unwrap().output.unwrap().unwrap(); assert_eq!(end, command.end_bit);
    let (mut raster, _) = wallet.run(grant, 1, |effect| output.take_completed(effect)).unwrap().unwrap().output.unwrap().unwrap();
    let expected: Vec<u8> = serde_json::from_value(row["rgba"].clone()).unwrap(); for pixel in raster.original().unwrap().samples.iter() { assert_eq!(pixel.as_slice(), expected.as_slice()); }
    while !raster.terminal_is_empty() { let d = raster.next_demand(1_000_000).unwrap(); let work = raster.next_computational_work(1_000_000).unwrap().max(1); let close = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }; let (turn, _) = wallet.run_settled(close, work, |effect| raster.step(1_000_000, effect)).unwrap().unwrap(); turn.result.unwrap(); }
}

#[test]
fn cancelled_copy_retires_its_original_raster() {
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000); let mut image = PagedRaster::default(); image.width = 4; image.height = 1;
    let mut donor = ControlledRetirement::retain(image); let (mut output, _) = wallet.run(grant, 1, |effect| OwnedPagedRasterOutput::admit(&mut donor, 4, effect)).unwrap().unwrap().output.unwrap().unwrap();
    let mut pixel = Some([23,0,67,255]); while pixel.is_some() { let (_, work, _) = output.demand(None).unwrap(); wallet.run(grant, work, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().unwrap(); }
    let command = BackrefCommand { length: 3, distance: 1, end_bit: 123 }; let mut input = Some(output);
    let (mut copy, _) = wallet.run(grant, 1, |effect| OwnedBackrefCopy::admit(&mut input, command, effect)).unwrap().unwrap().output.unwrap().unwrap();
    copy.begin_close(); for _ in 0..10000 { if copy.terminal_is_empty() { break; } let work=copy.close_work(8192).unwrap().max(1); assert!(work<=64); wallet.run(grant, work, |effect| copy.close_step(8192, effect)).unwrap().unwrap(); }
    assert!(copy.terminal_is_empty()); assert!(input.is_none());
}
