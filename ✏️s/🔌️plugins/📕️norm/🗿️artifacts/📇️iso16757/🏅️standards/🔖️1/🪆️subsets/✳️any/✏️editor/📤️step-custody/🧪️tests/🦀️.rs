//! 🧪️ Actual STEP download and source loan remain together until original close.
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::app::{ArtifactOutputChunks, OriginalDownloadCustody};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};

fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 } }

#[test]
fn source_bound_download_retains_and_returns_real_owners() {
    let close_law: serde_json::Value = serde_json::from_str(include_str!("reserved-close.json")).unwrap();
    assert_eq!(close_law["cases"].as_array().unwrap().len(), 4);
    assert_eq!(close_law["pageCustody"].as_array().unwrap().len(), 4);
    let claim_law: serde_json::Value = serde_json::from_str(include_str!("claim-join.json")).unwrap();
    assert_eq!(claim_law["cases"].as_array().unwrap().len(), 11);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["denied"], "preserve"); assert_eq!(fixture["foreign"], "refuse"); assert_eq!(fixture["release"], "original"); assert_eq!(fixture["loanOrder"], "before-download-transfer");
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(10350 + index as u64), Generation(1), stock(), || Some(0), u64::MAX, 1_000_000);
        let mut chunks = None;
        while chunks.is_none() { caller.turn(stock(), |cx| ArtifactOutputChunks::original_birth_admit(8192, &mut chunks, cx)).unwrap(); }
        let mut text = None;
        caller.turn(stock(), |cx| { let value = String::from(fixture["input"].as_str().unwrap()); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: value.len(), retained_capacity_bytes: value.capacity(), ..Default::default() })?; cx.consume_fuel(1); text = Some(value); Ok(()) }).unwrap();
        let mut pages = None;
        assert!(caller.turn(stock(), |cx| crate::step_output::DownloadOutputHandoff::admit_named(&mut text, &mut chunks, &mut pages, "geometry.step", "application/step", 8192, 1 << 19, cx)).unwrap());
        let mut pages = pages.unwrap();
        for _ in 0..65536 { if caller.turn(stock(), |cx| pages.step(cx)).unwrap() == crate::step_output::DownloadOutputStep::Ready { break; } }
        let mut loan = None; while loan.is_none() { caller.turn(stock(), |cx| cx.original_source_parent()?.admit_loan(&mut loan, cx)).unwrap(); }
        let mut download = None; let mut custody = None; let mut destination = None;
        if case == "complete" {
            assert!(!caller.turn(stock(), |cx| pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx)).unwrap());
            assert!(download.is_some() && loan.is_some() && custody.is_none() && destination.is_none());
        } else {
            assert!(caller.turn(stock(), |cx| pages.take_download(loan.as_ref().unwrap(), &mut download, cx)).unwrap());
        }
        assert!(pages.published_release().unwrap() >= fixture["input"].as_str().unwrap().len());
        let original = download.as_ref().unwrap().filename.as_ptr();
        let original_source = loan.as_ref().unwrap().source_identity().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
        assert!(!caller.turn(denied, |cx| OriginalDownloadCustody::admit(&mut download, &mut loan, &mut custody, cx)).unwrap());
        assert_eq!(download.as_ref().unwrap().filename.as_ptr(), original); assert!(loan.is_some() && custody.is_none());
        let mut stranger = OriginalJobFixtureCaller::admit(OperationId(10380 + index as u64), Generation(1), stock(), || Some(0), u64::MAX, 1_000_000);
        assert!(stranger.turn(stock(), |cx| Ok(OriginalDownloadCustody::admit(&mut download, &mut loan, &mut custody, cx).is_err())).unwrap());
        assert!(stranger.turn(stock(), |cx| Ok(pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx).is_err())).unwrap());
        assert_eq!(download.as_ref().unwrap().filename.as_ptr(), original); assert!(loan.is_some() && custody.is_none() && destination.is_none()); stranger.retire(stock());
        if case == "cancel-before-custody" {
            caller.cancel().cancel_now();
            assert!(!caller.turn(stock(), |cx| OriginalDownloadCustody::admit(&mut download, &mut loan, &mut custody, cx)).unwrap());
            assert_eq!(download.as_ref().unwrap().filename.as_ptr(), original); assert!(loan.is_some() && custody.is_none());
            assert!(!caller.turn(stock(), |cx| pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx)).unwrap());
            assert!(custody.as_ref().unwrap().is_closing());
        } else if case == "complete" {
            assert!(!caller.turn(stock(), |cx| pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx)).unwrap());
            assert!(custody.is_some() && destination.is_none());
        } else {
            assert!(caller.turn(stock(), |cx| OriginalDownloadCustody::admit(&mut download, &mut loan, &mut custody, cx)).unwrap());
        }
        assert!(download.is_none() && loan.is_none());
        let handoff: serde_json::Value = serde_json::from_str(include_str!("handoff.json")).unwrap();
        assert_eq!(handoff["underfunded"], "preserve"); assert_eq!(handoff["foreign"], "refuse"); assert_eq!(handoff["cancelledRollback"], "transfer"); assert_eq!(handoff["sameOwners"], true); assert_eq!(handoff["producerPhases"].as_array().unwrap().len(), 3);
        let completion = semio_plugin::ArtifactToolCompletion::<semio_plugin::EditorApp<crate::Iso16757PlayApp>>::new();
        let mut published = false;
        assert!(caller.turn(stock(), |cx| Ok(completion.complete_claimed_download_original(&mut custody, &mut published, cx).is_err())).unwrap());
        assert!(custody.is_some() && !published);
        drop(completion);
        let mut missing_claim = None;
        assert!(caller.turn(stock(), |cx| Ok(custody.as_mut().unwrap().attach_claim(&mut missing_claim, 0, cx).is_err())).unwrap());
        assert!(!custody.as_ref().unwrap().has_claim() && missing_claim.is_none());
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
        assert!(!caller.turn(denied, |cx| OriginalDownloadCustody::transfer(&mut custody, &mut destination, cx)).unwrap());
        assert!(destination.is_none()); assert_eq!(custody.as_ref().unwrap().source_identity().unwrap(), original_source);
        assert_eq!(custody.as_ref().unwrap().original_filename().unwrap().as_ptr(), original);
        let mut stranger = OriginalJobFixtureCaller::admit(OperationId(10390 + index as u64), Generation(1), stock(), || Some(0), u64::MAX, 1_000_000);
        assert!(stranger.turn(stock(), |cx| Ok(OriginalDownloadCustody::transfer(&mut custody, &mut destination, cx).is_err())).unwrap());
        assert!(custody.is_some() && destination.is_none()); stranger.retire(stock());
        assert!(caller.turn(stock(), |cx| pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx)).unwrap());
        assert!(custody.is_none());
        assert!(caller.turn(stock(), |cx| Ok(OriginalDownloadCustody::transfer(&mut custody, &mut destination, cx).is_err())).unwrap());
        assert!(custody.is_none() && destination.is_some()); let mut custody = destination.unwrap();
        assert_eq!(custody.source_identity().unwrap(), original_source);
        assert_eq!(custody.original_filename().unwrap().as_ptr(), original);
        if case != "cancel-before-custody" { assert_eq!(custody.filename().unwrap().as_ptr(), original); }
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10400 + index as u64), Generation(1), stock(), || Some(0), u64::MAX, 1_000_000);
        let (mut foreign_page, mut foreign_end) = (None, false);
        assert!(foreign.turn(stock(), |cx| Ok(custody.take_chunk(&mut foreign_page, &mut foreign_end, cx).is_err())).unwrap());
        assert!(foreign_page.is_none() && !foreign_end);
        assert!(foreign.turn(stock(), |cx| Ok(custody.close_step(cx).is_err())).unwrap()); foreign.retire(stock());
        if case == "complete" {
            loop { let (mut page, mut end) = (None, false); if !caller.turn(stock(), |cx| custody.take_chunk(&mut page, &mut end, cx)).unwrap() { continue; } if end { break; } let page = page.unwrap(); let mut owner = ControlledRetirement::new(page).unwrap_or_else(|_| panic!("page")); for _ in 0..65536 { if owner.terminal_is_empty() { break; } let demand = owner.next_demand(4096).unwrap(); caller.turn(stock(), |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))).unwrap(); } assert!(owner.terminal_is_empty()); }
        } else { caller.cancel().cancel_now(); }
        custody.begin_close();
        let denied = RetainedCloneGrant { maximum_items: 0, ..stock() };
        assert!(!caller.turn(denied, |cx| custody.close_step(cx)).unwrap());
        for _ in 0..65536 { if custody.terminal_is_empty() { break; } caller.turn(stock(), |cx| custody.close_step(cx)).unwrap(); }
        assert!(custody.terminal_is_empty()); drop(custody); pages.begin_close();
        for _ in 0..65536 { if pages.terminal_is_empty() { break; } caller.turn(stock(), |cx| pages.close_step(cx)).unwrap(); }
        assert!(pages.terminal_is_empty()); drop(pages); caller.retire(stock());
    }
}


#[test]
fn shared_original_download_custody_accepts_other_formats() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let filename = fixture["otherFormat"]["filename"].as_str().unwrap();
    let mime = fixture["otherFormat"]["mime"].as_str().unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10349), Generation(1), stock(), || Some(0), u64::MAX, 1_000_000);
    let mut chunks = None;
    while chunks.is_none() { caller.turn(stock(), |cx| ArtifactOutputChunks::original_birth_admit(8192, &mut chunks, cx)).unwrap(); }
    while !caller.turn(stock(), |cx| chunks.as_ref().unwrap().seal_original(cx)).unwrap() {}
    let mut download = None;
    caller.turn(stock(), |cx| {
        let name = filename.to_string(); let kind = mime.to_string();
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: name.len() + kind.len(), retained_capacity_bytes: name.capacity() + kind.capacity(), ..Default::default() })?;
        cx.consume_fuel(1);
        download = Some(semio_plugin::app::ArtifactDownloadOutput::new(name, kind, None, chunks.take().unwrap()).unwrap());
        Ok(())
    }).unwrap();
    let mut loan = None;
    while loan.is_none() { caller.turn(stock(), |cx| cx.original_source_parent()?.admit_loan(&mut loan, cx)).unwrap(); }
    let mut custody = None;
    assert!(caller.turn(stock(), |cx| OriginalDownloadCustody::admit(&mut download, &mut loan, &mut custody, cx)).unwrap());
    let mut custody = custody.unwrap(); assert_eq!(custody.filename(), Some(filename));
    custody.begin_close();
    for _ in 0..65536 { if custody.terminal_is_empty() { break; } caller.turn(stock(), |cx| custody.close_step(cx)).unwrap(); }
    assert!(custody.terminal_is_empty()); drop(custody); caller.retire(stock());
}
