//! 🧪 Real Original-turn custody and absence law for an already held materialized cell.
use super::mounted_laws::OriginalFixtureCaller;
use semio_s_artifact_stdio_xlsx_base_reference_work::{formula_cell::{FormulaCellKind, FormulaCellStep, FormulaCellWork}, owned_cells::OwnedCells, owned_formula_presence::NoFormulaCertificate, sheet_cells::{SheetCellView, SheetCellWork}};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::OriginalWorksheetRead;
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::insertion_revision::InsertionRevisionOutput;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_reference_work::{group_inventory::{GroupInventory, InventoryStep}, sheet_groups::{SheetGroupStep, SheetGroupWork}, sheet_target::{WorksheetTarget, WorksheetTargetStep}, workbook_continuation::WorkbookEntryContinuation, workbook_inventory::{WorkbookInventoryContinuation, WorkbookInventoryStep}, workbook_source::{WorkbookSource, WorkbookSourceStep}};
use std::sync::Arc;

/// 📚 Builds a real complete workbook inventory and selects a cell outside the staged worksheet.
pub(super) fn from_original_proof(caller: &mut OriginalFixtureCaller, proof: &InsertionRevisionOutput, owner: &Arc<XlsxSnapshot>, generation: u64, revision: [u8; 32], foreign_read: &OriginalWorksheetRead, maximum: u64) {
    let read = caller.host_turn(|cx| proof.authenticated_read(generation, revision, owner, cx).map_err(Into::into)).unwrap();
    let mut workbook_path = [0u8; 4096];
    let mut source = None;
    assert!(caller.host_turn(|cx| WorkbookSource::receive(proof, owner, generation, revision, &mut workbook_path, &mut source, cx)).unwrap());
    let mut entries = None;
    assert!(caller.host_turn(|cx| WorkbookEntryContinuation::receive(&mut source, &mut entries, cx)).unwrap());
    for _ in 0..maximum {
        match caller.host_turn(|cx| entries.as_mut().unwrap().advance(cx)).unwrap() {
            WorkbookSourceStep::Entry => break,
            WorkbookSourceStep::NeedPathBytes(_) | WorkbookSourceStep::Complete => panic!("workbook entry unavailable"),
            _ => {}
        }
    }
    let mut groups = None;
    assert!(caller.host_turn(|cx| {
        let entries = entries.as_ref().unwrap();
        GroupInventory::receive(entries.authority(cx)?, entries.source(cx)?, &mut groups, cx)
    }).unwrap());
    let mut inventory = None;
    assert!(caller.host_turn(|cx| WorkbookInventoryContinuation::receive(&mut entries, &mut inventory, cx)).unwrap());
    assert!(caller.host_turn(|cx| inventory.as_mut().unwrap().attach_inventory(&mut groups, cx)).unwrap());
    let mut complete = false;
    for _ in 0..maximum {
        match caller.host_turn(|cx| inventory.as_mut().unwrap().advance(cx)).unwrap() {
            WorkbookInventoryStep::Sheet => {
                inventory_sheet(caller, inventory.as_mut().unwrap(), maximum);
                for _ in 0..maximum {
                    if caller.host_turn(|cx| inventory.as_mut().unwrap().acknowledge(cx)).unwrap() { break; }
                }
            }
            WorkbookInventoryStep::Complete => { complete = true; break; }
            WorkbookInventoryStep::NeedPathBytes(_) => panic!("workbook path capacity"),
            _ => {}
        }
    }
    assert!(complete);
    let mut second_path = [0u8; 4096];
    let mut second = None;
    assert!(caller.host_turn(|cx| WorkbookSource::receive(proof, owner, generation, revision, &mut second_path, &mut second, cx)).unwrap());
    for _ in 0..maximum {
        match caller.host_turn(|cx| second.as_mut().unwrap().advance(cx)).unwrap() {
            WorkbookSourceStep::Entry => break,
            WorkbookSourceStep::NeedPathBytes(_) | WorkbookSourceStep::Complete => panic!("materialized sheet unavailable"),
            _ => {}
        }
    }
    let mut sheet_path = [0u8; 4096];
    let mut target = None;
    assert!(caller.host_turn(|cx| WorksheetTarget::receive(second.as_ref().unwrap(), &mut sheet_path, &mut target, cx)).unwrap());
    ready_target(caller, &mut target, maximum);
    let mut frontier = None;
    assert!(caller.host_turn(|cx| SheetCellWork::receive(inventory.as_ref().unwrap(), target.as_ref().unwrap(), &mut frontier, cx)).unwrap());
    for _ in 0..maximum {
        if caller.host_turn(|cx| frontier.as_mut().unwrap().advance(cx)).unwrap() == semio_s_artifact_stdio_xlsx_base_reference_work::sheet_cells::SheetCellStep::Ready { break; }
    }
    let mut foreign_caller = OriginalFixtureCaller::admit().unwrap();
    held_materialized_scalar(caller, &mut foreign_caller, &mut frontier, read, foreign_read, maximum);
    foreign_caller.retire_host().unwrap();
    assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| SheetCellWork::close(&mut frontier, cx))).unwrap());
    drop(frontier);
    assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| WorksheetTarget::close(&mut target, cx))).unwrap());
    drop(target);
    assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| WorkbookSource::close(&mut second, cx))).unwrap());
    for _ in 0..maximum {
        if caller.host_turn(|cx| cx.with_original_retirement(|cx| WorkbookInventoryContinuation::close(&mut inventory, cx))).unwrap() { break; }
    }
    assert!(inventory.is_none());
}

fn ready_target(caller: &mut OriginalFixtureCaller, target: &mut Option<WorksheetTarget<'_, '_>>, maximum: u64) {
    for _ in 0..maximum {
        match caller.host_turn(|cx| target.as_mut().unwrap().advance(cx)).unwrap() {
            WorksheetTargetStep::Ready => return,
            WorksheetTargetStep::NeedPathBytes(_) => panic!("worksheet path capacity"),
            _ => {}
        }
    }
    panic!("worksheet target did not complete")
}

fn inventory_sheet<'a>(caller: &mut OriginalFixtureCaller, inventory: &mut WorkbookInventoryContinuation<'a>, maximum: u64) {
    let (source, inventory) = caller.host_turn(move |cx| inventory.parts(cx).map_err(Into::into)).unwrap();
    let mut path = [0u8; 4096];
    let mut target = None;
    assert!(caller.host_turn(|cx| WorksheetTarget::receive(source, &mut path, &mut target, cx)).unwrap());
    ready_target(caller, &mut target, maximum);
    let mut groups = None;
    assert!(caller.host_turn(|cx| SheetGroupWork::receive(target.as_ref().unwrap(), &mut groups, cx)).unwrap());
    let mut complete = false;
    for _ in 0..maximum {
        match caller.host_turn(|cx| groups.as_mut().unwrap().advance(cx)).unwrap() {
            SheetGroupStep::Ready => {
                let mut appended = false;
                for _ in 0..maximum {
                    if matches!(caller.host_turn(|cx| inventory.advance(groups.as_ref().unwrap(), cx)).unwrap(), InventoryStep::Appended) { appended = true; break; }
                }
                assert!(appended);
                assert!(caller.host_turn(|cx| groups.as_mut().unwrap().acknowledge(cx)).unwrap());
            }
            SheetGroupStep::Complete => { complete = true; break; }
            _ => {}
        }
    }
    assert!(complete);
    assert!(caller.host_turn(|cx| inventory.finish_sheet(groups.as_ref().unwrap(), cx)).unwrap());
    for _ in 0..maximum {
        if caller.host_turn(|cx| cx.with_original_retirement(|cx| SheetGroupWork::close(&mut groups, cx))).unwrap() { break; }
    }
    assert!(groups.is_none());
    drop(groups);
    assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| WorksheetTarget::close(&mut target, cx))).unwrap());
}

/// 🔐 Exercises real owner transfers and the certificate without constructing a synthetic Original.
pub(super) fn held_materialized_scalar<'a, 'b, 'c>(caller: &mut OriginalFixtureCaller, foreign_caller: &mut OriginalFixtureCaller, frontier: &mut Option<SheetCellWork<'a, 'b, 'c>>, read: &OriginalWorksheetRead, foreign_read: &OriginalWorksheetRead, maximum: u64) {
    let before = caller.host_turn(|cx| {
        let cell = frontier.as_ref().expect("held frontier");
        let SheetCellView::Materialized(value) = cell.materialized_cell(read, cx)? else { panic!("expected a materialized cell") };
        Ok((value.part_index, value.position.path, std::ptr::from_ref(value.original_root) as usize, read.lease()))
    }).unwrap();
    let mut owned = None;
    assert!(!caller.host_turn(|cx| {
        let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
        cx.with_retained_loan(grant, |cx| OwnedCells::receive(frontier, &mut owned, cx))
    }).unwrap());
    assert!(frontier.is_some() && owned.is_none());
    assert!(caller.host_turn(|cx| OwnedCells::receive(frontier, &mut owned, cx)).unwrap());
    assert!(frontier.is_none());
    assert!(foreign_caller.host_turn(|cx| owned.as_ref().unwrap().get(cx).map(|_| ()).map_err(Into::into)).is_err());
    {
        let owner = owned.as_ref().unwrap();
        let cell = caller.host_turn(|cx| owner.get(cx).map_err(Into::into)).unwrap();
        let after = caller.host_turn(|cx| {
            let SheetCellView::Materialized(value) = cell.materialized_cell(read, cx)? else { panic!("cell view changed") };
            Ok((value.part_index, value.position.path, std::ptr::from_ref(value.original_root) as usize, read.lease()))
        }).unwrap();
        assert_eq!(after, before);
        assert!(caller.host_turn(|cx| cell.materialized_cell(foreign_read, cx).map(|_| ()).map_err(Into::into)).is_err());
        let mut scan = None;
        assert!(caller.host_turn(|cx| FormulaCellWork::receive(cell, &mut scan, cx)).unwrap());
        assert_eq!(caller.host_turn(|cx| {
            let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
            cx.with_retained_loan(grant, |cx| scan.as_mut().unwrap().advance(cx))
        }).unwrap(), FormulaCellStep::Waiting);
        for _ in 0..maximum {
            let step = caller.host_turn(|cx| scan.as_mut().unwrap().advance(cx)).unwrap();
            if step == FormulaCellStep::Ready { break; }
        }
        assert_eq!(caller.host_turn(|cx| scan.as_ref().unwrap().kind(cx).map_err(Into::into)).unwrap(), Some(FormulaCellKind::Scalar));
        let mut certificate = None;
        assert!(!caller.host_turn(|cx| {
            let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
            cx.with_retained_loan(grant, |cx| NoFormulaCertificate::receive(scan.as_ref().unwrap(), read, &mut certificate, cx))
        }).unwrap());
        assert!(certificate.is_none());
        assert!(caller.host_turn(|cx| NoFormulaCertificate::receive(scan.as_ref().unwrap(), read, &mut certificate, cx)).unwrap());
        assert!(caller.host_turn(|cx| certificate.as_ref().unwrap().matches_cell(cell, read, cx).map_err(Into::into)).unwrap());
        assert!(!caller.host_turn(|cx| certificate.as_ref().unwrap().matches_cell(cell, foreign_read, cx).map_err(Into::into)).unwrap());
        assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| NoFormulaCertificate::close(&mut certificate, cx))).unwrap());
        drop(certificate);
        assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| FormulaCellWork::close(&mut scan, cx))).unwrap());
    }
    assert!(foreign_caller.host_turn(|cx| cx.with_original_retirement(|cx| OwnedCells::close(&mut owned, frontier, cx))).is_err());
    assert!(owned.is_some() && frontier.is_none());
    assert!(!caller.host_turn(|cx| cx.with_original_retirement(|cx| {
        let mut grant = cx.retained_grant(); grant.maximum_copy_bytes = 0;
        cx.with_retained_loan(grant, |cx| OwnedCells::close(&mut owned, frontier, cx))
    })).unwrap());
    assert!(owned.is_some() && frontier.is_none());
    assert!(caller.host_turn(|cx| cx.with_original_retirement(|cx| OwnedCells::close(&mut owned, frontier, cx))).unwrap());
    assert!(owned.is_none() && frontier.is_some());
    let returned = caller.host_turn(|cx| {
        let SheetCellView::Materialized(value) = frontier.as_ref().unwrap().materialized_cell(read, cx)? else { panic!("returned view changed") };
        Ok((value.part_index, value.position.path, std::ptr::from_ref(value.original_root) as usize, read.lease()))
    }).unwrap();
    assert_eq!(returned, before);
}
