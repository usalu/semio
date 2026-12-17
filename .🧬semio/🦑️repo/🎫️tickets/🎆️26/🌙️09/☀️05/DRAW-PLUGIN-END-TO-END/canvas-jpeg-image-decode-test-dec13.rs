use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 32 << 20, maximum_capacity_bytes: 32 << 20,
        maximum_release_bytes: 32 << 20, maximum_depth: 64,
    }
}

#[test]
fn jpeg_dispatch_reports_validated_workspace_and_reconstructs_reference() {
    use image_decoding::{ImageDecodeInput, ImageDecodeJob};
    let data = "data:image/jpeg;base64,{{JPEG_DATA}}";
    let expected: &[u8] = &{{JPEG_RGBA}};
    let mut job = ImageDecodeJob::new(ImageDecodeInput {
        mime: "image/jpeg", data, max_source_bytes: 16 << 20, max_bytes: 16 << 20,
        max_pixels: 4 << 20, max_chunks: 4096,
    }).unwrap();
    let mut saw_workspace = false;
    let mut decoder_allocations = 0;
    for _ in 0..100_000 {
        let phase = job.progress().phase;
        if let Some(extent) = job.decoded_extent() {
            assert_eq!(extent,(16,8));
            assert_eq!(job.decoded_workspace_bytes(),Some(1920));
            saw_workspace = true;
        }
        let mut marker = None;
        let (progress, receipt) = effect::with_effect(grant(), 1 << 40, &mut marker, |effect| job.advance(data,effect)).unwrap();
        if phase == "jpeg" {
            if let Some(actual) = marker {
                assert!(saw_workspace);
                assert_eq!(receipt.retained_capacity_bytes,actual);
                decoder_allocations += 1;
            }
        }
        if progress.done { break }
    }
    assert!(saw_workspace);
    assert_eq!(decoder_allocations,7);
    let (image,_) = job.take_result(grant()).unwrap().unwrap();
    assert_eq!((image.width,image.height),(16,8));
    assert_eq!(image.pixels,expected);
    retire(image);
    retire(job);
}

fn retire<T:RetireOwned>(value:T){
    let mut retained = ControlledRetirement::retain(value);
    for _ in 0..10_000 {
        if retained.terminal_is_empty(){return}
        let demand=retained.next_demand(1<<20).unwrap();
        let quota=RetainedCloneGrant {maximum_items:1, maximum_copy_bytes:demand.copy_bytes.max(1<<20),
            maximum_capacity_bytes:demand.capacity_bytes, maximum_release_bytes:demand.release_bytes, maximum_depth:demand.depth};
        let mut marker=None;
        match effect::with_effect(quota,1<<40,&mut marker,|effect|retained.step(1<<20,effect)) {
            RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();}
            RetainedWorkPoll::Pending{..}=>{}
        }
    }
    panic!("retirement did not finish")
}

#[cfg(jpeg_work)]
#[test]
fn managed_jpeg_uses_paid_typed_turns() {
    use image_decoding::{ImageDecodeInput, ImageDecodeJob};
    let data = "data:image/jpeg;base64,{{JPEG_DATA}}";
    let expected: &[u8] = &{{JPEG_RGBA}};
    let mut job = ImageDecodeJob::new(ImageDecodeInput {
        mime: "image/jpeg", data, max_source_bytes: 16 << 20, max_bytes: 16 << 20,
        max_pixels: 4 << 20, max_chunks: 4096,
    }).unwrap();
    let mut texture_allocations = 0;
    let mut underfunded = 0;
    for _ in 0..100_000 {
        let before = job.progress();
        if before.done { break }
        let work = job.next_canvas_work_demand().unwrap();
        if before.phase == "jpeg" && work > 1 {
            let mut denied_marker = None;
            let turn = effect::with_effect(grant(), work - 1, &mut denied_marker, |e| job.advance_one(data,e));
            assert!(turn.reconciled);
            assert_eq!(turn.result.unwrap(), before);
            assert_eq!(turn.work, 0);
            assert!(denied_marker.is_none());
            underfunded += 1;
        }
        let mut marker = None;
        let turn = effect::with_effect(grant(), work, &mut marker, |e| job.advance_one(data,e));
        assert!(turn.reconciled,"{:?}",turn.result);
        assert!(turn.result.is_ok(),"{:?}",turn.result);
        assert!(turn.work <= work.into());
        if let Some(actual) = marker {
            assert_eq!(turn.progress.retained_capacity_bytes, actual);
            if before.phase == "jpeg" {
                assert_eq!(job.decoded_workspace_bytes(), Some(1920));
                texture_allocations += 1;
            }
        }
    }
    assert!(underfunded > 0);
    assert_eq!(texture_allocations,7);
    let (image,_) = job.take_result(grant()).unwrap().expect("complete JPEG output");
    assert_eq!(image.pixels,expected);
    retire(image);
    retire(job);
}

#[cfg(jpeg_work)]
#[test]
fn malformed_jpeg_preserves_accounted_work_and_owner() {
    use image_decoding::{ImageDecodeInput, ImageDecodeJob};
    let data = "data:image/jpeg;base64,{{JPEG_TRUNCATED}}";
    let mut job = ImageDecodeJob::new(ImageDecodeInput {
        mime: "image/jpeg", data, max_source_bytes: 16 << 20, max_bytes: 16 << 20,
        max_pixels: 4 << 20, max_chunks: 4096,
    }).unwrap();
    for _ in 0..10_000 {
        let phase = job.progress().phase;
        let work = job.next_canvas_work_demand().unwrap();
        let mut marker = None;
        let turn = effect::with_effect(grant(), work, &mut marker, |e| job.advance_one(data,e));
        if turn.result.is_err() {
            assert_eq!(phase,"jpeg");
            assert!(turn.work > 0);
            assert_eq!(turn.reconciled,cfg!(jpeg_receipts));
            assert!(marker.is_none());
            assert!(job.result().is_err());
            if turn.reconciled { retire(job); } else { std::mem::forget(job); }
            return
        }
    }
    panic!("malformed JPEG did not refuse")
}
