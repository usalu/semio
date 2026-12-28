//! 🧪 The mounted Store's original append mutation and native diff Source retain one scope.

use super::*;
use calamine::Reader;
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError};
use semio_plugin::{retained_command::{ArtifactCommandSnapshotRead, __job::{InteractiveJobCloseStep, receive_original_retained_work}}, AppOperationContext};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::worksheet_name::{RetainedWorksheetAppendCandidate, RetainedWorksheetAppendCustody, blank_original::RetainedBlankWorksheet};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::{OriginalWorksheetRead, WorksheetReadCapture, native_source::WorksheetSnapshotSource};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{RetainedWorksheetAppendProof, WorksheetAppendSourcePreflight};
use semio_ui_locale::Locale;
use std::cell::RefCell;

fn close_custody(caller: &mut mounted_laws::OriginalFixtureCaller, read: &OriginalWorksheetRead, custody: &mut RetainedWorksheetAppendCustody, maximum: usize) {
    assert!((0..maximum).any(|_| matches!(caller.host_turn(|cx| cx.with_original_retirement(|cx| custody.begin_close(read, cx))).unwrap(), InteractiveJobCloseStep::Complete { .. })));
    let mut candidate_before_payload = false;
    for _ in 0..maximum {
        if custody.candidate_retired() && custody.original_payload_pending() { candidate_before_payload = true; }
        if custody.is_empty() { break; }
        let birth = custody.close_requires_original_birth();
        let control = custody.close_requires_original_control();
        caller.host_turn(|cx| cx.with_original_retirement(|cx| {
            if !birth && !control { custody.close_step(read, cx)?; return Ok(()); }
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = custody.close_demand(body)?;
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
            let grant = cx.retained_grant();
            let Some((poll, _)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| Ok::<_, ValueError>(
                if birth { custody.close_original_birth(original, grant) } else { custody.close_original(original, body, effect) }
            ))))? else { return Ok(()); };
            let turn = match poll? {
                RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                RetainedWorkPoll::Complete(turn) => turn,
            };
            receive_original_retained_work(cx, turn)?;
            Ok(())
        })).unwrap();
    }
    assert!(custody.is_empty(), "the admitted diff Source and original payload must retire");
    assert!(candidate_before_payload, "candidate Source retirement must finish before the original payload retires");
}

macro_rules! close_owner {
    ($caller:expr, $read:expr, $owner:expr, $maximum:expr) => {{
        assert!((0..$maximum).any(|_| matches!($caller.host_turn(|cx| cx.with_original_retirement(|cx| $owner.begin_close($read, cx))).unwrap(), InteractiveJobCloseStep::Complete { .. })));
        for _ in 0..$maximum {
            if $owner.is_empty() { break; }
            let birth = $owner.close_requires_original_birth();
            let control = $owner.close_requires_original_control();
            $caller.host_turn(|cx| cx.with_original_retirement(|cx| {
                if !birth && !control { $owner.close_step($read, cx)?; return Ok(()); }
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = $owner.close_demand(body)?;
                if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
                let grant = cx.retained_grant();
                let Some((poll, _)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| Ok::<_, ValueError>(
                    if birth { $owner.close_original_birth(original, grant) } else { $owner.close_original(original, body, effect) }
                ))))? else { return Ok(()); };
                let turn = match poll? {
                    RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                    RetainedWorkPoll::Complete(turn) => turn,
                };
                receive_original_retained_work(cx, turn)?;
                Ok(())
            })).unwrap();
        }
        assert!($owner.is_empty());
    }};
}

/// 🔗 The mounted source emits a genuine diff Source while its mutation remains intact.
#[semio_framework_async_macros::async_test]
async fn mounted_append_candidate_source_preserves_original_and_paid_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("candidate-source.json")).unwrap();
    let maximum = fixture["maximumPrepareTurns"].as_u64().unwrap() as usize;
    let maximum_close = fixture["maximumCloseTurns"].as_u64().unwrap() as usize;
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, &fixture).await;
    let store = &app.0.stores.store;
    let generation = store.generation(); let revision = store.content_revision(); let owner = store.snapshot_root();
    let outstanding = store.outstanding_snapshot_read_count();
    let original = RefCell::new(Some(store.snapshot_read_original().unwrap()));
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "append source".into(), operation_id: 1, generation, canonical_base_revision: revision, retained: mounted_laws::OriginalFixtureCaller::event_stock(), authoring_seed: "append source".into() };
    let mut caller = mounted_laws::OriginalFixtureCaller::admit().unwrap();
    let carrier = caller.host_turn(|cx| ArtifactCommandSnapshotRead::borrow_original(&original, &operation, cx).map_err(Into::into)).unwrap();
    let mut capture = WorksheetReadCapture::default();
    assert!((0..maximum).any(|_| caller.host_turn(|cx| capture.prepare(&carrier, generation, revision, &owner, cx)).unwrap()));
    let mut received = None;
    assert!((0..maximum).any(|_| caller.host_turn(|cx| capture.take(&carrier, generation, revision, &owner, &mut received, cx)).unwrap()));
    assert!(original.borrow().is_none());
    let mut read = received.expect("mounted original read");
    let mut blank = None;
    assert!((0..maximum).any(|_| caller.host_turn(|cx| RetainedBlankWorksheet::receive(&read, &owner, generation, revision, Some(Locale::En), &mut blank, cx)).unwrap()));
    let mut blank = blank.expect("original worksheet owner");
    assert!((0..maximum).any(|_| caller.host_turn(|cx| blank.advance(&read, &owner, generation, revision, cx)).unwrap()));
    let mut candidate = None;
    assert!((0..maximum).any(|_| caller.host_turn(|cx| RetainedWorksheetAppendCandidate::receive(&blank, &read, &mut candidate, cx)).unwrap()));
    let mut candidate = candidate.expect("paid candidate owner");
    assert!((0..maximum).any(|_| caller.host_turn(|cx| candidate.advance(&blank, &read, cx)).unwrap()));
    super::append_roster_law::check_append_roster(
        &mut caller, &candidate, &blank, &read, &owner, generation, revision, maximum, maximum_close,
        semio_s_artifact_stdio_xlsx_base_workbook_formulas::workbook_inert_gate::WorkbookEligibilityDecision::Eligible {
            worksheets: fixture["sheetCount"].as_u64().unwrap() as usize,
        },
    );

    let mut diff = None;
    assert!((0..maximum).any(|_| caller.host_turn(|cx| candidate.take(&blank, &read, &mut diff, cx)).unwrap()));
    {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{root_shape, RootShape};
        assert_eq!(root_shape(diff.as_ref().unwrap()), RootShape::WorksheetAppendCandidate);
    }
    let mut payload = None;
    assert!((0..maximum).any(|_| caller.host_turn(|cx| blank.take(&read, &owner, generation, revision, &mut payload, cx)).unwrap()));
    let mut custody = None;
    assert!(!caller.host_turn(|cx| {
        let mut denied = cx.retained_grant(); denied.maximum_copy_bytes = 0;
        cx.with_retained_loan(denied, |cx| RetainedWorksheetAppendCustody::receive(&blank, &read, &mut payload, &mut diff, &mut custody, cx))
    }).unwrap());
    assert!(payload.is_some() && diff.is_some() && custody.is_none());
    assert!((0..maximum).any(|_| caller.host_turn(|cx| RetainedWorksheetAppendCustody::receive(&blank, &read, &mut payload, &mut diff, &mut custody, cx)).unwrap()));
    let mut custody = custody.expect("paired original operation custody");
    assert!(payload.is_none() && diff.is_none());
    assert!((0..maximum).any(|_| caller.host_turn(|cx| custody.advance(&blank, &read, cx)).unwrap()));
    assert!(!caller.host_turn(|cx| {
        let mut denied = cx.retained_grant(); denied.maximum_copy_bytes = 0;
        cx.with_retained_loan(denied, |cx| custody.begin_source(&blank, &read, cx))
    }).unwrap());
    caller.host_turn(|cx| { assert!(custody.borrow(&blank, &read, cx).is_ok()); assert!(custody.borrow_source(&blank, &read, cx).is_err()); Ok(()) }).unwrap();
    assert!((0..maximum).any(|_| caller.host_turn(|cx| custody.begin_source(&blank, &read, cx)).unwrap()));
    let (frontier, _) = custody.source_demand().unwrap();
    assert!(frontier.capacity_bytes > 0);
    assert!(!caller.host_turn(|cx| {
        let mut denied = cx.retained_grant(); denied.maximum_capacity_bytes = 0;
        cx.with_retained_loan(denied, |cx| custody.advance_source(&blank, &read, cx))
    }).unwrap());
    let (after, _) = custody.source_demand().unwrap();
    assert_eq!((after.copy_bytes, after.capacity_bytes, after.release_bytes), (frontier.copy_bytes, frontier.capacity_bytes, frontier.release_bytes));
    assert!((0..maximum).any(|_| caller.host_turn(|cx| custody.advance_source(&blank, &read, cx)).unwrap()));
    let mut snapshot_source = WorksheetSnapshotSource::default();
    assert!((0..maximum).any(|_| caller.host_turn(|cx| snapshot_source.advance(&read, cx)).unwrap()));
    let mut preflight = WorksheetAppendSourcePreflight::default();
    let mut proof = None;
    for _ in 0..maximum {
        if proof.is_some() { break; }
        caller.host_turn(|cx| {
            let original = snapshot_source.borrow(&read, cx)?;
            let (_, diff) = custody.borrow_source(&blank, &read, cx)?;
            let (demand, work) = preflight.quote(original, 64)?;
            if work == 0 || !cx.retained_work_can_enter(demand) { return Ok(()); }
            let grant = cx.retained_grant();
            let Some((mut turn, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = preflight.advance(original, diff, 64, effect);
                RetainedWorkOutcome { result: turn.result.map(|(certificate, progress)| {
                    if let Some(certificate) = certificate { proof = Some(certificate); }
                    RetainedCloneStep::Progress(progress)
                }), work: turn.work }
            })? else { return Ok(()); };
            turn.work = turn.work.max(performed);
            receive_original_retained_work(cx, turn)?;
            Ok(())
        }).unwrap();
    }
    let certificate = proof.as_ref().expect("native original and candidate Source preflight");
    assert_eq!(certificate.roster().sheet_count, fixture["sheetCount"].as_u64().unwrap() as usize);
    assert_eq!(certificate.inventory().part_ordinal, 2);
    for _ in 0..maximum_close {
        if proof.is_none() { break; }
        let demand = RetainedWorksheetAppendProof::retire_demand();
        caller.host_turn(|cx| cx.with_original_retirement(|cx| {
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
            let grant = cx.retained_grant();
            let Some((mut turn, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = RetainedWorksheetAppendProof::retire(&mut proof, effect);
                RetainedWorkOutcome { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work: turn.work }
            })? else { return Ok(()); };
            turn.work = turn.work.max(performed);
            receive_original_retained_work(cx, turn)?;
            Ok(())
        })).unwrap();
    }
    assert!(proof.is_none());
    for _ in 0..maximum_close {
        let Some((demand, _)) = preflight.retire_quote() else { break; };
        caller.host_turn(|cx| cx.with_original_retirement(|cx| {
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
            let grant = cx.retained_grant();
            let Some((mut turn, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = preflight.retire(effect);
                RetainedWorkOutcome { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work: turn.work }
            })? else { return Ok(()); };
            turn.work = turn.work.max(performed);
            receive_original_retained_work(cx, turn)?;
            Ok(())
        })).unwrap();
    }
    assert!(preflight.retire_quote().is_none());
    super::worksheet_slot::close_snapshot_source(&mut caller, &read, &mut snapshot_source, maximum_close);
    let identity = caller.host_turn(|cx| {
        let (mutation, source) = custody.borrow_source(&blank, &read, cx)?;
        assert_eq!(mutation.sheet.name, fixture["sheetName"].as_str().unwrap());
        let slot = mutation.slot.as_ref().expect("complete original mutation");
        assert_eq!(slot.part_path, fixture["worksheetPath"].as_str().unwrap());
        let xml = source.get().xml_parts.as_ref().expect("candidate XML lane");
        assert_eq!(xml.modified[0].id, fixture["workbookPath"].as_str().unwrap());
        assert_eq!(xml.inserted[0].row.path, slot.part_path);
        let applied = semio_os_kernel::apply_diff_cold(source.get(), read.snapshot()).unwrap();
        let bytes = XlsxEditor::encode_natural_file(&applied).unwrap();
        let oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        assert!(oracle.sheet_names().iter().any(|name| name == fixture["sheetName"].as_str().unwrap()));
        Ok(source.reference_identity())
    }).unwrap();
    let mut moved = custody;
    assert_eq!(identity, caller.host_turn(|cx| Ok(moved.borrow_source(&blank, &read, cx)?.1.reference_identity())).unwrap());
    close_custody(&mut caller, &read, &mut moved, maximum_close);
    close_owner!(caller, &read, candidate, maximum_close);
    close_owner!(caller, &read, blank, maximum_close);
    let mut closing = None;
    assert!((0..maximum_close).any(|_| caller.host_turn(|cx| cx.with_original_retirement(|cx| read.begin_close(&mut closing, cx))).unwrap()));
    drop(read); let mut closing = closing.expect("read retirement owner");
    for _ in 0..maximum_close { if closing.is_empty() { break; } caller.host_turn(|cx| cx.with_original_retirement(|cx| closing.close_step(cx))).unwrap(); }
    assert!(closing.is_empty());
    assert_eq!(store.outstanding_snapshot_read_count(), outstanding);
    assert_eq!(store.content_revision(), revision);
}
