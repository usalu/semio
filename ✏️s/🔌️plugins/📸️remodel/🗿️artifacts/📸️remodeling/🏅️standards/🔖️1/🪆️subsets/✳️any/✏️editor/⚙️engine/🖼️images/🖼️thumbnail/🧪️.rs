use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{self, ImageError, ImageRgba8};
use images::thumbnail::*;

fn produce(image: &ImageRgba8) -> Thumbnail {
    let mut job = ThumbnailJob::new(image).expect("valid image");
    for _ in 0..1_000_000 {
        match job.advance(37) {
            ThumbnailProgress::Working => {},
            ThumbnailProgress::Complete(thumbnail) => return thumbnail,
            ThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
    panic!("job did not finish")
}

fn independently_decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(bytes).read_info().expect("PNG header");
    let mut output = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut output).expect("PNG pixels");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, output[..info.buffer_size()].to_vec())
}

#[test]
fn fixture_matches_independent_png_decoder() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let values = |name: &str| case[name].as_array().expect(name).iter().map(|value| value.as_u64().expect("byte") as u8).collect();
        let image = ImageRgba8 { width: case["width"].as_u64().unwrap() as u32, height: case["height"].as_u64().unwrap() as u32, data: values("rgba") };
        let thumb = produce(&image);
        assert_eq!(thumb.recipe, fixture["recipe"].as_str().unwrap());
        assert_eq!(thumb.mime, fixture["mime"].as_str().unwrap());
        let descriptor = thumb.descriptor();
        assert_eq!((descriptor.width, descriptor.height, descriptor.byte_length), (thumb.width, thumb.height, thumb.bytes.len()));
        let (width, height, rgba) = independently_decode(&thumb.bytes);
        assert_eq!((width, height), (case["expectedWidth"].as_u64().unwrap() as u32, case["expectedHeight"].as_u64().unwrap() as u32));
        assert_eq!(rgba, values("expectedRgba"));
    }
}

#[test]
fn rejects_invalid_rasters_and_limits_noisy_output() {
    assert!(ThumbnailJob::new(&ImageRgba8 { width: 0, height: 1, data: vec![] }).is_err());
    assert!(ThumbnailJob::new(&ImageRgba8 { width: 2, height: 1, data: vec![0; 7] }).is_err());
    let mut image = ImageRgba8::new(300, 300);
    let mut state = 1u32;
    for byte in &mut image.data { state = state.wrapping_mul(1664525).wrapping_add(1013904223); *byte = (state >> 24) as u8; }
    let thumb = produce(&image);
    assert!(thumb.width <= 256 && thumb.height <= 256 && thumb.bytes.len() <= 65536);
    let (width, height, rgba) = independently_decode(&thumb.bytes);
    assert_eq!((width, height), (thumb.width, thumb.height));
    assert_eq!(rgba.len(), width as usize * height as usize * 4);
}

#[test]
fn budget_zero_does_not_advance() {
    let image = ImageRgba8::new(2, 2);
    let mut job = ThumbnailJob::new(&image).unwrap();
    assert!(matches!(job.advance(0), ThumbnailProgress::Working));
    assert_eq!(job.processed_pixels(), 0);
    assert!(matches!(job.advance(1), ThumbnailProgress::Working));
    assert_eq!(job.processed_pixels(), 1);
}

#[test]
fn reduction_fixture_preserves_regions_and_alpha() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let case = &fixture["reduction"];
    let width = case["width"].as_u64().unwrap() as u32;
    let height = case["height"].as_u64().unwrap() as u32;
    let colour = |name: &str| -> Vec<u8> { case[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect() };
    let mut image = ImageRgba8::new(width, height);
    let left = colour("left");
    let right = colour("right");
    for (index, pixel) in image.data.chunks_exact_mut(4).enumerate() {
        let source = if index % (width as usize) < case["splitAt"].as_u64().unwrap() as usize { &left } else { &right };
        pixel.copy_from_slice(source);
    }
    let thumb = produce(&image);
    let (w, h, rgba) = independently_decode(&thumb.bytes);
    assert_eq!((w, h), (case["expectedWidth"].as_u64().unwrap() as u32, case["expectedHeight"].as_u64().unwrap() as u32));
    assert!(rgba.chunks_exact(4).enumerate().all(|(index, pixel)| pixel == if index < w as usize / 2 { &left[..] } else { &right[..] }));
}

#[test]
fn step_size_is_capped_even_when_caller_requests_more() {
    let image = ImageRgba8::new(100, 100);
    let mut job = ThumbnailJob::new(&image).unwrap();
    assert!(matches!(job.advance(usize::MAX), ThumbnailProgress::Working));
    assert_eq!(job.processed_pixels(), THUMBNAIL_PIXELS_PER_STEP);
}

#[test]
fn transparent_pixels_do_not_tint_neighbouring_opaque_pixels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let case = &fixture["alphaBlend"];
    let bytes = |name| -> Vec<u8> { case[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect() };
    let mut image = ImageRgba8::new(case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32);
    for (pixel, value) in image.data.iter_mut().zip(bytes("alternatingRgba").into_iter().cycle()) { *pixel = value; }
    let (_, _, rgba) = independently_decode(&produce(&image).bytes);
    let expected = bytes("expectedRgba");
    assert!(rgba.chunks_exact(4).all(|pixel| pixel == expected.as_slice()));
}

#[test]
fn owned_job_survives_its_creator() {
    let mut job = ThumbnailJob::owned(ImageRgba8 { width: 1, height: 1, data: vec![30, 60, 90, 255] }).expect("owned image");
    loop {
        match job.advance(1) {
            ThumbnailProgress::Working => {},
            ThumbnailProgress::Complete(thumb) => {
                assert_eq!(independently_decode(&thumb.bytes).2, [30, 60, 90, 255]);
                break;
            }
            ThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
}

#[test]
fn prepared_photo_reuses_its_raster_for_owned_thumbnail_work() {
    let source = ImageRgba8 { width: 2, height: 1, data: vec![255, 0, 0, 255, 0, 0, 255, 128] };
    let bytes = images::encode_png(&source).expect("photo");
    let (photo, raster) = images::prepare_photo_with_raster(bytes.clone(), "image/png", 256, 65_536).expect("prepared");
    assert_eq!(photo.bytes, bytes);
    assert_eq!(raster, source);
    let mut job = ThumbnailJob::owned(raster).expect("owned thumbnail");
    loop {
        match job.advance(4096) {
            ThumbnailProgress::Working => {},
            ThumbnailProgress::Complete(thumb) => {
                let (width, height, pixels) = independently_decode(&thumb.bytes);
                assert_eq!((width, height), (photo.width, photo.height));
                assert_eq!(pixels, source.data);
                break;
            }
            ThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
}

#[test]
fn prepared_photo_raster_matches_reduced_stored_png() {
    let source = ImageRgba8 { width: 4, height: 2, data: [255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 128, 0, 0, 255, 128].repeat(2) };
    let bytes = images::encode_png(&source).expect("photo");
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 2, 65_536).expect("prepared");
    assert_eq!((photo.width, photo.height), (2, 1));
    let (width, height, rgba) = independently_decode(&photo.bytes);
    assert_eq!((width, height), (raster.width, raster.height));
    assert_eq!(rgba, raster.data);
}

#[derive(Clone, Copy)]
enum Birth { Accumulators, Pixels, Png }

fn fund_stage(job: &mut PhotoThumbnailJob, birth: Birth, maximum_capacity: Option<usize>) -> (semio_framework_value::RetainedCloneStep, Option<usize>, u128) {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let demand = match birth {
        Birth::Accumulators => job.accumulator_birth_demand(),
        Birth::Pixels => job.pixel_birth_demand(),
        Birth::Png => job.png_output_birth_demand(),
    };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: maximum_capacity.unwrap_or(demand.capacity_bytes), maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let mut actual = None;
    let poll = retirement_effect::run(grant, |effect| {
        let result = match birth {
            Birth::Accumulators => job.fund_accumulators(effect),
            Birth::Pixels => job.fund_pixels(effect),
            Birth::Png => job.fund_png_output(effect),
        };
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("birth pending") };
    (turn.result.expect("birth"), actual, turn.work)
}

fn advance_stage(job: &mut PhotoThumbnailJob, budget: usize) -> PhotoThumbnailProgress {
    let progress = job.advance(budget);
    let birth = match progress {
        PhotoThumbnailProgress::NeedsAccumulators => Birth::Accumulators,
        PhotoThumbnailProgress::NeedsPixels => Birth::Pixels,
        PhotoThumbnailProgress::NeedsPngOutput => Birth::Png,
        other => return other,
    };
    assert!(matches!(fund_stage(job, birth, None).0, semio_framework_value::RetainedCloneStep::Complete(_)));
    PhotoThumbnailProgress::Working
}

#[test]
fn staged_photo_and_thumbnail_finish_together() {
    let source = ImageRgba8 { width: 1, height: 1, data: vec![13, 27, 44, 255] };
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes.clone(), "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    assert!(matches!(advance_stage(&mut job, 1), PhotoThumbnailProgress::Working));
    loop {
        match advance_stage(&mut job, 1) {
            PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
            PhotoThumbnailProgress::Complete(prepared) => {
                assert_eq!(prepared.photo.bytes, bytes);
                assert_eq!(independently_decode(&prepared.thumbnail.bytes).2, source.data);
                break;
            }
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
}

#[test]
fn staged_dispatch_only_binds_after_completion_and_cancel_drops_work() {
    let source = ImageRgba8::new(100, 100);
    let bytes = images::encode_png(&source).unwrap();
    let make = || {
        let (photo, raster) = images::prepare_photo_with_raster(bytes.clone(), "image/png", 256, 65_536).unwrap();
        PhotoThumbnailJob::new(photo, raster).unwrap()
    };
    let mut commits = 0;
    let mut cancelled = Some(make());
    for _ in 0..2 { assert!(matches!(advance_stage(cancelled.as_mut().unwrap(), 100), PhotoThumbnailProgress::Working)); }
    drain_retirement(cancelled.take().unwrap().into_retirement().unwrap_or_else(|(error, _)| panic!("retirement unsupported: {error}")));
    assert_eq!(commits, 0);
    let mut completed = make();
    let mut turns = 0;
    loop {
        turns += 1;
        match advance_stage(&mut completed, 100) {
            PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
            PhotoThumbnailProgress::Complete(prepared) => {
                assert_eq!(prepared.photo.bytes, bytes);
                assert!(prepared.thumbnail.bytes.len() <= THUMBNAIL_BYTES_MAX);
                commits += 1;
                break;
            }
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
    assert!(turns > 2);
    assert_eq!(commits, 1);
}

mod retirement_effect {
    use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
    use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, ValueError};

    struct Producer;
    impl OriginalWorkRecipient for Producer {
        type Context<'turn, 'source> = () where 'source: 'turn;
        fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
        fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
        fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn {
            quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= 1 << 20)))
        }
        fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
        fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    }

    pub fn run<T, E>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<T, E>) -> RetainedWorkPoll<T, E> {
        run_limited(grant, 1 << 20, operation)
    }

    pub fn run_limited<T, E>(grant: RetainedCloneGrant, limit: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<T, E>) -> RetainedWorkPoll<T, E> {
        let mut authority = OriginalWorkAuthority::new(Producer);
        authority.with_loan(&mut (), |loan| {
            let mut loan = loan.reborrow();
            let mut work = OriginalWork::empty();
            work.recipient = Some(&mut loan);
            let mut action = None;
            let mut proof = None;
            assert_eq!(work.prepare_for_action(1 << 20, &mut action).unwrap(), Some(true));
            let mut receipt = None;
            work.issue_performed_for_action(action, &mut receipt).unwrap();
            let mut actual = None;
            let output = {
                let mut effect = RetainedAllocationEffect::new(grant, limit, &mut actual, receipt.as_mut().unwrap());
                operation(&mut effect)
            };
            let performed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
            work.claim_performed_for_action(action, &mut receipt).unwrap();
            if performed == 0 { work.cancel_for_action(&mut action).unwrap(); }
            else {
                let mut partial = None;
                assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap());
                assert_eq!(partial.take().unwrap().total(), performed);
                assert!(work.commit_for_action(performed, action, &mut proof).unwrap());
                work.finish_for_action(&mut proof, &mut action).unwrap();
            }
            output
        }).unwrap()
    }
}

fn drain_retirement<T: semio_framework_value::RetireOwned>(mut owner: semio_framework_value::retirement::controlled::ControlledRetirement<T>) {
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
    for _ in 0..1_000_000 {
        if owner.terminal_is_empty() { return; }
        let body = 65_536;
        let demand = owner.next_demand(body).expect("close demand");
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let poll = retirement_effect::run(grant, |effect| owner.step(body, effect));
        let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll else { panic!("close turn pending") };
        let result = turn.result.expect("close step");
        match result {
            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => assert!(progress.fits(grant)),
        }
    }
    panic!("retirement did not finish");
}

#[test]
fn staged_job_retires_owned_buffers_before_and_after_encode() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let law = &fixture["retirement"];
    for case in law["cases"].as_array().unwrap() {
        let advances = case["turns"].as_u64().unwrap();
        let image = ImageRgba8::new(law["width"].as_u64().unwrap() as u32, law["height"].as_u64().unwrap() as u32);
        let bytes = images::encode_png(&image).unwrap();
        let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
        let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
        let mut output = None;
        for _ in 0..advances {
            match advance_stage(&mut job, law["budget"].as_u64().unwrap() as usize) {
                PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
                PhotoThumbnailProgress::Complete(prepared) => { output = Some(prepared); break; },
                PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
            }
        }
        assert_eq!(output.is_some(), case["complete"].as_bool().unwrap(), "{}", case["name"]);
        let owner = job.into_retirement().unwrap_or_else(|(error, _)| panic!("retirement unsupported: {error}"));
        drain_retirement(owner);
        if let Some(prepared) = output { drain_retirement(prepared.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}"))); }
    }
}

#[test]
fn completed_photo_and_thumbnail_are_retired_with_their_own_owner() {
    let source = ImageRgba8::new(4, 4);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    let prepared = loop {
        match advance_stage(&mut job, 32) {
            PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
            PhotoThumbnailProgress::Complete(prepared) => break prepared,
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("job close: {error}")));
    drain_retirement(prepared.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}

#[test]
fn rejected_staging_returns_both_owned_inputs() {
    let source = ImageRgba8::new(1, 1);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, _) = images::prepare_photo_with_raster(bytes.clone(), "image/png", 256, 65_536).unwrap();
    let raster = ImageRgba8::new(2, 1);
    let (error, returned_photo, returned_raster) = match PhotoThumbnailJob::new(photo, raster) {
        Ok(_) => panic!("mismatched raster was accepted"),
        Err(refusal) => refusal,
    };
    assert!(matches!(error, ImageError::Dimensions));
    assert_eq!(returned_photo.bytes, bytes);
    assert_eq!((returned_raster.width, returned_raster.height), (2, 1));
}

#[test]
fn retirement_denied_without_a_grant_keeps_ownership() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let source = ImageRgba8::new(4, 4);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut owner = PhotoThumbnailJob::new(photo, raster).unwrap().into_retirement().unwrap_or_else(|(error, _)| panic!("retirement unsupported: {error}"));
    let demand = owner.next_demand(65_536).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 65_536, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let poll = retirement_effect::run(grant, |effect| owner.step(65_536, effect));
    assert!(matches!(poll, semio_framework_value::RetainedWorkPoll::Complete(_)));
    assert!(owner.original_is_untouched());
    drain_retirement(owner);
}

#[test]
fn stage_reports_retained_capacity_until_output_transfer() {
    let source = ImageRgba8::new(4, 4);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let retained_inputs = photo.bytes.capacity() + photo.mime.capacity() + raster.data.capacity();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    assert!(job.retained_capacity_bytes() >= retained_inputs);
    let output = loop {
        match advance_stage(&mut job, 100) {
            PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
            PhotoThumbnailProgress::Complete(output) => break output,
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    assert!(job.retained_capacity_bytes() >= 4 * 4 * 4);
    assert!(output.retained_capacity_bytes() >= output.photo.bytes.len() + output.thumbnail.bytes.len());
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("job close: {error}")));
    drain_retirement(output.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}

#[test]
fn oversized_backing_is_refused_without_losing_inputs() {
    let source = ImageRgba8::new(1, 1);
    let bytes = images::encode_png(&source).unwrap();
    let (mut photo, raster) = images::prepare_photo_with_raster(bytes.clone(), "image/png", 256, 65_536).unwrap();
    let mut oversized = Vec::with_capacity(images::MAX_JPEG_COMPRESSED_BYTES * 2 + 1);
    oversized.extend_from_slice(&photo.bytes);
    photo.bytes = oversized;
    let (error, photo, raster) = match PhotoThumbnailJob::new(photo, raster) {
        Ok(_) => panic!("oversized backing was admitted"),
        Err(refusal) => refusal,
    };
    assert!(matches!(error, ImageError::Dimensions));
    assert_eq!(photo.bytes, bytes);
    assert_eq!((raster.width, raster.height), (1, 1));
}

#[test]
fn png_output_birth_requires_original_capacity_grant_and_is_reused() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let source = ImageRgba8::new(4, 4);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    let demand = job.png_output_birth_demand();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    assert_eq!(demand.capacity_bytes, fixture["outputBirth"]["capacityBytes"].as_u64().unwrap() as usize);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let before = job.retained_capacity_bytes();
    let mut actual = None;
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_capacity_bytes: fixture["outputBirth"]["deniedCapacityBytes"].as_u64().unwrap() as usize, ..grant }, |effect| {
        let result = job.fund_png_output(effect);
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("birth denial pending") };
    assert!(matches!(denied.result.unwrap(), RetainedCloneStep::Progress(progress) if progress == Default::default()));
    assert!(actual.is_none());
    assert_eq!(job.retained_capacity_bytes(), before);
    let admitted = retirement_effect::run(grant, |effect| {
        let result = job.fund_png_output(effect);
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(admitted) = admitted else { panic!("birth admission pending") };
    let RetainedCloneStep::Complete(progress) = admitted.result.unwrap() else { panic!("birth did not complete") };
    assert_eq!(actual, Some(progress.retained_capacity_bytes));
    assert_eq!(job.retained_capacity_bytes() - before, progress.retained_capacity_bytes);
    assert_eq!(job.png_output_birth_demand().capacity_bytes, 0);
    actual = None;
    let repeated = retirement_effect::run(RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant }, |effect| {
        let result = job.fund_png_output(effect);
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(repeated) = repeated else { panic!("repeated birth pending") };
    assert!(matches!(repeated.result.unwrap(), RetainedCloneStep::Complete(progress) if progress == Default::default()));
    assert!(actual.is_none());
    let output = loop {
        match job.advance(100) {
            PhotoThumbnailProgress::Working => {},
            PhotoThumbnailProgress::NeedsAccumulators => { assert!(matches!(fund_stage(&mut job, Birth::Accumulators, None).0, RetainedCloneStep::Complete(_))); },
            PhotoThumbnailProgress::NeedsPixels => { assert!(matches!(fund_stage(&mut job, Birth::Pixels, None).0, RetainedCloneStep::Complete(_))); },
            PhotoThumbnailProgress::NeedsPngOutput => panic!("funded output was not retained"),
            PhotoThumbnailProgress::Complete(output) => break output,
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    assert_eq!(output.thumbnail.bytes.capacity(), progress.retained_capacity_bytes);
    assert_eq!(independently_decode(&output.thumbnail.bytes).0, 4);
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("job close: {error}")));
    drain_retirement(output.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}

#[test]
fn denied_png_birth_leaves_stage_available_for_controlled_cancel() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let source = ImageRgba8::new(4, 4);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    loop {
        match job.advance(100) {
            PhotoThumbnailProgress::Working => {},
            PhotoThumbnailProgress::NeedsAccumulators => { assert!(matches!(fund_stage(&mut job, Birth::Accumulators, None).0, RetainedCloneStep::Complete(_))); },
            PhotoThumbnailProgress::NeedsPixels => { assert!(matches!(fund_stage(&mut job, Birth::Pixels, None).0, RetainedCloneStep::Complete(_))); },
            PhotoThumbnailProgress::NeedsPngOutput => break,
            PhotoThumbnailProgress::Complete(_) => panic!("stage bypassed funding"),
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
    let demand = job.png_output_birth_demand();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let poll = retirement_effect::run(grant, |effect| {
        let result = job.fund_png_output(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("birth denial pending") };
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(progress) if progress == Default::default()));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPngOutput));
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
}

#[test]
fn accumulator_and_pixel_births_require_grants_and_retire() {
    use semio_framework_value::RetainedCloneStep;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let law = &fixture["intermediateBirth"];
    let source = ImageRgba8::new(law["width"].as_u64().unwrap() as u32, law["height"].as_u64().unwrap() as u32);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsAccumulators));
    let expected = law["accumulatorCapacityBytes"].as_u64().unwrap() as usize;
    assert_eq!(job.accumulator_birth_demand().capacity_bytes, expected);
    let before = job.retained_capacity_bytes();
    let (denied, actual, work) = fund_stage(&mut job, Birth::Accumulators, Some(expected - 1));
    assert!(matches!(denied, RetainedCloneStep::Progress(progress) if progress == Default::default()));
    assert_eq!((actual, work, job.retained_capacity_bytes()), (None, 0, before));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsAccumulators));
    let (funded, actual, work) = fund_stage(&mut job, Birth::Accumulators, None);
    let RetainedCloneStep::Complete(progress) = funded else { panic!("accumulator birth pending") };
    assert_eq!((actual, work), (Some(progress.retained_capacity_bytes), 1));
    assert_eq!(job.retained_capacity_bytes() - before, progress.retained_capacity_bytes);
    assert!(matches!(fund_stage(&mut job, Birth::Accumulators, Some(0)).0, RetainedCloneStep::Complete(progress) if progress == Default::default()));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::Working));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::Working));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPixels));
    let expected = law["pixelCapacityBytes"].as_u64().unwrap() as usize;
    assert_eq!(job.pixel_birth_demand().capacity_bytes, expected);
    let before = job.retained_capacity_bytes();
    let (denied, actual, work) = fund_stage(&mut job, Birth::Pixels, Some(expected - 1));
    assert!(matches!(denied, RetainedCloneStep::Progress(progress) if progress == Default::default()));
    assert_eq!((actual, work, job.retained_capacity_bytes()), (None, 0, before));
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPixels));
    let (funded, actual, work) = fund_stage(&mut job, Birth::Pixels, None);
    let RetainedCloneStep::Complete(progress) = funded else { panic!("pixel birth pending") };
    assert_eq!((actual, work), (Some(progress.retained_capacity_bytes), 1));
    assert_eq!(job.retained_capacity_bytes() - before, progress.retained_capacity_bytes);
    let output = loop {
        match advance_stage(&mut job, 100) {
            PhotoThumbnailProgress::Working | PhotoThumbnailProgress::NeedsAccumulators | PhotoThumbnailProgress::NeedsPixels | PhotoThumbnailProgress::NeedsPngOutput => {},
            PhotoThumbnailProgress::Complete(output) => break output,
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    let (width, height, rgba) = independently_decode(&output.thumbnail.bytes);
    assert_eq!((width, height), (4, 4));
    assert_eq!(rgba, vec![0; 64]);
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("job close: {error}")));
    drain_retirement(output.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}

#[test]
fn accumulator_initialization_is_bounded_and_cancelable() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let source = ImageRgba8::new(256, 256);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    assert!(matches!(job.advance(usize::MAX), PhotoThumbnailProgress::NeedsAccumulators));
    assert!(matches!(fund_stage(&mut job, Birth::Accumulators, None).0, RetainedCloneStep::Complete(_)));
    let (demand, units) = job.raster_step_demand(usize::MAX).unwrap();
    assert_eq!(units, THUMBNAIL_PIXELS_PER_STEP as u64);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let poll = retirement_effect::run(grant, |effect| {
        let result = job.advance_raster_with_effect(usize::MAX, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("initialization pending") };
    let Some(RetainedCloneStep::Progress(progress)) = turn.result.unwrap() else { panic!("initialization refused") };
    assert_eq!((turn.work, progress.copied_bytes), (u128::from(units), demand.copy_bytes));
    assert_eq!(job.initialized_accumulator_cells(), THUMBNAIL_PIXELS_PER_STEP);
    assert_eq!(job.processed_pixels(), 0);
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
}

#[test]
fn denied_intermediate_births_preserve_cancellable_owners() {
    use semio_framework_value::RetainedCloneStep;
    for birth in [Birth::Accumulators, Birth::Pixels] {
        let source = ImageRgba8::new(4, 4);
        let bytes = images::encode_png(&source).unwrap();
        let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
        let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
        if matches!(birth, Birth::Pixels) {
            assert!(matches!(fund_stage(&mut job, Birth::Accumulators, None).0, RetainedCloneStep::Complete(_)));
            assert!(matches!(job.advance(100), PhotoThumbnailProgress::Working));
            assert!(matches!(job.advance(100), PhotoThumbnailProgress::Working));
            assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPixels));
        }
        let before = job.retained_capacity_bytes();
        let (denied, actual, work) = fund_stage(&mut job, birth, Some(0));
        assert!(matches!(denied, RetainedCloneStep::Progress(progress) if progress == Default::default()));
        assert_eq!((actual, work, job.retained_capacity_bytes()), (None, 0, before));
        drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
    }
}

#[test]
fn raster_steps_obey_original_work_and_copy_grants() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let law = &fixture["rasterWork"];
    let source = ImageRgba8::new(law["width"].as_u64().unwrap() as u32, law["height"].as_u64().unwrap() as u32);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    assert!(job.raster_step_demand(100).is_none());
    assert!(matches!(fund_stage(&mut job, Birth::Accumulators, None).0, RetainedCloneStep::Complete(_)));
    let (demand, units) = job.raster_step_demand(100).unwrap();
    assert_eq!(demand.copy_bytes, law["initCopiedBytes"].as_u64().unwrap() as usize);
    assert_eq!(units, law["items"].as_u64().unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let mut actual = None;
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
        let result = job.advance_raster_with_effect(100, effect);
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("raster denial pending") };
    assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!((denied.work, actual, job.initialized_accumulator_cells()), (0, None, 0));
    let work_denied = retirement_effect::run_limited(grant, units - 1, |effect| {
        let result = job.advance_raster_with_effect(100, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(work_denied) = work_denied else { panic!("work denial pending") };
    assert!(matches!(work_denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!((work_denied.work, job.initialized_accumulator_cells()), (0, 0));
    let admitted = retirement_effect::run(grant, |effect| {
        let result = job.advance_raster_with_effect(100, effect);
        actual = *effect.actual();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(admitted) = admitted else { panic!("raster step pending") };
    let Some(RetainedCloneStep::Progress(progress)) = admitted.result.unwrap() else { panic!("raster initialization did not advance") };
    assert_eq!((admitted.work, actual, progress.copied_bytes, job.initialized_accumulator_cells()), (u128::from(units), None, demand.copy_bytes, units as usize));
    let (demand, units) = job.raster_step_demand(100).unwrap();
    assert_eq!(demand.copy_bytes, law["pixelCopiedBytes"].as_u64().unwrap() as usize);
    let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
    let poll = retirement_effect::run(grant, |effect| {
        let result = job.advance_raster_with_effect(100, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("source step pending") };
    let Some(RetainedCloneStep::Progress(progress)) = turn.result.unwrap() else { panic!("source step did not advance") };
    assert_eq!((turn.work, progress.copied_bytes, job.processed_pixels()), (u128::from(units), demand.copy_bytes, units as usize));
    assert!(job.raster_step_demand(100).is_none());
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPixels));
    assert!(matches!(fund_stage(&mut job, Birth::Pixels, None).0, RetainedCloneStep::Complete(_)));
    let (demand, units) = job.raster_step_demand(100).unwrap();
    assert_eq!(demand.copy_bytes, law["pixelCopiedBytes"].as_u64().unwrap() as usize);
    let poll = retirement_effect::run(grant, |effect| {
        let result = job.advance_raster_with_effect(100, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("pixel step pending") };
    let Some(RetainedCloneStep::Progress(progress)) = turn.result.unwrap() else { panic!("pixel step did not advance") };
    assert_eq!((turn.work, progress.copied_bytes), (u128::from(units), demand.copy_bytes));
    assert!(job.raster_step_demand(100).is_none());
    assert!(matches!(job.advance(100), PhotoThumbnailProgress::NeedsPngOutput));
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
}

#[test]
fn nonterminal_png_block_obeys_effect_grants_and_cancels() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let law = &fixture["pngWork"];
    let source = ImageRgba8::new(law["width"].as_u64().unwrap() as u32, law["height"].as_u64().unwrap() as u32);
    let bytes = images::encode_png(&source).unwrap();
    let (photo, raster) = images::prepare_photo_with_raster(bytes, "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    loop {
        match job.advance(4096) {
            PhotoThumbnailProgress::Working => {},
            PhotoThumbnailProgress::NeedsAccumulators => { fund_stage(&mut job, Birth::Accumulators, None); },
            PhotoThumbnailProgress::NeedsPixels => { fund_stage(&mut job, Birth::Pixels, None); },
            PhotoThumbnailProgress::NeedsPngOutput => break,
            PhotoThumbnailProgress::Complete(_) => panic!("PNG funding bypassed"),
            PhotoThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    }
    fund_stage(&mut job, Birth::Png, None);
    let (demand, units) = job.png_step_demand().expect("nonterminal block");
    assert_eq!((demand.copy_bytes, units), (law["copyBudget"].as_u64().unwrap() as usize, law["workUnits"].as_u64().unwrap()));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let before = job.retained_capacity_bytes();
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
        let result = job.advance_png_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denial pending") };
    assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!((denied.work, job.retained_capacity_bytes()), (0, before));
    let admitted = retirement_effect::run(grant, |effect| {
        let result = job.advance_png_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(admitted) = admitted else { panic!("block pending") };
    let Some(RetainedCloneStep::Progress(progress)) = admitted.result.unwrap() else { panic!("block refused") };
    assert_eq!(admitted.work, u128::from(units));
    assert!(progress.copied_bytes > 0 && progress.copied_bytes <= demand.copy_bytes);
    assert_eq!(job.retained_capacity_bytes(), before);
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
}

#[test]
fn final_png_and_output_transfer_require_grants_and_decode_independently() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
    let case = &fixture["cases"][1];
    let expected: Vec<u8> = case["expectedRgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let source = ImageRgba8 { width: 3, height: 1, data: expected.clone() };
    let (photo, raster) = images::prepare_photo_with_raster(images::encode_png(&source).unwrap(), "image/png", 256, 65_536).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    loop {
        match job.advance(4096) {
            PhotoThumbnailProgress::Working => {},
            PhotoThumbnailProgress::NeedsAccumulators => { fund_stage(&mut job, Birth::Accumulators, None); },
            PhotoThumbnailProgress::NeedsPixels => { fund_stage(&mut job, Birth::Pixels, None); },
            PhotoThumbnailProgress::NeedsPngOutput => break,
            _ => panic!("unexpected preparation state"),
        }
    }
    fund_stage(&mut job, Birth::Png, None);
    let (demand, units) = job.png_step_demand().unwrap();
    assert_eq!(units, fixture["pngWork"]["finalRowWorkUnits"].as_u64().unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = retirement_effect::run(grant, |effect| {
        let result = job.advance_png_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("PNG pending") };
    assert!(matches!(turn.result.unwrap(), Some(RetainedCloneStep::Complete(_))));
    assert_eq!(turn.work, u128::from(units));
    let (demand, _) = job.output_transfer_demand().unwrap();
    let transfer = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..transfer }, |effect| {
        let result = job.take_output_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("transfer pending") };
    assert!(denied.result.unwrap().is_none());
    assert_eq!(denied.work, 0);
    let done = retirement_effect::run(transfer, |effect| {
        let result = job.take_output_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(done) = done else { panic!("transfer pending") };
    let (output, progress) = done.result.unwrap().expect("funded output");
    assert_eq!((done.work, progress.copied_bytes), (1, demand.copy_bytes));
    assert_eq!(independently_decode(&output.thumbnail.bytes), (3, 1, expected));
    assert!(job.output_transfer_demand().is_none());
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    drain_retirement(output.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}

#[test]
fn funded_png_retry_matches_direct_producer() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let mut source = ImageRgba8::new(256, 256);
    let mut state = 1u32;
    for byte in &mut source.data { state = state.wrapping_mul(1664525).wrapping_add(1013904223); *byte = (state >> 24) as u8; }
    let expected = produce(&source);
    assert!(expected.width < 256);
    let (photo, raster) = images::prepare_photo_with_raster(images::encode_png(&source).unwrap(), "image/png", 256, 1_048_576).unwrap();
    let mut job = PhotoThumbnailJob::new(photo, raster).unwrap();
    fund_stage(&mut job, Birth::Accumulators, None);
    fund_stage(&mut job, Birth::Pixels, None);
    fund_stage(&mut job, Birth::Png, None);
    for _ in 0..1000 {
        let raster = job.raster_step_demand(4096);
        let png = job.png_step_demand();
        if job.output_transfer_demand().is_some() { break; }
        let (demand, _) = raster.or(png).expect("funded work");
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let turn = retirement_effect::run(grant, |effect| {
            let result = if raster.is_some() { job.advance_raster_with_effect(4096, effect) } else { job.advance_png_with_effect(effect) };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("work pending") };
        assert!(turn.result.unwrap().is_some());
        assert!(turn.work > 0);
    }
    let (demand, _) = job.output_transfer_demand().expect("PNG completed");
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let done = retirement_effect::run(grant, |effect| {
        let result = job.take_output_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(done) = done else { panic!("transfer pending") };
    let (output, _) = done.result.unwrap().expect("funded output");
    assert_eq!(independently_decode(&output.thumbnail.bytes), independently_decode(&expected.bytes));
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    drain_retirement(output.into_retirement().unwrap_or_else(|(error, _)| panic!("output close: {error}")));
}
