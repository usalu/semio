//! 📚 Scans the original workbook roster before admitting a retained worksheet append.

use semio_s_artifact_stdio_xlsx_base_workbook_selection::{
    WorksheetPartCursor, WorksheetRelationshipCursor,
    sheet_inert::SheetInertScan,
    workbook_entries::{WorkbookEntriesCursor, WorkbookEntryStatus},
    workbook_source::{WorkbookPartStorage, WorkbookXmlPart},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xlsx_base_vocabulary::{REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT};
use semio_s_artifact_stdio_zip::opc::{OpcTargetMode, RelationshipTargetCursor};

#[derive(Clone, Copy, PartialEq, Eq)]
enum RosterStep {
    Progress,
    NeedPathBytes(usize),
    Eligible(usize),
    Ineligible,
}

#[derive(Default)]
enum Phase {
    #[default]
    Entry,
    Relationship,
    Normalize,
    Part,
    Scan,
    Acknowledge,
    Complete,
    Rejected,
}

/// 🧮 Enumerates the original worksheets. The caller retains the prepared buffer through each target resolution.
#[derive(Default)]
struct AppendRosterScan {
    phase: Phase,
    entries: WorkbookEntriesCursor,
    relationship: WorksheetRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    sheet: SheetInertScan,
    count: usize,
}

impl AppendRosterScan {
    fn status(&self, source: &impl WorkbookPartStorage, owner: &[u8], path_bytes: usize) -> Result<RosterStep, &'static str> {
        match self.phase {
            Phase::Complete => Ok(RosterStep::Eligible(self.count)),
            Phase::Rejected => Ok(RosterStep::Ineligible),
            Phase::Normalize => {
                let target = self.relationship.target(source.opc_package()).ok_or("worksheet relationship missing")?;
                let need = RelationshipTargetCursor::required_capacity(owner, target);
                Ok(if path_bytes < need { RosterStep::NeedPathBytes(need) } else { RosterStep::Progress })
            }
            _ => Ok(RosterStep::Progress),
        }
    }

    fn advance(
        &mut self, source: &impl WorkbookPartStorage, workbook: &XmlNode, owner: &[u8], path: &mut [u8],
    ) -> Result<RosterStep, &'static str> {
        let step = self.status(source, owner, path.len())?;
        if step != RosterStep::Progress { return Ok(step); }
        match self.phase {
            Phase::Entry => {
                let (_, step) = self.entries.advance(workbook, 1)?;
                self.phase = match step {
                    WorkbookEntryStatus::Progress => Phase::Entry,
                    WorkbookEntryStatus::Ready => Phase::Relationship,
                    WorkbookEntryStatus::Complete => Phase::Complete,
                };
            }
            Phase::Relationship => {
                let (_, _, id) = self.entries.entry(workbook)?.ok_or("worksheet entry missing")?;
                if self.relationship.advance(source.opc_package(), owner, id, 1).1 {
                    let package = source.opc_package();
                    let relation = self.relationship.owner_index().and_then(|owner| package.relationships.as_rows().get(owner))
                        .and_then(|(_, rows)| rows.get(self.relationship.relationship_index()?));
                    let worksheet = relation.is_some_and(|row| row.target_mode == OpcTargetMode::Internal
                        && matches!(row.rel_type.as_str(), REL_TYPE_WORKSHEET | REL_TYPE_WORKSHEET_STRICT));
                    self.phase = if worksheet { Phase::Normalize } else { Phase::Rejected };
                }
            }
            Phase::Normalize => {
                let target = self.relationship.target(source.opc_package()).ok_or("worksheet relationship missing")?;
                let mut unit = 1;
                if self.target.advance(owner, target, path, &mut unit) { self.phase = Phase::Part; }
            }
            Phase::Part => {
                let range = self.target.result_range(path.len()).ok_or("worksheet path incomplete")?;
                if self.part.advance(source, &path[range], 1).1 {
                    self.root(source)?;
                    self.phase = Phase::Scan;
                }
            }
            Phase::Scan => {
                self.sheet.advance(self.root(source)?)?;
                self.phase = match self.sheet.decision() {
                    None => Phase::Scan,
                    Some(true) => Phase::Acknowledge,
                    Some(false) => Phase::Rejected,
                };
            }
            Phase::Acknowledge => {
                self.entries.acknowledge(workbook, 1)?;
                self.count = self.count.checked_add(1).ok_or("worksheet roster count overflow")?;
                self.relationship = WorksheetRelationshipCursor::default();
                self.target = RelationshipTargetCursor::default();
                self.part = WorksheetPartCursor::default();
                self.sheet = SheetInertScan::default();
                self.phase = Phase::Entry;
            }
            Phase::Complete | Phase::Rejected => unreachable!(),
        }
        self.status(source, owner, path.len())
    }

    fn root<'a>(&self, source: &'a impl WorkbookPartStorage) -> Result<&'a XmlNode, &'static str> {
        let part = self.part.part_index().and_then(|index| source.xml_part_at(index)).ok_or("worksheet part missing")?;
        part.root_element().ok_or("worksheet root missing")
    }
}

use super::worksheet_append_driver::{admitted, changed, idle, with_bytes};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_framework_value::{
    native_decoding::allocate_empty_vec, retained_clone::RetainedCloneRef,
    RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::StoreWorkbookSource;
use std::mem::{ManuallyDrop, size_of};

const ROSTER_BATCH: usize = 64;

#[derive(Default)]
pub(super) struct RetainedRosterScan {
    scan: AppendRosterScan,
    path: ManuallyDrop<Option<Vec<u8>>>,
    needed: usize,
    count: Option<usize>,
}

impl RetainedRosterScan {
    pub(super) fn count(&self) -> Option<usize> { self.count }

    pub(super) fn quote(&self, allowance: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if allowance == 0 { return Ok(idle()); }
        let fixed = with_bytes(RetirementDemand::default(), size_of::<Self>())?;
        let (len, capacity) = self.path.as_ref().map_or((0, 0), |path| (path.len(), path.capacity()));
        if capacity < self.needed {
            return Ok((RetirementDemand { capacity_bytes: self.needed, release_bytes: capacity, ..fixed }, 1));
        }
        let allowed = allowance.min(ROSTER_BATCH);
        if len < self.needed {
            let count = (self.needed - len).min(allowed);
            return Ok((with_bytes(fixed, count)?, count as u64));
        }
        let (projection, work) = StoreWorkbookSource::projection_quote::<XlsxSnapshot>()?;
        let projection_work = usize::try_from(work).map_err(|_| changed())?;
        let scan = allowance.saturating_sub(projection_work).min(ROSTER_BATCH);
        if scan == 0 { return Ok(idle()); }
        Ok((with_bytes(projection, fixed.copy_bytes)?, work.checked_add(scan as u64).ok_or_else(changed)?))
    }

    pub(super) fn advance(
        &mut self, original: RetainedCloneRef<'_, XlsxSnapshot>, workbook: &StoreWorkbookSource, allowance: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let (demand, work) = self.quote(allowance)?;
        if !admitted(effect, demand, work)? { return Ok(Default::default()); }
        let (len, capacity) = self.path.as_ref().map_or((0, 0), |path| (path.len(), path.capacity()));
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        if capacity < self.needed {
            if !effect.performed(work)? { return Ok(Default::default()); }
            let path = allocate_empty_vec(demand.capacity_bytes, effect.actual()).map_err(|error| error.with_retained_progress(progress))?;
            drop(self.path.replace(path));
            progress.retained_capacity_bytes = demand.capacity_bytes;
            progress.released_bytes = demand.release_bytes;
        } else if len < self.needed {
            if !effect.performed(work)? { return Ok(Default::default()); }
            let count = usize::try_from(work).map_err(|_| changed())?;
            let path = self.path.as_mut().ok_or_else(changed)?;
            path.resize(len + count, 0);
            progress.copied_bytes += count;
        } else {
            let (_, projected_work) = StoreWorkbookSource::projection_quote::<XlsxSnapshot>()?;
            let Some((part, projected)) = workbook.project(original, effect).result? else { return Err(changed()); };
            let scan_work = work.checked_sub(projected_work).ok_or_else(changed)?;
            if !effect.performed(scan_work)? { return Ok(projected); }
            progress = progress.saturating_add(projected);
            let owner = workbook.normalized_path(original, effect).map_err(|error| error.with_retained_progress(progress))?;
            let path = self.path.as_deref_mut().unwrap_or(&mut []);
            let root = part.root();
            for _ in 0..scan_work {
                let step = self.scan.advance(original.get(), root.get(), owner, path)
                    .map_err(|detail| ValueError::literal(ValueRefusalKind::InvalidValue, detail).with_retained_progress(progress))?;
                match step {
                    RosterStep::Progress => {}
                    RosterStep::NeedPathBytes(need) => { self.needed = need; break; }
                    RosterStep::Eligible(count) => { self.count = Some(count); break; }
                    RosterStep::Ineligible => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "original workbook is not eligible for a retained worksheet append").with_retained_progress(progress)),
                }
            }
        }
        Ok(progress)
    }

    pub(super) fn path_retire_demand(&self) -> Option<RetirementDemand> {
        Some(RetirementDemand {
            copy_bytes: size_of::<Option<Vec<u8>>>(), release_bytes: self.path.as_ref()?.capacity(), depth: 1,
            ..Default::default()
        })
    }

    pub(super) fn retire_path(&mut self, demand: RetirementDemand) -> RetainedCloneProgress {
        drop(self.path.take());
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }
    }
}

impl Drop for RetainedRosterScan {
    fn drop(&mut self) {
        assert!(self.path.is_none() || std::thread::panicking(), "worksheet roster requires paid path retirement");
    }
}
