//! 🧪️ Original STEP output pages retain exact bytes and retire on cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant, retirement::{RetireOwned, controlled::ControlledRetirement}};

fn now() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 } }
fn quoted_grant(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth, ..stock()
    }
}
fn retire<T: RetireOwned>(value: T, caller: &mut OriginalJobFixtureCaller) {
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("fixture owner"));
    for _ in 0..65536 {
        if owner.terminal_is_empty() { return; }
        let demand = owner.next_demand(4096).unwrap();
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))).unwrap();
    }
    panic!("retirement stalled");
}

#[test]
fn paid_step_pages_preserve_original_bytes_and_cancel() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases["metadata"].as_array().unwrap() {
        assert_eq!(metadata_supported(case["filename"].as_str().unwrap(), case["mime"].as_str().unwrap()), case["accepted"].as_bool().unwrap());
    }
    assert_eq!(cases["foreign"], "refuse");
    assert_eq!(cases["seededQueue"], "measured");
    assert_eq!(cases["download"]["denied"], "preserve");
    assert_eq!(cases["download"]["paid"], "transfer");
    assert_eq!(cases["download"]["birth"], "original-paid");
    for case in cases["cases"].as_array().unwrap() {
        let size = case["size"].as_u64().unwrap() as usize;
        let (filename, mime) = if case["ifc"] == true { ("geometry.ifc", "application/x-step") } else { ("geometry.step", "application/step") };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(10303), Generation(1), stock(), now, 1500, 1000000);
        let mut source = None;
        caller.turn(stock(), |cx| {
            cx.original_source_parent()?;
            let mut value = String::new(); value.try_reserve_exact(size).unwrap();
            value.extend(std::iter::repeat_n('x', size));
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size, retained_capacity_bytes: value.capacity(), ..Default::default() })?;
            cx.consume_fuel(1); source = Some(value); Ok(())
        }).unwrap();
        let mut chunks = None;
        let queue_maximum = if case["queueReleaseLimited"] == true || case["releaseAfterQueue"] == true || case["lazyQueue"] == true { 65 * ArtifactOutputChunks::CHUNK_BYTES } else { 8192 };
        while chunks.is_none() { caller.turn(stock(), |cx| ArtifactOutputChunks::original_birth_admit(queue_maximum, &mut chunks, cx)).unwrap(); }
        let mut output = None;
        let queue_seed = chunks.as_ref().unwrap().drained_close_demands().unwrap().0.release_bytes;
        assert!(queue_seed > 0);
        let source_seed = source.as_ref().unwrap().capacity();
        let insufficient = source_seed + queue_seed - 1;
        assert!(caller.turn(stock(), |cx| DownloadOutputHandoff::admit_named(&mut source, &mut chunks, &mut output, filename, mime, 8192, insufficient, cx)).is_err());
        assert!(source.is_some() && chunks.is_some() && output.is_none());
        let release_limit = if case["releaseLimited"] == true { source_seed + queue_seed } else if case["queueReleaseLimited"] == true { source_seed + queue_seed + ArtifactOutputChunks::CHUNK_BYTES } else if case["releaseAfterQueue"] == true { source_seed + queue_seed + 2 * ArtifactOutputChunks::CHUNK_BYTES } else if case["metadataReleaseLimited"] == true { source_seed + queue_seed + ArtifactOutputChunks::CHUNK_BYTES + "geometry.step".len() } else { 1 << 19 };
        let denied = RetainedCloneGrant { maximum_items: 0, ..stock() };
        assert!(!caller.turn(denied, |cx| DownloadOutputHandoff::admit_named(&mut source, &mut chunks, &mut output, filename, mime, 8192, release_limit, cx)).unwrap());
        assert!(source.is_some() && chunks.is_some() && output.is_none());
        let seed_quote = DownloadOutputHandoff::admission_demand(source.as_ref().unwrap(), chunks.as_ref().unwrap()).unwrap().unwrap();
        assert_eq!(seed_quote.release_bytes, source_seed + queue_seed);
        assert!(caller.turn(quoted_grant(seed_quote), |cx| DownloadOutputHandoff::admit_named(&mut source, &mut chunks, &mut output, filename, mime, 8192, release_limit, cx)).unwrap());
        let mut output = output.unwrap();
        assert_eq!(output.queue_backing, queue_seed);
        let mut loan = None;
        while loan.is_none() { caller.turn(stock(), |cx| cx.original_source_parent()?.admit_loan(&mut loan, cx)).unwrap(); }
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10304), Generation(1), stock(), now, 1500, 1000000);
        assert!(foreign.turn(stock(), |cx| output.step(cx)).is_err());
        let mut foreign_recipient = None;
        assert!(foreign.turn(stock(), |cx| output.take_download(loan.as_ref().unwrap(), &mut foreign_recipient, cx)).is_err());
        assert!(foreign_recipient.is_none());
        let initial = output.next_demand().unwrap();
        if case["releaseLimited"] == true { assert_eq!((initial.capacity_bytes, initial.release_bytes), (0, 0)); }
        else { assert_eq!((initial.capacity_bytes, initial.release_bytes), (ArtifactOutputChunks::CHUNK_BYTES, ArtifactOutputChunks::CHUNK_BYTES)); }
        if case["releaseLimited"] != true {
            let denied_release = RetainedCloneGrant { maximum_release_bytes: 0, ..stock() };
            assert_eq!(caller.turn(denied_release, |cx| output.step(cx)).unwrap(), DownloadOutputStep::Pending);
            assert_eq!(output.copied(), 0);
        }
        let mut refused = false;
        let mut metadata_denied = false;
        for _ in 0..65536 {
            let owners = output.owners.original().unwrap();
            if output.sealed && (case["cancelAtMetadata"] == true || case["cancelAfterName"] == true && !owners.filename.is_empty()) { caller.cancel().cancel_now(); output.begin_close(); break; }
            if output.sealed && !metadata_denied {
                let before = (owners.filename.capacity(), owners.mime.capacity());
                let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..stock() };
                assert_eq!(caller.turn(denied, |cx| output.step(cx)).unwrap(), DownloadOutputStep::Pending);
                let owners = output.owners.original().unwrap();
                assert_eq!((owners.filename.capacity(), owners.mime.capacity()), before); metadata_denied = true;
            }
            if case["cancelAfter"].as_u64().is_some_and(|n| output.copied() >= n as usize) { caller.cancel().cancel_now(); assert!(caller.turn(stock(), |cx| output.step(cx)).is_err()); output.begin_close(); break; }
            match caller.turn(stock(), |cx| output.step(cx)) { Ok(DownloadOutputStep::Ready) => break, Ok(_) => {}, Err(_) if case["releaseLimited"] == true || case["queueReleaseLimited"] == true || case["releaseAfterQueue"] == true || case["metadataReleaseLimited"] == true => { refused = true; output.begin_close(); break; }, Err(error) => panic!("{error:?}") }
        }
        if case["releaseAfterQueue"] == true { assert_eq!(output.copied(), ArtifactOutputChunks::CHUNK_BYTES); assert!(output.queue_backing > queue_seed); }
        if case["metadataReleaseLimited"] == true { let owners = output.owners.original().unwrap(); assert_eq!(owners.filename, "geometry.step"); assert!(owners.mime.is_empty()); }
        let cancelled = case["cancelAfter"].is_u64() || case["cancelAtMetadata"] == true || case["cancelAfterName"] == true;
        assert_eq!(refused, case["releaseLimited"] == true || case["queueReleaseLimited"] == true || case["releaseAfterQueue"] == true || case["metadataReleaseLimited"] == true, "{}", case["id"]);
        let mut result = None;
        if !cancelled && !refused {
            let owners = output.owners.original().unwrap();
            assert_eq!(owners.filename, filename);
            assert_eq!(owners.mime, mime);
            let (name_ptr, mime_ptr) = (owners.filename.as_ptr(), owners.mime.as_ptr());
            let denied_copy = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
            assert!(!caller.turn(denied_copy, |cx| output.take_download(loan.as_ref().unwrap(), &mut result, cx)).unwrap());
            assert!(result.is_none() && output.owners.original().unwrap().chunks.is_some());
            let denied_release = RetainedCloneGrant { maximum_release_bytes: 0, ..stock() };
            assert!(!caller.turn(denied_release, |cx| output.take_download(loan.as_ref().unwrap(), &mut result, cx)).unwrap());
            assert!(result.is_none() && output.owners.original().unwrap().chunks.is_some());
            let publication_quote = output.publication_demand(false, false, None, false, stock().maximum_copy_bytes).unwrap();
            assert!(publication_quote.copy_bytes >= std::mem::size_of::<ArtifactDownloadOutput>());
            assert!(publication_quote.release_bytes >= size + queue_seed);
            assert!(caller.turn(quoted_grant(publication_quote), |cx| output.take_download(loan.as_ref().unwrap(), &mut result, cx)).unwrap());
            let download = result.take().unwrap();
            assert_eq!(download.filename.as_ptr(), name_ptr); assert_eq!(download.mime_type.as_ptr(), mime_ptr);
            assert_eq!(download.chunks.chunks_remaining(), case["pages"].as_u64().unwrap() as usize);
            let mut actual = Vec::new();
            loop {
                let (mut part, mut terminal) = (None, false);
                if !caller.turn(stock(), |cx| download.chunks.take_chunk_original(&mut part, &mut terminal, cx)).unwrap() { continue; }
                if terminal { break; }
                let part = part.unwrap(); actual.extend_from_slice(&part); retire(part, &mut caller);
            }
            assert_eq!(actual, vec![b'x'; size]); retire(download, &mut caller);
            output.begin_close();
        }
        assert!(foreign.turn(stock(), |cx| output.close_step(cx)).is_err());
        foreign.retire(stock());
        for _ in 0..65536 {
            if output.terminal_is_empty() { break; }
            caller.turn(stock(), |cx| output.close_step(cx)).unwrap();
        }
        assert!(output.terminal_is_empty(), "{}", case["id"]); drop(output);
        for _ in 0..65536 { if loan.as_ref().unwrap().terminal_is_empty() { break; } caller.turn(stock(), |cx| loan.as_mut().unwrap().close_step(cx.original_source_parent()?, cx)).unwrap(); }
        assert!(loan.as_ref().unwrap().terminal_is_empty()); drop(loan); caller.retire(stock());
    }
}

#[test]
fn producer_claim_birth_and_empty_slot_retire_after_cancellation(){
    for cut in 0..=2{
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(10310+cut),Generation(1),stock(),now,1500,1000000);
        let mut source=None;
        caller.turn(stock(),|cx|{
            let mut value=String::new();value.try_reserve_exact(4).unwrap();value.push_str("STEP");
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:4,retained_capacity_bytes:value.capacity(),..Default::default()})?;
            cx.consume_fuel(1);source=Some(value);Ok(())
        }).unwrap();
        let mut chunks=None;
        while chunks.is_none(){caller.turn(stock(),|cx|ArtifactOutputChunks::original_birth_admit(8192,&mut chunks,cx)).unwrap();}
        let mut owner=None;
        while owner.is_none(){caller.turn(stock(),|cx|DownloadOutputHandoff::admit_named(&mut source,&mut chunks,&mut owner,"geometry.step","application/step",8192,1<<19,cx)).unwrap();}
        let mut owner=owner.unwrap();
        for _ in 0..cut{caller.turn(stock(),|cx|owner.advance_claim_slot(cx)).unwrap();}
        caller.cancel().cancel_now();owner.begin_close();
        for _ in 0..65536{
            if owner.terminal_is_empty(){break}
            caller.turn(stock(),|cx|cx.with_original_retirement(|cx|owner.close_step(cx))).unwrap();
        }
        assert!(owner.terminal_is_empty(),"claim birth cut {cut} must retire its actual owner");
        drop(owner);caller.retire(stock());
    }
}
