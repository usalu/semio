//! 🧩 Composed structural authority for a new worksheet against its original package.

use super::{WorksheetAppendMetadataCursor, WorksheetAppendRoster, WorksheetAppendRosterCursor, WorksheetInsertInventory, WorksheetInsertInventoryCursor, XlsxDiff};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

/// 🔒 Connects the four structural insertion lanes and their workbook metadata to one original root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetAppendStructuralProof {
    source: (usize, usize, usize),
    inventory: WorksheetInsertInventory,
    roster: WorksheetAppendRoster,
}

impl WorksheetAppendStructuralProof {
    /// 📦 Returns the original package indexes and authenticated worksheet part ordinal.
    pub fn inventory(self) -> WorksheetInsertInventory { self.inventory }

    /// 📋 Returns the original workbook roster and authenticated authored entry.
    pub fn roster(self) -> WorksheetAppendRoster { self.roster }

    /// 🎯 Qualifies only the same immutable snapshot, located workbook part and candidate diff.
    pub fn matches(self, original: &XlsxSnapshot, workbook_part: usize, diff: &XlsxDiff) -> bool {
        self.source == scope(original, workbook_part, diff)
    }
}

#[derive(Clone, Copy, Debug, Default)]
enum Stage {
    #[default]
    Inventory,
    Roster,
    Metadata,
}

/// 🧭 Checks the structural append and original workbook metadata in paid-size work turns.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAppendStructuralCursor {
    stage: Stage,
    source: Option<(usize, usize, usize)>,
    inventory: WorksheetInsertInventoryCursor,
    roster: WorksheetAppendRosterCursor,
    metadata: WorksheetAppendMetadataCursor,
    checked_inventory: Option<WorksheetInsertInventory>,
    checked_roster: Option<WorksheetAppendRoster>,
    proof: Option<WorksheetAppendStructuralProof>,
}

impl WorksheetAppendStructuralCursor {
    /// ⏭ Checks a candidate against the workbook part authenticated by original-source discovery.
    pub fn advance(&mut self, original: &XlsxSnapshot, workbook_part: usize, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, Option<WorksheetAppendStructuralProof>), &'static str> {
        let source = scope(original, workbook_part, diff);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet append structural proof source changed");
        }
        if maximum_work == 0 || self.proof.is_some() {
            return Ok((0, self.proof));
        }
        let root = original.xml_parts.get(workbook_part).and_then(|part| part.document.root.as_ref())
            .ok_or("original workbook root is missing")?;
        self.source = Some(source);
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                Stage::Inventory => {
                    let (used, ready) = self.inventory.advance(original, workbook_part, diff, remaining)?;
                    remaining -= used;
                    let Some(inventory) = ready else { break };
                    self.checked_inventory = Some(inventory);
                    Stage::Roster
                }
                Stage::Roster => {
                    let (used, ready) = self.roster.advance(root, diff, remaining)?;
                    remaining -= used;
                    let Some(roster) = ready else { break };
                    self.checked_roster = Some(roster);
                    Stage::Metadata
                }
                Stage::Metadata => {
                    let roster = self.checked_roster.ok_or("original worksheet roster is missing")?;
                    let (used, ready) = self.metadata.advance(root, roster.entry.location.namespace, roster.sheet_count, diff, remaining)?;
                    remaining -= used;
                    if !ready { break; }
                    let inventory = self.checked_inventory.ok_or("original worksheet package inventory is missing")?;
                    self.proof = Some(WorksheetAppendStructuralProof { source, inventory, roster });
                    return Ok((maximum_work - remaining, self.proof));
                }
            };
        }
        Ok((maximum_work - remaining, None))
    }
}

fn scope(original: &XlsxSnapshot, workbook_part: usize, diff: &XlsxDiff) -> (usize, usize, usize) {
    (std::ptr::from_ref(original) as usize, std::ptr::from_ref(diff) as usize, workbook_part)
}
