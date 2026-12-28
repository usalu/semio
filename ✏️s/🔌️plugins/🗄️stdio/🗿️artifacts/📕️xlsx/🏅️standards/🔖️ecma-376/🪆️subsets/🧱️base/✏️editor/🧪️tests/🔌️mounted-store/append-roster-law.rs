//! 🧪 Sealed append candidate and genuine original workbook roster law.
use super::mounted_laws::OriginalFixtureCaller;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::worksheet_name::{append_roster::{AppendRosterReceipt, RetainedAppendRoster}, blank_original::RetainedBlankWorksheet, RetainedWorksheetAppendCandidate};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::OriginalWorksheetRead;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_workbook_formulas::{workbook_continuation::WorkbookEntryContinuation, workbook_inert_gate::WorkbookEligibilityDecision, workbook_inert_owner::{WorkbookInertOwner, WorkbookInertOwnerStep}, workbook_source::WorkbookSource};
use std::sync::Arc;

pub(super) fn check_append_roster(caller: &mut OriginalFixtureCaller, candidate: &RetainedWorksheetAppendCandidate, blank: &RetainedBlankWorksheet, read: &OriginalWorksheetRead, owner: &Arc<XlsxSnapshot>, generation: u64, revision: [u8; 32], maximum: usize, maximum_close: usize, expected: WorkbookEligibilityDecision) {
    let lease = read.lease().expect("original Store lease");
    let mut path = [0u8; 4096];
    let mut source = None;
    assert!(caller.host_turn(|cx| WorkbookSource::receive_original(read, owner, generation, revision, &mut path, &mut source, cx)).unwrap());
    let mut entries = None;
    assert!(caller.host_turn(|cx| WorkbookEntryContinuation::receive(&mut source, &mut entries, cx)).unwrap());
    let mut roster = None;
    assert!(caller.host_turn(|cx| WorkbookInertOwner::receive(&mut entries, read, &mut roster, cx)).unwrap());
    let mut append = None;
    assert!(!caller.host_turn(|cx| {
        let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
        cx.with_retained_loan(grant, |cx| RetainedAppendRoster::receive(candidate, blank, read, &mut roster, &mut append, cx))
    }).unwrap());
    assert!(roster.is_some() && append.is_none());
    assert!(caller.host_turn(|cx| RetainedAppendRoster::receive(candidate, blank, read, &mut roster, &mut append, cx)).unwrap());
    assert!(roster.is_none());
    let mut decision = None;
    for _ in 0..maximum {
        let step = caller.host_turn(|cx| append.as_mut().unwrap().advance(candidate, blank, read, cx)).expect("original append roster turn");
        assert_eq!(read.lease(), Some(lease)); assert!(read.current());
        match step {
            WorkbookInertOwnerStep::Eligible { worksheets } => { decision = Some(WorkbookEligibilityDecision::Eligible { worksheets }); break; },
            WorkbookInertOwnerStep::Ineligible => { decision = Some(WorkbookEligibilityDecision::Ineligible); break; },
            WorkbookInertOwnerStep::NeedPathBytes(_) => panic!("workbook path exceeds fixture capacity"),
            _ => {},
        }
    }
    assert_eq!(decision, Some(expected));
    caller.host_turn(|cx| append.as_ref().unwrap().authenticate(candidate, blank, read, cx).map_err(Into::into)).unwrap();
    let count = caller.host_turn(|cx| Ok(blank.append_target(read, cx)?.worksheet_count)).unwrap();
    let mut receipt = None;
    assert!(!caller.host_turn(|cx| { let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0; cx.with_retained_loan(grant, |cx| append.as_ref().unwrap().capture_receipt(candidate, blank, read, count, &mut receipt, cx)) }).unwrap());
    assert!(caller.host_turn(|cx| append.as_ref().unwrap().capture_receipt(candidate, blank, read, count + 1, &mut receipt, cx)).is_err());
    assert!(caller.host_turn(|cx| append.as_ref().unwrap().capture_receipt(candidate, blank, read, count, &mut receipt, cx)).unwrap());
    assert_eq!(caller.host_turn(|cx| receipt.as_ref().unwrap().decision(candidate, blank, read, count, cx).map_err(Into::into)).unwrap(), expected);
    assert!(caller.host_turn(|cx| receipt.as_ref().unwrap().decision(candidate, blank, read, count + 1, cx).map_err(Into::into)).is_err());
    for _ in 0..maximum_close { if caller.host_turn(|cx| cx.with_original_retirement(|cx| AppendRosterReceipt::close(&mut receipt, candidate, blank, read, cx))).unwrap() { break; } }
    assert!(receipt.is_none());
    for _ in 0..maximum_close {
        if caller.host_turn(|cx| cx.with_original_retirement(|cx| RetainedAppendRoster::close(&mut append, candidate, blank, read, cx))).unwrap() { break; }
    }
    assert!(append.is_none()); assert!(read.current()); assert_eq!(read.lease(), Some(lease));
}
