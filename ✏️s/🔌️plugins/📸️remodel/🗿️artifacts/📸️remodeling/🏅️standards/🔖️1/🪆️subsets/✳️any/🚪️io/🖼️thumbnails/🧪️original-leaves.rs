use super::original_leaves::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;

#[test]
fn neutral_cases_read_in_bounded_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let leaves: Vec<ByteBuffer> = case["leaves"].as_array().unwrap().iter().map(|leaf| ByteBuffer(leaf.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect())).collect();
        let expected: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
        let mut reader = OriginalLeafReader::new(&leaves, 64);
        let mut actual = Vec::new();
        assert_eq!(reader.advance(&leaves, 0).unwrap(), None);
        while !reader.is_complete() {
            let part = reader.advance(&leaves, 2).unwrap().unwrap();
            assert!(part.len() <= 2);
            actual.extend_from_slice(part);
        }
        assert_eq!(actual, expected);
    }
}

#[test]
fn rejects_changed_source_and_over_limit_without_exposing_extra_bytes() {
    let leaves = vec![ByteBuffer(vec![1, 2, 3])];
    let other = vec![ByteBuffer(vec![1, 2, 3])];
    let mut reader = OriginalLeafReader::new(&leaves, 2);
    assert_eq!(reader.advance(&other, 2), Err(OriginalLeafError::SourceChanged));
    assert_eq!(reader.advance(&leaves, 2).unwrap().unwrap(), &[1, 2]);
    assert_eq!(reader.advance(&leaves, 2), Err(OriginalLeafError::Limit));
}

use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, ValueError};
struct Producer{maximum:u64}
impl OriginalWorkRecipient for Producer{
 type Context<'turn, 'source> = ();
 fn validate_context<'turn,'source>(&self,_:&())->Result<(), ValueError> where 'source: 'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'source: 'turn{None}
 fn admits<'reply,'turn,'source>(&mut self,_:&mut (),quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply>where 'source: 'turn{quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=self.maximum)))}
 fn settle_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source: 'turn{check.complete(self.validate_context(context))}
 fn recover_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source: 'turn{check.complete(self.validate_context(context))}
}
/// 🪢️ Runs one operation inside one actual original effect over the caller's allocation marker.
pub fn with_effect<R>(grant:RetainedCloneGrant,maximum:u64,actual:&mut Option<usize>,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 let mut authority=OriginalWorkAuthority::new(Producer{maximum});
 let result=authority.with_loan(&mut (),|loan|{let mut loan=loan.reborrow();let mut work=OriginalWork::empty();work.recipient=Some(&mut loan);let mut action=None;let mut proof=None;assert_eq!(work.prepare_for_action(maximum,&mut action).unwrap(),Some(true));let mut receipt=None;work.issue_performed_for_action(action,&mut receipt).unwrap();let output={let mut effect=RetainedAllocationEffect::new(grant,maximum,actual,receipt.as_mut().unwrap());operation(&mut effect)};let performed=OriginalWorkSink::observed_work(receipt.as_ref().unwrap());work.claim_performed_for_action(action,&mut receipt).unwrap();if performed==0{work.cancel_for_action(&mut action).unwrap()}else{let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());let partial=partial.take().unwrap();assert_eq!(partial.total(),performed);assert!(work.commit_for_action(performed,action,&mut proof).unwrap());work.finish_for_action(&mut proof,&mut action).unwrap()}output}).unwrap();
 assert!(!authority.has_live_actions());result
}


#[test]
fn funded_pages_preserve_exact_leaves_and_cancellation_custody() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let leaves: Vec<ByteBuffer> = case["leaves"].as_array().unwrap().iter().map(|leaf| ByteBuffer(leaf.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect())).collect();
        let expected: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
        for cancel in [true, false] {
            let mut job = OriginalPagedSource::new(&leaves, 64);
            let mut actual = None;
            if !job.progress().1 {
                let denied = with_effect(RetainedCloneGrant { maximum_items: 0, ..grant }, 1000000, &mut actual, |effect| job.advance(&leaves, effect)).unwrap();
                assert!(denied.is_none());
                assert_eq!(job.progress().0, 0);
            }
            if !cancel {
                for _ in 0..10000 {
                    if job.progress().1 { break; }
                    let receipt = with_effect(grant, 1000000, &mut actual, |effect| job.advance(&leaves, effect)).unwrap().unwrap();
                    assert!(receipt.fits(grant));
                    actual = None;
                }
                assert!(job.progress().1);
            }
            let (mut donor, _) = with_effect(grant, 1000000, &mut actual, |effect| if cancel { job.take_cancellation_donor(effect) } else { job.take_complete_donor(effect) }).unwrap().unwrap();
            if !cancel { assert_eq!(donor.original().unwrap().iter().collect::<Vec<_>>(), expected); }
            for _ in 0..100000 {
                if donor.terminal_is_empty() { break; }
                let d = donor.next_demand(65536).unwrap();
                let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(d.copy_bytes), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                actual = None;
                let poll = with_effect(g, 1000000, &mut actual, |effect| donor.step(65536, effect));
                let RetainedWorkPoll::Complete(turn) = poll else { panic!("retirement pending") };
                match turn.result.unwrap() { RetainedCloneStep::Progress(p) | RetainedCloneStep::Complete(p) => assert!(p.fits(g)) }
            }
            assert!(donor.terminal_is_empty());
        }
    }
}

fn close_owner<T: semio_framework_value::RetireOwned>(mut donor: semio_framework_value::retirement::controlled::ControlledRetirement<T>) {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll};
    for _ in 0..1000000 {
        if donor.terminal_is_empty() { return; }
        let d = donor.next_demand(65536).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(d.copy_bytes), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let poll = with_effect(g, 1000000, &mut None, |effect| donor.step(65536, effect));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("retirement pending") };
        match turn.result.unwrap() { RetainedCloneStep::Progress(p) | RetainedCloneStep::Complete(p) => assert!(p.fits(g)) }
    }
    panic!("retirement did not finish")
}

#[test]
fn original_pages_admit_and_decode_independent_png() {
    use super::original_leaves::original_decode::OriginalPreviewDecode;
    use semio_framework_pixels::image_decoding::{PagedImageLimits, PagedRasterFormat};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let encoded: Vec<u8> = fixture["png"]["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
    let expected: Vec<u8> = fixture["png"]["rgba"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
    let mut oracle = png::Decoder::new(encoded.as_slice()).read_info().unwrap();
    let mut oracle_pixels = vec![0; oracle.output_buffer_size()];
    let frame = oracle.next_frame(&mut oracle_pixels).unwrap();
    assert_eq!(&oracle_pixels[..frame.buffer_size()], expected.as_slice());
    let leaves = vec![ByteBuffer(encoded[..3].to_vec()), ByteBuffer(Vec::new()), ByteBuffer(encoded[3..].to_vec())];
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut source = OriginalPagedSource::new(&leaves, 65536);
    for _ in 0..100000 {
        if source.progress().1 { break; }
        with_effect(grant, 1000000, &mut None, |effect| source.advance(&leaves, effect)).unwrap().unwrap();
    }
    assert!(source.progress().1);
    let (donor, _) = with_effect(grant, 1000000, &mut None, |effect| source.take_complete_donor(effect)).unwrap().unwrap();
    let limits = PagedImageLimits { max_bytes: 65536, max_pixels: 4, max_chunks: 4096, max_working_bytes: 65536 };
    let mut preview = OriginalPreviewDecode::new(donor, PagedRasterFormat::Png, limits);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(with_effect(denied, 1000000, &mut None, |effect| preview.advance(effect)).unwrap().is_none());
    for _ in 0..1000000 {
        if preview.is_ready() { break; }
        let receipt = with_effect(grant, 1000000, &mut None, |effect| preview.advance(effect)).unwrap().unwrap();
        assert!(receipt.fits(grant));
    }
    assert!(preview.is_ready());
    let (raster, receipt) = with_effect(grant, 1000000, &mut None, |effect| preview.take_result(effect)).unwrap().unwrap();
    assert!(receipt.fits(grant));
    assert_eq!((raster.width, raster.height), (1, 1));
    assert_eq!(raster.samples.iter().next().unwrap().to_vec(), expected);
    let (donor, decoder) = preview.into_owners();
    close_owner(donor);
    close_owner(decoder);
    let raster_owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(raster).ok().unwrap();
    let mut reduction = super::original_leaves::original_reduce::OriginalPreviewReduction::new(raster_owner, semio_framework_pixels::Orientation::NoTransforms, 256).ok().unwrap();
    for _ in 0..10000 {
        if reduction.is_ready() { break; }
        with_effect(grant, 1000000, &mut None, |effect| reduction.advance(effect)).unwrap().unwrap();
    }
    let (result, _) = with_effect(grant, 1000000, &mut None, |effect| reduction.take_result(effect)).unwrap().unwrap();
    assert_eq!(result.pixels, expected);
    let (source, buffer) = reduction.into_owners();
    close_owner(source);
    close_owner(buffer);
    let result_owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(result).ok().unwrap();
    let mut encoder = super::original_leaves::original_png::OriginalPreviewPng::new(result_owner).ok().unwrap();
    assert!(with_effect(denied, 1000000, &mut None, |effect| encoder.advance(effect)).unwrap().is_none());
    for _ in 0..10000 {
        if encoder.is_ready() { break; }
        let receipt = with_effect(grant, 1000000, &mut None, |effect| encoder.advance(effect)).unwrap().unwrap();
        assert!(receipt.fits(grant));
    }
    assert!(encoder.is_ready());
    let (png_bytes, _) = with_effect(grant, 1000000, &mut None, |effect| encoder.take_result(effect)).unwrap().unwrap();
    let mut independent = png::Decoder::new(png_bytes.as_slice()).read_info().unwrap();
    let mut decoded = vec![0; independent.output_buffer_size()];
    let info = independent.next_frame(&mut decoded).unwrap();
    assert_eq!(&decoded[..info.buffer_size()], expected.as_slice());
    let mut reference = semio_framework_pixels::png_encoding::PngRowEncoder::new(1, 1).unwrap();
    let mut exact = Vec::with_capacity(semio_framework_pixels::png_encoding::PngRowEncoder::MAXIMUM_APPEND_BYTES);
    reference.encode(&expected, 0, &mut exact).unwrap();
    assert_eq!(png_bytes, exact);
    let (source, bytes) = encoder.into_owners();
    close_owner(source);
    close_owner(bytes);
    close_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(png_bytes).ok().unwrap());
}

#[test]
fn paged_reducer_matches_neutral_png_and_upright_orientation() {
    use super::original_leaves::original_reduce::OriginalPreviewReduction;
    use semio_framework_pixels::{Orientation, PagedRaster};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let f: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let f = &f["reduction"];
    let encoded: Vec<u8> = f["png"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
    let mut oracle = png::Decoder::new(encoded.as_slice()).read_info().unwrap();
    let mut rgba = vec![0; oracle.output_buffer_size()];
    let frame = oracle.next_frame(&mut rgba).unwrap();
    rgba.truncate(frame.buffer_size());
    assert_eq!(rgba, f["rgba"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>());
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    for (name, orientation, edge) in [("upright", Orientation::NoTransforms, 2), ("rotated", Orientation::Rotate90, 2), ("rotate_full", Orientation::Rotate90, 3)] {
        let raster = PagedRaster { width: 3, height: 2, samples: rgba.chunks_exact(4).map(|p| <[u8; 4]>::try_from(p).unwrap()).collect() };
        let mut job = OriginalPreviewReduction::new(ControlledRetirement::new(raster).ok().unwrap(), orientation, edge).ok().unwrap();
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(with_effect(denied, 1000000, &mut None, |effect| job.advance(effect)).unwrap().is_none());
        for _ in 0..2 {
            let receipt = with_effect(grant, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
            assert!(receipt.fits(grant));
        }
        assert!(job.is_ready(), "the funded turn finishes every tiny preview cell");
        let (output, _) = with_effect(grant, 1000000, &mut None, |effect| job.take_result(effect)).unwrap().unwrap();
        let expected = &f[name];
        assert_eq!((output.width, output.height), (expected["width"].as_u64().unwrap() as u32, expected["height"].as_u64().unwrap() as u32));
        assert_eq!(output.pixels, expected["rgba"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>());
        let (source, buffer) = job.into_owners();
        close_owner(source);
        close_owner(buffer);
        close_owner(ControlledRetirement::new(output).ok().unwrap());
    }
}

#[test]
fn paged_reducer_limits_batch_and_honors_partial_grants() {
    use super::original_leaves::original_reduce::OriginalPreviewReduction;
    use semio_framework_pixels::{Orientation, PagedRaster};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let f: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let f = &f["batch"];
    let count = f["count"].as_u64().unwrap() as usize;
    let pixel: [u8; 4] = f["rgba"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>().try_into().unwrap();
    let raster = PagedRaster { width: count as u32, height: 1, samples: std::iter::repeat(pixel).take(count).collect() };
    let mut job = OriginalPreviewReduction::new(ControlledRetirement::new(raster).ok().unwrap(), Orientation::NoTransforms, 1).ok().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    with_effect(grant, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    let (_, one_work) = job.demand().unwrap().unwrap();
    let receipt = with_effect(grant, one_work * 2, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    assert_eq!(receipt.copied_items, 2);
    assert!(receipt.fits(grant));
    let short = RetainedCloneGrant { maximum_items: 7, ..grant };
    let receipt = with_effect(short, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    assert_eq!(receipt.copied_items, 7);
    assert!(receipt.fits(short));
    let (one, _) = job.demand().unwrap().unwrap();
    let short_copy = RetainedCloneGrant { maximum_copy_bytes: one.copy_bytes * 5, ..grant };
    let receipt = with_effect(short_copy, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    assert_eq!(receipt.copied_items, 5);
    assert!(receipt.fits(short_copy));
    let receipt = with_effect(grant, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    assert_eq!(receipt.copied_items, 256);
    assert!(receipt.fits(grant));
    let (source, output) = job.into_owners();
    close_owner(source);
    close_owner(output);
}

#[test]
fn png_blocks_deny_short_grants_and_cancel_with_owned_buffers() {
    use super::original_leaves::original_png::OriginalPreviewPng;
    use semio_framework_pixels::RasterImage;
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let input = RasterImage { width: 64, height: 64, pixels: [17, 83, 201, 255].repeat(64 * 64) };
    let mut job = OriginalPreviewPng::new(ControlledRetirement::new(input).ok().unwrap()).ok().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    with_effect(grant, 1000000, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    let (demand, work) = job.demand().unwrap().unwrap();
    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
    assert!(with_effect(short, 1000000, &mut None, |effect| job.advance(effect)).unwrap().is_none());
    assert!(with_effect(grant, work - 1, &mut None, |effect| job.advance(effect)).unwrap().is_none());
    assert_eq!(job.progress().0, 0);
    let receipt = with_effect(grant, work, &mut None, |effect| job.advance(effect)).unwrap().unwrap();
    assert!(receipt.fits(grant));
    assert_eq!(job.progress().0, work);
    let (source, output) = job.into_owners();
    close_owner(source);
    close_owner(output);
}

#[test]
fn composed_job_publishes_png_and_closes_at_partial_or_complete_stages() {
    use super::original_leaves::original_job::OriginalPreviewJob;
    use semio_framework_pixels::image_decoding::{PagedImageLimits, PagedRasterFormat};
    let f: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let bytes: Vec<u8> = f["png"]["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
    let expected: Vec<u8> = f["png"]["rgba"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
    let leaves = vec![ByteBuffer(bytes[..3].to_vec()), ByteBuffer(Vec::new()), ByteBuffer(bytes[3..].to_vec())];
    let limits = PagedImageLimits { max_bytes: 65536, max_pixels: 4, max_chunks: 4096, max_working_bytes: 65536 };
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    for cancel_after in [Some("source"), Some("orientation"), Some("decode"), Some("reduce"), Some("png"), None] {
        let mut job = OriginalPreviewJob::new(&leaves, PagedRasterFormat::Png, limits, 256);
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(with_effect(denied, 1000000, &mut None, |effect| job.advance(&leaves, effect)).unwrap().is_none());
        for turn in 0..1000000 {
            if job.is_ready() || turn >= 2 && cancel_after == Some(job.progress().0) { break; }
            let receipt = with_effect(grant, 1000000, &mut None, |effect| job.advance(&leaves, effect)).unwrap().unwrap();
            assert!(receipt.fits(grant));
        }
        if cancel_after.is_none() {
            assert!(job.is_ready());
            let (output, _) = with_effect(grant, 1000000, &mut None, |effect| job.take_result(effect)).unwrap().unwrap();
            let mut reader = png::Decoder::new(output.as_slice()).read_info().unwrap();
            let mut decoded = vec![0; reader.output_buffer_size()];
            let info = reader.next_frame(&mut decoded).unwrap();
            assert_eq!(&decoded[..info.buffer_size()], expected.as_slice());
            close_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(output).ok().unwrap());
        }
        close_composed_preview(&mut job);
    }
}

#[test]
fn composed_job_retains_failed_handoff_for_controlled_close() {
    use super::original_leaves::original_job::OriginalPreviewJob;
    use semio_framework_pixels::image_decoding::{PagedImageLimits, PagedRasterFormat};
    let f: serde_json::Value = serde_json::from_str(include_str!("🔣️original-leaves.json")).unwrap();
    let bytes = f["png"]["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
    let leaves = vec![ByteBuffer(bytes)];
    let limits = PagedImageLimits { max_bytes: 65536, max_pixels: 4, max_chunks: 4096, max_working_bytes: 65536 };
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut job = OriginalPreviewJob::new(&leaves, PagedRasterFormat::Png, limits, 0);
    let mut failed = false;
    for _ in 0..1000000 {
        match with_effect(grant, 1000000, &mut None, |effect| job.advance(&leaves, effect)) {
            Ok(Some(receipt)) => assert!(receipt.fits(grant)),
            Ok(None) => panic!("unexpected refusal"),
            Err(error) => { assert!(error.retained_progress().copied_bytes > 0); failed = true; break; }
        }
    }
    assert!(failed);
    assert!(job.demand(&leaves).unwrap().is_none());
    close_composed_preview(&mut job);
}


fn close_composed_preview(job: &mut super::original_leaves::original_job::OriginalPreviewJob) {
    use semio_framework_value::{RetainedCloneStep, RetainedWorkPoll};
    for _ in 0..1000000 {
        let Some((demand, work)) = job.close_demand(65536).unwrap() else { break };
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let poll = with_effect(g, work.max(1), &mut None, |effect| job.close_step(65536, effect)).unwrap();
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("close pending") };
        match turn.result.unwrap() { RetainedCloneStep::Progress(p) | RetainedCloneStep::Complete(p) => assert!(p.fits(g)) }
    }
    assert!(job.close_demand(65536).unwrap().is_none());
}

#[test]
fn composed_preview_uses_stored_orientation_and_rejects_bad_exif_crc() {
    use super::original_leaves::original_job::OriginalPreviewJob;
    use semio_framework_pixels::image_decoding::{PagedImageLimits, PagedRasterFormat};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️orientation-preview.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let limits = PagedImageLimits { max_bytes: 65536, max_pixels: 64, max_chunks: 8192, max_working_bytes: 1 << 20 };
    for case in fixture["cases"].as_array().unwrap() {
        let mut bytes: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
        if let Some(repetitions) = case["prefixCount"].as_u64() {
            let chunk: Vec<u8> = case["prefixChunk"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
            let at = bytes.windows(4).position(|window| window == b"eXIf").unwrap() - 4;
            bytes.splice(at..at, chunk.repeat(repetitions as usize));
        }
        let leaves: Vec<_> = bytes.chunks(7).map(|chunk| ByteBuffer(chunk.to_vec())).collect();
        let format = if case["mime"] == "image/jpeg" { PagedRasterFormat::Jpeg } else { PagedRasterFormat::Png };
        let mut job = OriginalPreviewJob::new(&leaves, format, limits, 96);
        let mut error = None;
        for _ in 0..100_000 {
            if job.is_ready() { break; }
            match with_effect(grant, 1_000_000, &mut None, |effect| job.advance(&leaves, effect)) {
                Ok(Some(receipt)) => assert!(receipt.fits(grant)),
                Ok(None) => panic!("a funded photo preparation turn did not advance"),
                Err(cause) => { error = Some(cause); break; }
            }
        }
        if case.get("rgba").is_some() {
            assert!(job.is_ready(), "preview {} failed at {:?}: {:?}", case["id"], job.progress(), error);
            let (output, _) = with_effect(grant, 1_000_000, &mut None, |effect| job.take_result(effect)).unwrap().unwrap();
            let mut reader = png::Decoder::new(output.as_slice()).read_info().unwrap();
            let mut decoded = vec![0; reader.output_buffer_size()];
            let info = reader.next_frame(&mut decoded).unwrap();
            assert_eq!(u64::from(info.width), case["width"].as_u64().unwrap());
            assert_eq!(u64::from(info.height), case["height"].as_u64().unwrap());
            let pixels = &decoded[..info.buffer_size()];
            let oracle = case["rgba"].as_array().unwrap();
            let tolerance = case["tolerance"].as_u64().unwrap() as u8;
            assert_eq!(pixels.len(), oracle.len());
            assert!(pixels.iter().zip(oracle).all(|(&actual, expected)| actual.abs_diff(expected.as_u64().unwrap() as u8) <= tolerance));
            close_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(output).ok().unwrap());
        } else {
            let error = error.unwrap();
            assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::InvalidValue);
            if let Some(message) = case["refusal"].as_str() { assert_eq!(error.message, message); }
            assert!(!job.is_ready());
        }
        close_composed_preview(&mut job);
    }
}
