//! 🔄 Exact original and authored provenance for one replaced cell in a worksheet row.
use super::{RetainedXmlChildrenDiff, RetainedXmlDiff, RetainedXmlNodeDiff, ValueError, XmlNode, changed, descend, worksheet_delta};

/// 📍 Identifies both cell payloads at the same original physical coordinate.
pub struct AuthoredCellReplacement<'original, 'authored> {
    pub sheet_data: usize,
    pub row: usize,
    pub cell: usize,
    pub original: &'original XmlNode,
    pub authored: &'authored XmlNode,
}

/// 🔎 Selects one whole-cell replacement without applying any part of the authored diff.
pub fn discover_cell_replacement<'original, 'authored>(
    root: &'original XmlNode,
    document: &'authored RetainedXmlDiff,
) -> Result<AuthoredCellReplacement<'original, 'authored>, ValueError> {
    let (sheet_data, sheet, rows) = worksheet_delta(Some(root), document)?;
    let (row, delta, cells) = descend(sheet, rows)?;
    let (cell, authored) = replacement_edit(delta)?;
    let original @ XmlNode::Element { .. } = cells.get(cell).ok_or_else(changed)? else {
        return Err(changed());
    };
    Ok(AuthoredCellReplacement { sheet_data, row, cell, original, authored })
}

pub(super) fn replacement_edit(delta: &RetainedXmlChildrenDiff) -> Result<(usize, &XmlNode), ValueError> {
    let (cell, node) = match (delta.removed.as_slice(), delta.added.as_slice(), delta.modified.as_slice()) {
        ([], [], [entry]) => {
            let RetainedXmlNodeDiff::Replace { node: Some(node) } = &entry.diff else { return Err(changed()); };
            (entry.index, node)
        }
        ([removed], [added], []) if *removed == added.index => (*removed, &added.item),
        _ => return Err(changed()),
    };
    if !matches!(node, XmlNode::Element { .. }) { return Err(changed()); }
    Ok((cell, node))
}

use super::{BoundWorksheetEdit, IndexedEditKind, WorksheetChildrenTarget, WorksheetPartBinding, WorksheetPartStorage, WorksheetPatchStorage, part_changed};
use super::compound_anchor::{authored_row, original_row};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand,
    retained_clone::{RetainedCloneRef, retained_clone_grant_admits},
};
use std::mem::size_of;

/// 🪢 Binds the exact original cell alongside the wholly authored replacement.
pub struct BoundCellReplacement<'original, 'authored> {
    pub edit: BoundWorksheetEdit<'original, 'authored>,
    pub original: RetainedCloneRef<'original, XmlNode>,
}

impl WorksheetPartBinding {
    /// 📏 Quotes the original row, original cell and nested authored replacement projections.
    pub fn cell_replacement_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<BoundCellReplacement<'static, 'static>>>(), depth: 1, ..Default::default() }
    }

    /// ⛽ Quotes bounded original-source authentication and the three projections.
    pub fn cell_replacement_work<S, D>() -> Result<u64, ValueError> {
        let source = RetainedCloneRef::<S>::projection_work_demand(6)?;
        let patch = RetainedCloneRef::<D>::projection_work_demand(6)?;
        source.checked_mul(2).and_then(|work| work.checked_add(patch)).and_then(|work| work.checked_add(9)).ok_or_else(part_changed)
    }

    /// 🪪 Reissues only the original and authored cells from the verified worksheet part.
    pub fn project_cell_replacement<'original, 'authored, S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'original, S>, diff: RetainedCloneRef<'authored, D>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<BoundCellReplacement<'original, 'authored>>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::cell_replacement_demand();
            let work = Self::cell_replacement_work::<S, D>()?;
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < work || !effect.performed(1)?
            {
                return Ok(None);
            }
            if !self.authorizes_sources(snapshot, diff, effect)? {
                return Err(part_changed());
            }
            if !effect.performed(work - 1)? {
                return Ok(None);
            }
            let part = self.part;
            let modification = self.modification;
            let root = snapshot.get().worksheet_root(part).ok_or_else(part_changed)?;
            let document = diff.get().worksheet_modification_document(modification).ok_or_else(part_changed)?;
            let chosen = discover_cell_replacement(root, document)?;
            let AuthoredCellReplacement { sheet_data, row, cell, .. } = chosen;
            let parent = snapshot.project(0, |source| original_row(source, part, sheet_data, row).expect("checked replacement row"));
            let original = parent.project(1, |row| &super::children(Some(row)).expect("checked row cells")[cell]);
            let node = diff.project(1, |source| {
                replacement_edit(authored_row(source, modification)).expect("proved cell replacement").1
            });
            Ok(Some(BoundCellReplacement {
                original,
                edit: BoundWorksheetEdit {
                    parent, node, kind: IndexedEditKind::Modified, target: WorksheetChildrenTarget::Row { part, sheet_data, row },
                    index: cell, issuer: self.issuer,
                    progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() },
                },
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
