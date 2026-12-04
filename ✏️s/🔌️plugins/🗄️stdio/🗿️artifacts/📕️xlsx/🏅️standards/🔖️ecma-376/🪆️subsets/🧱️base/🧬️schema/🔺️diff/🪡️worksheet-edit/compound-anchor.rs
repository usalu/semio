//! 🧷 Bounded discovery of a structural cell edit paired with its successor attribute patch.
use super::{RetainedXmlDiff, RetainedXmlNodeDiff, ValueError, XmlNode, changed, descend, worksheet_delta};

/// 🔀 The physical structural change and its source-owned node.
pub enum CompoundWorksheetCellAction<'original, 'authored> {
    Insert { index: usize, node: &'authored XmlNode },
    Remove { index: usize, node: &'original XmlNode },
}

/// 📍 The single original successor paired with a structural edit in the same row.
pub struct CompoundWorksheetAnchor<'original, 'authored> {
    pub sheet_data: usize,
    pub row: usize,
    pub successor: usize,
    pub original_successor: &'original XmlNode,
    pub authored_anchor: &'authored RetainedXmlNodeDiff,
    pub action: CompoundWorksheetCellAction<'original, 'authored>,
}

/// 🔎 Selects exact original and authored nodes before the structural change shifts coordinates.
pub fn discover_successor_anchor<'original, 'authored>(
    root: &'original XmlNode,
    document: &'authored RetainedXmlDiff,
) -> Result<CompoundWorksheetAnchor<'original, 'authored>, ValueError> {
    let (sheet_data, sheet, rows) = worksheet_delta(Some(root), document)?;
    let (row, delta, cells) = descend(sheet, rows)?;
    let [anchor] = delta.modified.as_slice() else { return Err(changed()) };
    let original_successor = cells.get(anchor.index).ok_or_else(changed)?;
    let RetainedXmlNodeDiff::Element(patch) = &anchor.diff else { return Err(changed()) };
    if !matches!(original_successor, XmlNode::Element { .. })
        || patch.attributes.is_none() || patch.children.is_some() || patch.name.is_some()
    {
        return Err(changed());
    }
    let action = match (delta.added.as_slice(), delta.removed.as_slice()) {
        ([added], []) if added.index <= anchor.index && matches!(&added.item, XmlNode::Element { .. }) => {
            CompoundWorksheetCellAction::Insert { index: added.index, node: &added.item }
        }
        ([], [index]) if *index < anchor.index => {
            let removed = cells.get(*index).ok_or_else(changed)?;
            if !matches!(removed, XmlNode::Element { .. }) {
                return Err(changed());
            }
            CompoundWorksheetCellAction::Remove { index: *index, node: removed }
        }
        _ => return Err(changed()),
    };
    Ok(CompoundWorksheetAnchor {
        sheet_data, row, successor: anchor.index, original_successor, authored_anchor: &anchor.diff, action,
    })
}

use super::{BoundWorksheetEdit, IndexedEditKind, WorksheetChildrenTarget, WorksheetPartBinding, WorksheetPartStorage, WorksheetPatchStorage, part_changed};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits},
};
use std::mem::size_of;

/// 🧭 Lent structural operation from its true authored or original Source.
pub enum BoundCompoundWorksheetCell<'original, 'authored> {
    Insert(RetainedCloneRef<'authored, XmlNode>),
    Remove(RetainedCloneRef<'original, XmlNode>),
}

/// 📦 Exact original row, sibling, and authored nested patch for a compound worksheet candidate.
pub struct BoundCompoundWorksheetAnchor<'original, 'authored> {
    pub parent: RetainedCloneRef<'original, XmlNode>,
    pub structural: BoundCompoundWorksheetCell<'original, 'authored>,
    pub successor: RetainedCloneRef<'original, XmlNode>,
    pub anchor: RetainedCloneRef<'authored, RetainedXmlNodeDiff>,
    pub part_index: usize,
    pub sheet_data_index: usize,
    pub row_index: usize,
    pub structural_index: usize,
    pub successor_index: usize,
    pub issuer: OriginalSourceTurnIssuerIdentity,
}

impl BoundCompoundWorksheetAnchor<'_, '_> {
    /// 🔗 Reuses the original worksheet capture and structural source aliases for both edit shapes.
    pub fn structural_sources(&self) -> BoundWorksheetEdit<'_, '_> {
        let (kind, node) = match &self.structural {
            BoundCompoundWorksheetCell::Insert(node) => (IndexedEditKind::Added, *node),
            BoundCompoundWorksheetCell::Remove(node) => (IndexedEditKind::Removed, *node),
        };
        BoundWorksheetEdit {
            parent: self.parent,
            node,
            kind,
            target: WorksheetChildrenTarget::Row { part: self.part_index, sheet_data: self.sheet_data_index, row: self.row_index },
            index: self.structural_index,
            issuer: self.issuer,
            progress: Default::default(),
        }
    }
}

impl WorksheetPartBinding {
    /// 📏 Quotes the fixed source references and physical coordinates of a verified compound shape.
    pub fn compound_anchor_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<BoundCompoundWorksheetAnchor<'static, 'static>>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// ⛽ Quotes matching the part, inspecting its fixed-depth row shape, and issuing four projections.
    pub fn compound_anchor_work<S, D>() -> Result<u64, ValueError> {
        let projection = RetainedCloneRef::<S>::projection_work_demand(6)?;
        let nested = RetainedCloneRef::<D>::projection_work_demand(6)?;
        projection.checked_mul(3).and_then(|work| work.checked_add(nested))
            .and_then(|work| work.checked_add(9)).ok_or_else(part_changed)
    }

    /// 🪪 Reissues only the exact sibling and nested patch from the same matched Store sources.
    pub fn project_compound_anchor<'original, 'authored, S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self,
        snapshot: RetainedCloneRef<'original, S>,
        diff: RetainedCloneRef<'authored, D>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(BoundCompoundWorksheetAnchor<'original, 'authored>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::compound_anchor_demand();
            let work = Self::compound_anchor_work::<S, D>()?;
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
            let root = snapshot.get().worksheet_root(self.part).ok_or_else(part_changed)?;
            let document = diff.get().worksheet_modification_document(self.modification).ok_or_else(part_changed)?;
            let chosen = discover_successor_anchor(root, document)?;
            let sheet_data = chosen.sheet_data;
            let row = chosen.row;
            let successor_index = chosen.successor;
            let part = self.part;
            let modification = self.modification;
            let (structural_index, structural) = match chosen.action {
                CompoundWorksheetCellAction::Insert { index, .. } => {
                    let source = diff.project(1, |source| &authored_row(source, modification).added[0].item);
                    (index, BoundCompoundWorksheetCell::Insert(source))
                }
                CompoundWorksheetCellAction::Remove { index, .. } => {
                    let source = snapshot.project(1, |source| &super::children(Some(original_row(source, part, sheet_data, row).expect("checked compound worksheet row"))).expect("checked worksheet cells")[index]);
                    (index, BoundCompoundWorksheetCell::Remove(source))
                }
            };
            let bound = BoundCompoundWorksheetAnchor {
                parent: snapshot.project(0, |source| original_row(source, part, sheet_data, row).expect("checked compound worksheet row")),
                structural,
                successor: snapshot.project(2, |source| &super::children(Some(original_row(source, part, sheet_data, row).expect("checked compound worksheet row"))).expect("checked worksheet cells")[successor_index]),
                anchor: diff.project(2, |source| &authored_row(source, modification).modified[0].diff),
                part_index: part,
                sheet_data_index: sheet_data,
                row_index: row,
                structural_index,
                successor_index,
                issuer: self.issuer,
            };
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(Some((bound, progress)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

pub(super) fn original_row<S: WorksheetPartStorage>(source: &S, part: usize, sheet_data: usize, row: usize) -> Option<&XmlNode> {
    let root = source.worksheet_root(part)?;
    let data = super::children(Some(root)).ok()?.get(sheet_data)?;
    super::children(Some(data)).ok()?.get(row)
}

pub(super) fn authored_row<D: WorksheetPatchStorage>(source: &D, modification: usize) -> &super::RetainedXmlChildrenDiff {
    let document = source.worksheet_modification_document(modification).expect("checked compound worksheet document");
    let root = super::children_diff(document.root.as_ref().expect("checked compound worksheet difference")).expect("checked root children");
    let data = super::children_diff(&root.modified[0].diff).expect("checked sheetData children");
    super::children_diff(&data.modified[0].diff).expect("checked row children")
}
