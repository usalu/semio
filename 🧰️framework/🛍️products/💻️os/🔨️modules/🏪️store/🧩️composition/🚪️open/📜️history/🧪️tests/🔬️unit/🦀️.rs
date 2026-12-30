use semio_framework_value::ErasedSnapshotRetirement;
use semio_framework_os_store_member_open::history::{MemberHistoryInputStep, MemberHistoryVerification, VerifiedMemberHistoryInput};
use semio_framework_os_store_member_open::{MemberOpenDiagnostic, MemberOpenRequest};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_os_spr::format::retained::{RetainedSprLimits, RetainedSprVerification};
use semio_framework_job::StepContext;
use {semio_framework_artifact_reference::ArtifactDialect,semio_framework_artifact_reference::ArtifactRef};
use semio_os_store_owned_schema_decode::{OWNED_SCHEMA_DECODE_PAGE_BYTES, OwnedSchemaDecodeCredits, OwnedSchemaDecodePage, OwnedSchemaDecodePages};
use semio_framework_job::{Generation, OperationId, StepBudget, root_cancel_token};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}
fn hex(value: &str) -> Vec<u8> {
    value.as_bytes().as_chunks::<2>().0.iter().map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn history(fixture: &serde_json::Value, operation: &str) -> Vec<u8> {
    let mut history = hex(fixture["historyHex"].as_str().unwrap());
    match operation {
        "torn" => history.extend_from_slice(&[10, 1, 2]),
        "paged-tail" => {
            history.extend_from_slice(&[136, 39]);
            history.resize(4499, 0);
        }
        "header-only" => history.truncate(32),
        "bad-crc" => history[80] ^= 1,
        "exact" => {}
        _ => panic!("unknown neutral input"),
    }
    history
}

fn request(history: &[u8]) -> MemberOpenRequest {
    let mut bytes = vec![1, 170];
    bytes.extend_from_slice(history);
    let mut pages = OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits { maximum_pages: bytes.len().div_ceil(OWNED_SCHEMA_DECODE_PAGE_BYTES), maximum_bytes: bytes.len() }).unwrap();
    for chunk in bytes.chunks(OWNED_SCHEMA_DECODE_PAGE_BYTES) {
        pages.admit_page(OwnedSchemaDecodePage::try_from_slice(chunk).unwrap()).unwrap();
    }
    pages.seal().unwrap();
    let expected = ArtifactRef { artifact_id: "flow-member".into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "flow".into() } };
    MemberOpenRequest::new(OperationId(7), Generation(11), 1000, expected, None, pages, semio_os_spr::ActorId(fixture()["openedActor"].as_str().unwrap().into())).admit(1).unwrap_or_else(|_| panic!("neutral request admission"))
}

pub(super) trait RequestRetirementCensus: ErasedSnapshotRetirement { fn request(&self) -> Option<&MemberOpenRequest>; }
impl RequestRetirementCensus for MemberOpenRequest { fn request(&self) -> Option<&MemberOpenRequest> { Some(self) } }
impl RequestRetirementCensus for MemberHistoryVerification { fn request(&self) -> Option<&MemberOpenRequest> { self.request.as_ref() } }
impl RequestRetirementCensus for VerifiedMemberHistoryInput { fn request(&self) -> Option<&MemberOpenRequest> { self.request.as_ref() } }

pub(super) fn retire(owner: &mut dyn RequestRetirementCensus, payload_grant: usize) -> usize {
    let mut released = 0;
    let mut frames = 0;
    let mut logical = 0;
    for _ in 0..20_000 {
        let frame = owner.request().map_or(0, super::member_open_tests::next_request_frame_bytes);
        let grant = RetainedCloneGrant { maximum_copy_bytes: payload_grant, ..super::member_open_tests::request_close_policy() };
        assert!(owner.next_copy_byte_demand().unwrap() <= grant.maximum_copy_bytes);
        assert!(grant.maximum_release_bytes <= super::member_open_tests::retirement_admission());
        let before = owner.request().map(super::member_open_tests::request_logical_retained_bytes);
        let (step, events) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_framework_value::poll_turn!(owner,close_step,grant).result.unwrap());
        if let Some(before) = before { logical += before - owner.request().map_or(0, super::member_open_tests::request_logical_retained_bytes); }
        match step {
            RetainedCloneStep::Progress(progress) => {
                let released_items = progress.copied_items;
                let released_bytes = progress.released_bytes;
                assert!(released_items <= 1 && progress.copied_bytes <= grant.maximum_copy_bytes && released_bytes <= grant.maximum_release_bytes && progress.retained_capacity_bytes <= grant.maximum_capacity_bytes);
                assert_eq!((events.requested_bytes, events.released_bytes), (progress.retained_capacity_bytes, released_bytes));
                assert_eq!(progress.retained_capacity_bytes, 0, "original inline retirement must not birth a replacement owner");
                if before.is_none() { logical += progress.copied_bytes; }
                if frame != 0 { assert_eq!((released_items, released_bytes), (1, frame)); frames += frame; }
                released += released_bytes;
            }
            RetainedCloneStep::Complete(progress) => {
                assert!(owner.terminal_is_empty());
                if before.is_some() { assert_eq!((events.requested_bytes, events.released_bytes), (0, 0)); }
                assert_eq!(progress.released_bytes, 0);
                return logical;
            }
        }
    }
    panic!("bounded input retirement did not converge");
}

fn drive(owner: &mut MemberHistoryVerification, fuel: u64) -> MemberHistoryInputStep {
    let mut sequence = 0;
    for _ in 0..20_000 {
        let mut original_retained_progress_1 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(fuel, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_1);
        let copied = owner.copied;
        let before = owner.scanner.as_ref().map_or(0, RetainedSprVerification::consumed);
        let result = owner.step(&mut cx);
        let after = owner.scanner.as_ref().map_or(0, RetainedSprVerification::consumed);
        assert!((owner.copied - copied) as u64 + after - before <= fuel - cx.fuel_remaining());
        assert!(owner.copied as u64 == after || owner.copied as u64 == after + 1);
        if !matches!(result, MemberHistoryInputStep::Pending(_)) {
            return result;
        }
    }
    panic!("bounded verifier did not converge");
}

#[test]
fn member_history_verification_retains_input_and_bounds_verified_handoff() {
    let fixture = fixture();
    for row in fixture["inputs"].as_array().unwrap() {
        let bytes = history(&fixture, row["operation"].as_str().unwrap());
        for grant in [1, 7, 4096] {
            let mut owner = MemberHistoryVerification::new(request(&bytes), RetainedSprLimits::default()).unwrap_or_else(|_| panic!("admitted owner"));
            let mut sequence = 0;
            let mut original_retained_progress_2 = semio_framework_value::RetainedCloneProgress::default();
            let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(0, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_2);
            assert!(matches!(owner.step(&mut cx), MemberHistoryInputStep::Pending(_)));
            assert_eq!(owner.copied, 0);
            assert!(owner.take_ready(&mut cx).unwrap().is_none());
            let mut original_retained_progress_3 = semio_framework_value::RetainedCloneProgress::default();
            drop(cx);
            let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(7, 1, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_3);
            assert!(matches!(owner.step(&mut cx), MemberHistoryInputStep::Pending(_)));
            assert_eq!(owner.copied, 0);
            let result = drive(&mut owner, grant);
            assert_eq!(owner.retained_input_bytes(), bytes.len() + 2);
            drop(cx);
            if row["error"].is_null() {
                assert_eq!(result, MemberHistoryInputStep::Ready);
                let mut original_retained_progress_4 = semio_framework_value::RetainedCloneProgress::default();
                let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(0, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_4);
                assert!(owner.take_ready(&mut cx).unwrap().is_none());
                assert_eq!(owner.retained_input_bytes(), bytes.len() + 2);
                let mut original_retained_progress_5 = semio_framework_value::RetainedCloneProgress::default();
                drop(cx);
                let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(1, 1, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_5);
                assert!(owner.take_ready(&mut cx).unwrap().is_none());
                assert_eq!(owner.retained_input_bytes(), bytes.len() + 2);
                let mut original_retained_progress_6 = semio_framework_value::RetainedCloneProgress::default();
                drop(cx);
                let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(4096, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_6);
                let mut witness = owner.take_ready(&mut cx).unwrap().expect("single ready owner");
                assert!(owner.terminal_is_empty());
                assert!(matches!(owner.take_ready(&mut cx), Err(MemberOpenDiagnostic::Stale)));
                assert_eq!(witness.verified_end(), row["verifiedEnd"].as_u64().unwrap());
                assert_eq!(witness.tail_bytes(), row["tailBytes"].as_u64().unwrap());
                let mut output = [204; 32];
                let end = witness.verified_end() as usize;
                assert_eq!(witness.copy_verified_history_chunk(end - 1, &mut output, &mut cx).unwrap(), 1);
                assert_eq!(output[0], bytes[end - 1]);
                assert!(output[1..].iter().all(|byte| *byte == 204));
                assert_eq!(witness.copy_verified_history_chunk(end, &mut output, &mut cx).unwrap(), 0);
                assert_eq!(witness.copy_verified_history_chunk(end + 1, &mut output, &mut cx), Err(MemberOpenDiagnostic::Malformed));
                assert_eq!(retire(&mut witness, grant as usize), row["retiredBytes"].as_u64().unwrap() as usize);
            } else {
                assert_eq!(result, MemberHistoryInputStep::Rejected(MemberOpenDiagnostic::Malformed));
                assert_eq!(retire(&mut owner, grant as usize), row["retiredBytes"].as_u64().unwrap() as usize);
            }
        }
    }
}

#[test]
fn member_history_verification_rechecks_every_owner_transition_and_retires_exact_bytes() {
    let fixture = fixture();
    let bytes = history(&fixture, "exact");
    for row in fixture["lifecycle"].as_array().unwrap() {
        let mut owner = MemberHistoryVerification::new(request(&bytes), RetainedSprLimits::default()).unwrap_or_else(|_| panic!("admitted owner"));
        let mut sequence = 0;
        let at = row["at"].as_str().unwrap();
        if at == "pending-byte" {
            let mut original_retained_progress_7 = semio_framework_value::RetainedCloneProgress::default();
            let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(2, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_7);
            assert!(matches!(owner.step(&mut cx), MemberHistoryInputStep::Pending(_)));
            assert!(owner.pending.is_some());
        } else if at == "ready" || at == "witness" {
            assert_eq!(drive(&mut owner, 7), MemberHistoryInputStep::Ready);
        }
        let mut witness = if at == "witness" {
            let mut original_retained_progress_8 = semio_framework_value::RetainedCloneProgress::default();
            let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(1, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_8);
            owner.take_ready(&mut cx).unwrap()
        } else {
            None
        };
        let event = row["event"].as_str().unwrap();
        let cancel = root_cancel_token();
        if event == "none" {
            let mut original_retained_progress_9 = semio_framework_value::RetainedCloneProgress::default();
            let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(7, 999, semio_framework_value::testing::physical_test_close_grant()), cancel, || Some(1), &mut sequence, &mut original_retained_progress_9);
            let mut witness = owner.take_ready(&mut cx).unwrap().expect("positive exact-one handoff");
            assert!(owner.terminal_is_empty());
            assert!(matches!(owner.take_ready(&mut cx), Err(MemberOpenDiagnostic::Stale)));
            assert_eq!(witness.retained_input_bytes(), row["retainedBytes"].as_u64().unwrap() as usize);
            assert_eq!(retire(&mut witness, 7), row["retiredBytes"].as_u64().unwrap() as usize);
            continue;
        }
        if event == "cancel" {
            cancel.cancel_now();
        }
        let operation = if event == "operation" { 8 } else { 7 };
        let generation = if event == "generation" { 12 } else { 11 };
        let clock: fn() -> Option<u64> = match event {
            "expired" => || Some(1000),
            "clock-absent" => || None,
            _ => || Some(1),
        };
        let expected = match row["error"].as_str().unwrap() {
            "stale" => MemberOpenDiagnostic::Stale,
            "cancelled" => MemberOpenDiagnostic::Cancelled,
            "expired" => MemberOpenDiagnostic::Expired,
            _ => unreachable!(),
        };
        let mut original_retained_progress_10 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(operation), Generation(generation), StepBudget::new(7, 999, semio_framework_value::testing::physical_test_close_grant()), cancel, clock, &mut sequence, &mut original_retained_progress_10);
        let mut output = [204; 4];
        if let Some(witness) = witness.as_mut() {
            assert_eq!(witness.copy_verified_history_chunk(0, &mut output, &mut cx), Err(expected));
        } else if at == "ready" {
            assert!(matches!(owner.take_ready(&mut cx), Err(error) if error == expected));
        } else {
            assert_eq!(owner.step(&mut cx), MemberHistoryInputStep::Rejected(expected));
        }
        assert_eq!(output, [204; 4]);
        let mut original_retained_progress_11 = semio_framework_value::RetainedCloneProgress::default();
        drop(cx);
        let mut cx = StepContext::new(OperationId(7), Generation(11), StepBudget::new(7, 999, semio_framework_value::testing::physical_test_close_grant()), root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_11);
        if let Some(witness) = witness.as_mut() {
            assert_eq!(witness.copy_verified_history_chunk(0, &mut output, &mut cx), Err(expected));
            assert_eq!(witness.retained_input_bytes(), row["retainedBytes"].as_u64().unwrap() as usize);
            assert_eq!(retire(witness, 1), row["retiredBytes"].as_u64().unwrap() as usize);
        } else {
            assert_eq!(owner.step(&mut cx), MemberHistoryInputStep::Rejected(expected));
            assert_eq!(owner.retained_input_bytes(), row["retainedBytes"].as_u64().unwrap() as usize);
            assert_eq!(retire(&mut owner, 1), row["retiredBytes"].as_u64().unwrap() as usize);
        }
    }
    let mut closed = request(&bytes);
    assert_eq!(retire(&mut closed, 7), fixture["inputs"][0]["retiredBytes"].as_u64().unwrap() as usize);
    let failure = MemberHistoryVerification::new(closed, RetainedSprLimits::default()).err().expect("retired admission fails without panic");
    assert_eq!(failure.diagnostic, MemberOpenDiagnostic::Stale);
    assert!(failure.request.terminal_is_empty());
}

#[test]
fn member_history_requires_complete_range_unless_recovery_is_requested() {
    let source = fixture();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/strict-range.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let bytes = history(&source, row["operation"].as_str().unwrap());
        for recovery in [false, true] {
            let request = if recovery { request(&bytes) } else { request(&bytes).for_inspection() };
            assert_eq!(request.strict_history, !recovery);
            let mut owner = if request.strict_history { MemberHistoryVerification::strict(request, RetainedSprLimits::default()) } else { MemberHistoryVerification::new(request, RetainedSprLimits::default()) }.unwrap_or_else(|_| panic!("admitted history"));
            let result = drive(&mut owner, 7);
            assert_eq!(matches!(result, MemberHistoryInputStep::Ready), row[if recovery { "recovery" } else { "strict" }].as_bool().unwrap(), "{} recovery={recovery}", row["operation"]);
            retire(&mut owner, 4096);
        }
    }
}
