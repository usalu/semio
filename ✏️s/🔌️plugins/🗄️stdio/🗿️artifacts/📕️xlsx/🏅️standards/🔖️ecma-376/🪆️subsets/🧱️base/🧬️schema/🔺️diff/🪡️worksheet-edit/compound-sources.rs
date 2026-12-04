//! 🔗 Composes the resident structural and successor source aliases.
use super::{anchor_commit_sources::WorksheetAnchorCommitSources, authored_insertion::compound_anchor::{BoundCompoundWorksheetAnchor,BoundCompoundWorksheetCell}};
use semio_framework_value::ValueError;
use super::sparse_swap::WorksheetChildrenTarget;

impl super::commit_sources::WorksheetCommitSources {
    /// 🔗 Reborrows the compound row, structural node, and successor through all four resident aliases.
    pub fn compound<'a>(
        &'a self, anchors: &'a WorksheetAnchorCommitSources,
    ) -> Result<BoundCompoundWorksheetAnchor<'a, 'a>, ValueError> {
        let (parent, node) = self.inspect()?;
        let (successor, anchor) = anchors.inspect()?;
        let WorksheetChildrenTarget::Row { part, sheet_data, row } = self.target else { return Err(changed()); };
        if self.is_replacement() || anchors.target() != (part, sheet_data, row) {
            return Err(changed());
        }
        let structural = match self.is_removal() {
            false => BoundCompoundWorksheetCell::Insert(node),
            true => BoundCompoundWorksheetCell::Remove(node),
        };
        Ok(BoundCompoundWorksheetAnchor {
            parent, structural, successor, anchor, part_index: part, sheet_data_index: sheet_data, row_index: row,
            structural_index: self.index(), successor_index: anchors.successor_index(), issuer: self.issuer,
        })
    }

}

fn changed()->ValueError{ValueError::invariant("worksheet compound aliases refer to different original parts")}
