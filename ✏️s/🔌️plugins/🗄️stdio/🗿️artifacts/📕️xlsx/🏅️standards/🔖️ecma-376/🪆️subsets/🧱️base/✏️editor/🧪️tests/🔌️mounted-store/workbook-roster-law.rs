//! 🧪 Original Store roster law with two real worksheet relationships.
use super::mounted_laws::OriginalFixtureCaller;
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::insertion_revision::InsertionRevisionOutput;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_workbook_formulas::{workbook_continuation::WorkbookEntryContinuation, workbook_inert_owner::{WorkbookInertOwner, WorkbookInertOwnerStep}, workbook_source::WorkbookSource};
use std::sync::Arc;

pub(super) fn from_original_proof(caller: &mut OriginalFixtureCaller, proof: &InsertionRevisionOutput, owner: &Arc<XlsxSnapshot>, generation: u64, revision: [u8; 32], maximum: u64) {
    let read = caller.host_turn(|cx| proof.authenticated_read(generation, revision, owner, cx).map_err(Into::into)).unwrap();
    let lease = read.lease().expect("original Store lease");
    let mut path = [0u8; 4096];
    let mut source = None;
    assert!(caller.host_turn(|cx| WorkbookSource::receive(proof, owner, generation, revision, &mut path, &mut source, cx)).unwrap());
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::iso_date::XlsxIsoEpoch;
    use semio_s_artifact_stdio_xlsx_base_workbook_formulas::workbook_source::WorkbookSourceStep;
    let mut discovered = false;
    for _ in 0..maximum {
        match caller.host_turn(|cx| source.as_mut().unwrap().advance(cx)).unwrap() {
            WorkbookSourceStep::Entry | WorkbookSourceStep::Complete => { discovered = true; break; }
            WorkbookSourceStep::NeedPathBytes(_) => panic!("workbook path exceeds fixture capacity"),
            WorkbookSourceStep::Waiting | WorkbookSourceStep::Progress => {}
        }
    }
    assert!(discovered);
    assert!(!caller.host_turn(|cx| {
        let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
        cx.with_retained_loan(grant, |cx| source.as_mut().unwrap().advance_epoch(cx))
    }).unwrap());
    assert_eq!(caller.host_turn(|cx| source.as_ref().unwrap().epoch(cx).map_err(Into::into)).unwrap(), None);
    for _ in 0..maximum {
        caller.host_turn(|cx| source.as_mut().unwrap().advance_epoch(cx)).unwrap();
        if caller.host_turn(|cx| source.as_ref().unwrap().epoch(cx).map_err(Into::into)).unwrap().is_some() { break; }
    }
    assert_eq!(caller.host_turn(|cx| source.as_ref().unwrap().epoch(cx).map_err(Into::into)).unwrap(), Some(XlsxIsoEpoch::Calendar1900));
    assert_eq!(read.lease(), Some(lease)); assert!(read.current());
    {
        use semio_s_artifact_stdio_xlsx_base_worksheet_source::workbook_epoch_owned::{OwnedWorkbookEpoch,OwnedWorkbookEpochStep};
        let mut detached=None;
        assert!(caller.host_turn(|cx|OwnedWorkbookEpoch::receive(read,generation,revision,owner,&mut detached,cx)).unwrap());
        let mut moved=detached.take();
        let mut ready=false;
        for _ in 0..maximum {
            let step=caller.host_turn(|cx|moved.as_mut().unwrap().advance(read,owner,cx)).unwrap();
            if step==OwnedWorkbookEpochStep::Ready{ready=true;break}
        }
        assert!(ready);
        assert_eq!(caller.host_turn(|cx|moved.as_ref().unwrap().epoch(read,owner,cx).map_err(Into::into)).unwrap(),Some(XlsxIsoEpoch::Calendar1900));
        for _ in 0..maximum { if caller.host_turn(|cx|cx.with_original_retirement(|cx|OwnedWorkbookEpoch::close(&mut moved,read,cx))).unwrap(){break} }
        assert!(moved.is_none());
    }
    {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::worksheet_cell_refs;
        use semio_s_artifact_stdio_xlsx_base_worksheet_source::reference_literal::{LiteralCellCursor, LiteralStatus};
        let snapshot = read.snapshot();
        let sheet = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_part_path(snapshot, "Sheet 0").unwrap();
        let root = snapshot.xml_part(&sheet).unwrap().document.root.as_ref().unwrap();
        let cells = worksheet_cell_refs(root).unwrap();
        let cell = cells.iter().find(|cell| cell.row == 1 && cell.col == 1).expect("ISO fixture cell");
        let path: [usize; 3] = cell.path.clone().try_into().unwrap();
        let mut literal = LiteralCellCursor::new(path);
        for _ in 0..maximum {
            let epoch = caller.host_turn(|cx| {
                assert!(source.as_ref().unwrap().matches_read(read, cx)?);
                Ok(source.as_ref().unwrap().epoch(cx)?.unwrap())
            }).unwrap();
            literal.advance_with_epoch(root, &cell.namespace, Some(epoch)).unwrap();
            if literal.status() != LiteralStatus::Progress { break; }
        }
        assert_eq!(literal.status(), LiteralStatus::Number(45720.0));
        let mut without_epoch = LiteralCellCursor::new(path);
        for _ in 0..maximum {
            without_epoch.advance(root, &cell.namespace).unwrap();
            if without_epoch.status() != LiteralStatus::Progress { break; }
        }
        assert_eq!(without_epoch.status(), LiteralStatus::Unsupported);
    }
    let mut entries = None;
    assert!(caller.host_turn(|cx| WorkbookEntryContinuation::receive(&mut source, &mut entries, cx)).unwrap());
    let mut roster = None;
    assert!(caller.host_turn(|cx| WorkbookInertOwner::receive(&mut entries, read, &mut roster, cx)).unwrap());
    assert!(source.is_none() && entries.is_none());
    let mut result = None;
    let mut progressed = 0u64;
    for _ in 0..maximum {
        let step = caller.host_turn(|cx| roster.as_mut().unwrap().advance(cx)).expect("original roster turn");
        assert_eq!(read.lease(), Some(lease));
        assert!(read.current());
        match step {
            WorkbookInertOwnerStep::Progress => progressed += 1,
            WorkbookInertOwnerStep::Waiting => {},
            WorkbookInertOwnerStep::Ineligible => { result = Some(step); break; },
            WorkbookInertOwnerStep::NeedPathBytes(_) | WorkbookInertOwnerStep::Eligible { .. } => panic!("mixed workbook roster returned {step:?}"),
        }
    }
    assert_eq!(result, Some(WorkbookInertOwnerStep::Ineligible));
    assert!(progressed > 2, "both original worksheet relationships must be traversed");
    for _ in 0..maximum {
        if caller.host_turn(|cx| cx.with_original_retirement(|cx| WorkbookInertOwner::close(&mut roster, cx))).unwrap() { break; }
    }
    assert!(roster.is_none());
    assert!(read.current());
    assert_eq!(read.lease(), Some(lease));
}

#[semio_framework_async_macros::async_test]
async fn original_workbook_roster_rejects_later_formula_and_keeps_lease() {
    super::array_command_fixture::mounted_roster_law(from_original_proof).await;
}
