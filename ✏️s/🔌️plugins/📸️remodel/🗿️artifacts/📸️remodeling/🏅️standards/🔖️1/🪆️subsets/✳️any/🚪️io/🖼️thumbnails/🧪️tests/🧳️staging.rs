use super::*;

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
fn owned_hash_refuses_without_losing_input_and_transfers_exact_bytes() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    let pixels: Vec<u8> = fixture["pixels"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let mut bytes = Vec::new();
    { let mut encoder = png::Encoder::new(&mut bytes, width, height); encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight); let mut writer = encoder.write_header().unwrap(); writer.write_image_data(&pixels).unwrap(); }
    let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width, height, bytes };
    let mut cancelled = match ThumbnailStaging::new(THUMBNAIL_RECIPE, "image/png", ThumbnailStagingInput { source_content_id: input.source_content_id.clone(), width, height, bytes: input.bytes.clone() }) { Ok(job) => job, Err(_) => panic!("cancel setup") };
    let (demand, _) = cancelled.hash_demand(1).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = retirement_effect::run(grant, |effect| {
        let result = cancelled.hash_with_effect(1, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("cancel hash pending") };
    assert!(matches!(turn.result.unwrap(), Some(RetainedCloneStep::Progress(_))));
    drain_retirement(cancelled.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
    let pointer = input.bytes.as_ptr();
    let (_, input) = match ThumbnailStaging::new("other", "image/png", input) { Ok(_) => panic!("wrong recipe accepted"), Err(result) => result };
    assert_eq!(input.bytes.as_ptr(), pointer);
    let mut job = match ThumbnailStaging::new(THUMBNAIL_RECIPE, "image/png", input) { Ok(job) => job, Err(_) => panic!("valid PNG refused") };
    let (demand, _) = job.hash_demand(4096).unwrap();
    assert!(demand.copy_bytes <= fixture["ownedHashMaxBytes"].as_u64().unwrap() as usize);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
        let result = job.hash_with_effect(4096, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("hash pending") };
    assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!(denied.work, 0);
    while let Some((demand, units)) = job.hash_demand(4096) {
        let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
        let turn = retirement_effect::run(grant, |effect| {
            let result = job.hash_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("hash pending") };
        assert!(turn.result.unwrap().is_some());
        assert_eq!(turn.work, u128::from(units));
    }
    let (demand, _) = job.transfer_demand().unwrap();
    let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
        let result = job.take_hashed_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("transfer pending") };
    assert!(denied.result.unwrap().is_none());
    assert_eq!(denied.work, 0);
    let transfer = retirement_effect::run(grant, |effect| {
        let result = job.take_hashed_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(transfer) = transfer else { panic!("transfer pending") };
    let (hashed, _) = transfer.result.unwrap().unwrap();
    let (input, digest) = hashed.parts();
    assert_eq!(input.bytes.as_ptr(), pointer);
    let mut independently_hashed = RemodelingContentDigest::default(); independently_hashed.record(&input.bytes);
    assert_eq!(digest, independently_hashed);
    let mut reader = png::Decoder::new(input.bytes.as_slice()).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!((info.width, info.height), (width, height));
    assert_eq!(&rgba[..info.buffer_size()], pixels);
    drop(reader);
    assert!(job.transfer_demand().is_none());
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    let mut envelope = ThumbnailPngEnvelope::new(hashed);
    let (demand, _) = envelope.validation_demand(4096).unwrap();
    let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
        let result = envelope.validate_with_effect(4096, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("validation pending") };
    assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!(denied.work, 0);
    while let Some((demand, units)) = envelope.validation_demand(4096) {
        assert!(demand.copy_bytes <= fixture["pngValidationMaxBytes"].as_u64().unwrap() as usize);
        let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
        let turn = retirement_effect::run(grant, |effect| {
            let result = envelope.validate_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("validation pending") };
        assert!(turn.result.unwrap().is_some());
        assert_eq!(turn.work, u128::from(units));
    }
    let (input, _) = envelope.validated_parts().expect("envelope validated");
    assert_eq!(input.bytes.as_ptr(), pointer);
    assert!(envelope.leaf_ack_demand(0).is_none());
    let (demand, _) = envelope.leaf_demand().unwrap();
    let loan_grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
    let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..loan_grant }, |effect| {
        let result = envelope.lend_leaf_with_effect(effect).map(|loan| loan.is_some());
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("loan pending") };
    assert!(!denied.result.unwrap());
    assert_eq!(denied.work, 0);
    for _ in 0..2 {
        let turn = retirement_effect::run(loan_grant, |effect| {
            let result = envelope.lend_leaf_with_effect(effect).map(|loan| loan.map(|(loan, _)| (loan.index, loan.count, loan.bytes.as_ptr(), loan.bytes.len())));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("loan pending") };
        let (index, count, ptr, length) = turn.result.unwrap().unwrap();
        assert_eq!((index, count, ptr), (0, 1, pointer));
        assert!(length <= fixture["candidateLeafMaxBytes"].as_u64().unwrap() as usize);
    }
    let (demand, _) = envelope.leaf_ack_demand(0).unwrap();
    let ack_grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..loan_grant };
    let stale = retirement_effect::run(ack_grant, |effect| {
        let result = envelope.acknowledge_leaf_with_effect(1, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(stale) = stale else { panic!("ack pending") };
    assert!(stale.result.is_err());
    let denied = retirement_effect::run_limited(ack_grant, 0, |effect| {
        let result = envelope.acknowledge_leaf_with_effect(0, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("ack pending") };
    assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
    assert_eq!(denied.work, 0);
    let accepted = retirement_effect::run(ack_grant, |effect| {
        let result = envelope.acknowledge_leaf_with_effect(0, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(accepted) = accepted else { panic!("ack pending") };
    assert!(matches!(accepted.result.unwrap(), Some(RetainedCloneStep::Complete(_))));
    assert!(envelope.leaf_demand().is_none());
    drain_retirement(envelope.into_retirement().unwrap_or_else(|(error, _)| panic!("envelope close: {error}")));
}

#[test]
fn producer_output_enters_owned_custody_without_copying() {
    use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{ImageRgba8, thumbnail::{ThumbnailJob, ThumbnailProgress}};
    let source = ImageRgba8 { width: 1, height: 1, data: vec![30, 60, 90, 255] };
    let mut producer = ThumbnailJob::new(&source).unwrap();
    let thumbnail = loop {
        match producer.advance(4096) {
            ThumbnailProgress::Working => {},
            ThumbnailProgress::Complete(output) => break output,
            ThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    let pointer = thumbnail.bytes.as_ptr();
    let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width: thumbnail.width, height: thumbnail.height, bytes: thumbnail.bytes };
    assert_eq!(input.bytes.as_ptr(), pointer);
    let job = match ThumbnailStaging::new(thumbnail.recipe, thumbnail.mime, input) { Ok(job) => job, Err(_) => panic!("producer output refused") };
    assert!(job.hash_demand(4096).is_some());
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
}

#[test]
fn checksum_corruption_is_refused_and_the_owner_can_close() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let mut bytes = Vec::new();
    { let mut encoder = png::Encoder::new(&mut bytes, 1, 1); encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight); let mut writer = encoder.write_header().unwrap(); writer.write_image_data(&[10, 20, 30, 255]).unwrap(); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let last = bytes.len() - 1; bytes[last] ^= fixture["invalidTrailerXor"].as_u64().unwrap() as u8;
    let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width: 1, height: 1, bytes };
    let mut job = match ThumbnailStaging::new(THUMBNAIL_RECIPE, "image/png", input) { Ok(job) => job, Err(_) => panic!("header refused") };
    while let Some((demand, _)) = job.hash_demand(4096) {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let turn = retirement_effect::run(grant, |effect| {
            let result = job.hash_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("hash pending") };
        turn.result.unwrap();
    }
    let (demand, _) = job.transfer_demand().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let transfer = retirement_effect::run(grant, |effect| {
        let result = job.take_hashed_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(transfer) = transfer else { panic!("transfer pending") };
    let (hashed, _) = transfer.result.unwrap().unwrap();
    drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    let mut envelope = ThumbnailPngEnvelope::new(hashed);
    let mut refused = false;
    while let Some((demand, _)) = envelope.validation_demand(4096) {
        let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..grant };
        let turn = retirement_effect::run(grant, |effect| {
            let result = envelope.validate_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("validation pending") };
        if turn.result.is_err() { refused = true; break; }
    }
    assert!(refused);
    assert!(envelope.validated_parts().is_none());
    drain_retirement(envelope.into_retirement().unwrap_or_else(|(error, _)| panic!("envelope close: {error}")));
}

#[test]
fn multipage_producer_png_is_lent_in_order_without_copying_backing() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{ImageRgba8, thumbnail::{ThumbnailJob, ThumbnailProgress}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let page = fixture["candidateLeafMaxBytes"].as_u64().unwrap() as usize;
    let mut source = ImageRgba8::new(128, 128);
    let mut state = 1u32;
    for byte in &mut source.data { state = state.wrapping_mul(1664525).wrapping_add(1013904223); *byte = (state >> 24) as u8; }
    let mut producer = ThumbnailJob::new(&source).unwrap();
    let thumbnail = loop {
        match producer.advance(4096) {
            ThumbnailProgress::Working => {},
            ThumbnailProgress::Complete(output) => break output,
            ThumbnailProgress::Failed(error) => panic!("{error}"),
        }
    };
    assert!(thumbnail.bytes.len() > page);
    let expected = thumbnail.bytes.clone();
    let pointer = thumbnail.bytes.as_ptr();
    let mut reader = png::Decoder::new(expected.as_slice()).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (thumbnail.width, thumbnail.height));
    drop(reader);
    let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width: thumbnail.width, height: thumbnail.height, bytes: thumbnail.bytes };
    let mut stage = match ThumbnailStaging::new(thumbnail.recipe, thumbnail.mime, input) { Ok(stage) => stage, Err(_) => panic!("producer output refused") };
    let grant_for = |demand: semio_framework_value::RetirementDemand| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    while let Some((demand, _)) = stage.hash_demand(4096) {
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = stage.hash_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("hash pending") };
        turn.result.unwrap();
    }
    let (demand, _) = stage.transfer_demand().unwrap();
    let turn = retirement_effect::run(grant_for(demand), |effect| {
        let result = stage.take_hashed_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("transfer pending") };
    let (hashed, _) = turn.result.unwrap().unwrap();
    drain_retirement(stage.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    let mut envelope = ThumbnailPngEnvelope::new(hashed);
    while let Some((demand, _)) = envelope.validation_demand(4096) {
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = envelope.validate_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("validation pending") };
        turn.result.unwrap();
    }
    assert!(envelope.validated_parts().is_some());
    let mut joined = Vec::new();
    let mut index = 0u32;
    while let Some((demand, _)) = envelope.leaf_demand() {
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = envelope.lend_leaf_with_effect(effect).map(|loan| loan.map(|(loan, _)| {
                let details = (loan.index, loan.count, loan.bytes.as_ptr(), loan.bytes.len());
                joined.extend_from_slice(loan.bytes);
                details
            }));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("loan pending") };
        let (actual_index, count, ptr, length) = turn.result.unwrap().unwrap();
        assert_eq!((actual_index, count, ptr), (index, expected.len().div_ceil(page) as u32, pointer.wrapping_add(joined.len() - length)));
        assert!(length <= page);
        let (demand, _) = envelope.leaf_ack_demand(index).unwrap();
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = envelope.acknowledge_leaf_with_effect(index, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("ack pending") };
        turn.result.unwrap();
        index += 1;
    }
    assert!(index > 1);
    assert_eq!(joined, expected);
    drain_retirement(envelope.into_retirement().unwrap_or_else(|(error, _)| panic!("close: {error}")));
}

#[test]
fn checksum_valid_corrupt_pixels_fail_the_png_decoder() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧨️invalid-pixels.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let hex = case["pngHex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).unwrap()).collect();
        let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width: 1, height: 1, bytes };
        let mut stage = match ThumbnailStaging::new(THUMBNAIL_RECIPE, "image/png", input) { Ok(stage) => stage, Err(_) => panic!("header refused") };
        let grant_for = |demand: semio_framework_value::RetirementDemand| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        while let Some((demand, _)) = stage.hash_demand(4096) {
            let turn = retirement_effect::run(grant_for(demand), |effect| {
                let result = stage.hash_with_effect(4096, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("hash pending") };
            turn.result.unwrap();
        }
        let (demand, _) = stage.transfer_demand().unwrap();
        let transfer = retirement_effect::run(grant_for(demand), |effect| {
            let result = stage.take_hashed_with_effect(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(transfer) = transfer else { panic!("transfer pending") };
        let (hashed, _) = transfer.result.unwrap().unwrap();
        drain_retirement(stage.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
        let mut envelope = ThumbnailPngEnvelope::new(hashed);
        while let Some((demand, _)) = envelope.validation_demand(4096) {
            let turn = retirement_effect::run(grant_for(demand), |effect| {
                let result = envelope.validate_with_effect(4096, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("envelope pending") };
            turn.result.unwrap();
        }
        let (input, _) = envelope.validated_parts().expect("chunk CRCs pass");
        let mut admission = ThumbnailAdmission::new("source-a", THUMBNAIL_RECIPE, "image/png", 1, 1, input.bytes.clone()).expect("header admitted");
        let mut refused = false;
        for _ in 0..10_000 {
            match admission.advance(4096) {
                ThumbnailAdmissionProgress::Working => {},
                ThumbnailAdmissionProgress::Failed(ThumbnailAdmissionError::InvalidEncoding) => { refused = true; break; },
                _ => panic!("corrupt image published"),
            }
        }
        assert!(refused, "{}", case["name"]);
        drain_retirement(envelope.into_retirement().unwrap_or_else(|(error, _)| panic!("envelope close: {error}")));
    }
}

fn envelope_for_pixel_test(bytes: Vec<u8>) -> ThumbnailPngEnvelope {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let input = ThumbnailStagingInput { source_content_id: "source-a".into(), width: 1, height: 1, bytes };
    let mut stage = match ThumbnailStaging::new(THUMBNAIL_RECIPE, "image/png", input) { Ok(stage) => stage, Err(_) => panic!("header refused") };
    let grant_for = |d: semio_framework_value::RetirementDemand| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    while let Some((demand, _)) = stage.hash_demand(4096) {
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = stage.hash_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("hash pending") };
        turn.result.unwrap();
    }
    let (demand, _) = stage.transfer_demand().unwrap();
    let turn = retirement_effect::run(grant_for(demand), |effect| {
        let result = stage.take_hashed_with_effect(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("transfer pending") };
    let (hashed, _) = turn.result.unwrap().unwrap();
    drain_retirement(stage.into_retirement().unwrap_or_else(|(error, _)| panic!("stage close: {error}")));
    let mut envelope = ThumbnailPngEnvelope::new(hashed);
    while let Some((demand, _)) = envelope.validation_demand(4096) {
        let turn = retirement_effect::run(grant_for(demand), |effect| {
            let result = envelope.validate_with_effect(4096, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("envelope pending") };
        turn.result.unwrap();
    }
    assert!(envelope.validated_parts().is_some());
    envelope
}

#[test]
fn retained_pixel_decoder_preserves_ownership_and_rejects_bad_streams() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧨️invalid-pixels.json")).unwrap();
    let mut valid = Vec::new();
    { let mut encoder = png::Encoder::new(&mut valid, 1, 1); encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight); let mut writer = encoder.write_header().unwrap(); writer.write_image_data(&[30, 60, 90, 255]).unwrap(); }
    let mut cases = vec![(valid.clone(), true, 0u8), (valid.clone(), false, 1), (valid.clone(), true, 2), (valid, true, 3)];
    cases.extend(fixture["cases"].as_array().unwrap().iter().map(|case| {
        let hex = case["pngHex"].as_str().unwrap();
        ((0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).unwrap()).collect(), false, 0)
    }));
    let grant_for = |d: semio_framework_value::RetirementDemand| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    for (bytes, should_pass, cancel_mode) in cases {
        let mut envelope = envelope_for_pixel_test(bytes);
        let pointer = envelope.validated_parts().unwrap().0.bytes.as_ptr();
        let (demand, _) = envelope.pixel_birth_demand().unwrap();
        let grant = grant_for(demand);
        let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
            let result = envelope.admit_pixel_decoder(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(denied) = denied else { panic!("birth pending") };
        envelope = match denied.result { Ok(ThumbnailPixelAdmission::Pending(owner)) => owner, _ => panic!("birth denial lost owner") };
        assert_eq!(denied.work, 0);
        assert_eq!(envelope.validated_parts().unwrap().0.bytes.as_ptr(), pointer);
        let admitted = retirement_effect::run(grant, |effect| {
            let result = envelope.admit_pixel_decoder(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(admitted) = admitted else { panic!("birth pending") };
        let mut job = match admitted.result { Ok(ThumbnailPixelAdmission::Ready(job, _)) => job, _ => panic!("decoder birth failed") };
        assert!(job.verified_parts().is_none());
        if cancel_mode == 1 {
            job.cancel();
            drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("cancel close: {error}")));
            continue;
        }
        let mut rejected = false;
        for _ in 0..1_000_000 {
            if job.verified_parts().is_some() { break; }
            let (demand, work) = job.next_demand().expect("decode demand");
            assert!(work > 0, "decoder did not finish");
            let turn = retirement_effect::run_limited(grant_for(demand), work, |effect| {
                let result = job.advance_with_effect(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("decode pending") };
            if turn.result.is_err() { rejected = true; break; }
            assert!(turn.work > 0, "decoder did not advance");
        }
        if should_pass {
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentKind;
            use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::AppendContent;
            use semio_framework_value::{RetainedCloneStep, retirement::controlled::ControlledRetirement};
            let (source, digest, bytes) = job.verified_parts().expect("valid PNG decoded");
            assert_eq!(source, "source-a");
            assert_eq!(bytes.as_ptr(), pointer);
            let expected = bytes.to_vec();
            assert!(!rejected);
            let info = job.verified_info().unwrap();
            assert_eq!((info.width, info.height, info.byte_length, info.leaf_count), (1, 1, expected.len(), 1));
            let (demand, _) = job.owned_leaf_birth_demand().unwrap();
            let birth = retirement_effect::run(grant_for(demand), |effect| {
                let result = job.begin_owned_leaf_with_effect(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(birth) = birth else { panic!("leaf birth pending") };
            let (mut leaf, _) = birth.result.unwrap().unwrap();
            assert_eq!(leaf.position(), (0, 1));
            let (demand, _) = leaf.copy_demand(&job).unwrap();
            let grant = grant_for(demand);
            let denied = retirement_effect::run(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant }, |effect| {
                let result = leaf.copy_with_effect(&job, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(denied) = denied else { panic!("leaf copy pending") };
            assert!(matches!(denied.result.unwrap(), Some(RetainedCloneStep::Progress(progress)) if progress == Default::default()));
            assert_eq!(denied.work, 0);
            if cancel_mode == 2 {
                drain_retirement(leaf.into_retirement().unwrap_or_else(|(error, _)| panic!("denied leaf close: {error}")));
                job.cancel();
                drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("decoder close: {error}")));
                continue;
            }
            let copied = retirement_effect::run(grant, |effect| {
                let result = leaf.copy_with_effect(&job, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(copied) = copied else { panic!("leaf copy pending") };
            let Some(RetainedCloneStep::Complete(progress)) = copied.result.unwrap() else { panic!("leaf copy refused") };
            assert_eq!(progress.copied_bytes, expected.len());
            assert!(progress.retained_capacity_bytes >= expected.len());
            if cancel_mode == 3 {
                drain_retirement(leaf.into_retirement().unwrap_or_else(|(error, _)| panic!("funded leaf close: {error}")));
                job.cancel();
                drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("decoder close: {error}")));
                continue;
            }
            let (demand, _) = leaf.transfer_demand().unwrap();
            let transfer = retirement_effect::run(grant_for(demand), |effect| {
                let result = leaf.take_with_effect(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(transfer) = transfer else { panic!("leaf transfer pending") };
            let (buffer, _) = transfer.result.unwrap().unwrap();
            assert_eq!(buffer.0, expected);
            let payload = AppendContent { content_id: digest.content_id(RemodelingContentKind::Image), kind: RemodelingContentKind::Image, mime: Some("image/png".into()), width: 1, height: 1, first: 0, chunks: vec![buffer] };
            assert_eq!(payload.chunks[0].0, expected);
            let (demand, _) = job.leaf_ack_demand(0).unwrap();
            let acknowledged = retirement_effect::run(grant_for(demand), |effect| {
                let result = job.acknowledge_leaf_with_effect(0, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            });
            let RetainedWorkPoll::Complete(acknowledged) = acknowledged else { panic!("ack pending") };
            assert!(matches!(acknowledged.result.unwrap(), Some(RetainedCloneStep::Complete(_))));
            assert!(job.owned_leaf_birth_demand().is_none());
            assert_eq!(job.verified_parts().unwrap().2.as_ptr(), pointer);
            drain_retirement(leaf.into_retirement().unwrap_or_else(|(error, _)| panic!("leaf close: {error}")));
            drain_retirement(ControlledRetirement::new(payload).unwrap_or_else(|(error, _)| panic!("payload close: {error}")));
        } else {
            assert!(rejected, "corrupt pixel stream was not rejected");
            assert!(job.verified_parts().is_none());
            assert!(job.owned_leaf_birth_demand().is_none());
        }
        drain_retirement(job.into_retirement().unwrap_or_else(|(error, _)| panic!("decoder close: {error}")));
    }
}
