//! 📥️ Converts a frozen preview and its guarded pin changes without adopting other solver poses.

use super::{Auditor, PinAudit, PlanarPlacement};
use crate::inferences::conversion::PlacementIndex;
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dPlacement, Nest2dSnapshot};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::change_copy_states::{ChangeCopyStates, CopyState2d};
use std::sync::Arc;

enum Phase { Changes, Parts, Stock, Committed, Displayed, Adopted, Complete, Done }

/// 🚫️ Refuses an inconsistent captured copy instead of silently omitting it from the proof.
#[derive(Debug, PartialEq, Eq)]
pub enum PinAuditInputError {
    Misaddressed(Nest2dInstanceKey),
    MissingInventory(Nest2dInstanceKey),
    NonPinChange(Nest2dInstanceKey),
}

/// 📋️ Frozen document and displayed poses resolved to one problem's inventory indices.
#[derive(Default)]
pub struct PinAuditRows {
    committed: Vec<PlanarPlacement>,
    displayed: Vec<PlanarPlacement>,
    adopted: Vec<PlanarPlacement>,
}

impl PinAuditRows {
    /// 🪺️ Tells the caller whether an exact geometry proof is necessary.
    pub fn has_adoptions(&self) -> bool { !self.adopted.is_empty() }

    /// ✅️ Starts the audit with geometry built from the same frozen document.
    pub fn start(self, auditor: Arc<Auditor>) -> PinAudit {
        PinAudit::new(auditor, self.committed, self.displayed, self.adopted)
    }
}

/// 🧷️ Prepares exactly the changed poses in one guarded pin batch.
pub struct PinAuditInput {
    document: Arc<Nest2dSnapshot>,
    displayed: Vec<Nest2dPlacement>,
    batch: Option<ChangeCopyStates>,
    adoptions: Vec<Nest2dPlacement>,
    rows: PinAuditRows,
    index: PlacementIndex<String>,
    phase: Phase,
    next: usize,
}

impl PinAuditInput {
    /// 📸️ Captures the command's immutable source and chosen displayed rows.
    pub fn new(document: Arc<Nest2dSnapshot>, displayed: Vec<Nest2dPlacement>, batch: ChangeCopyStates) -> Self {
        Self { document, displayed, batch: Some(batch), adoptions: Vec::new(), rows: PinAuditRows::default(), index: PlacementIndex::default(), phase: Phase::Changes, next: 0 }
    }

    /// ⏭️ Resolves one change, inventory entry, placement, or phase per logical unit.
    pub fn advance(&mut self, budget: usize) -> Result<Option<(ChangeCopyStates, PinAuditRows)>, PinAuditInputError> {
        for _ in 0..budget {
            let at = self.next;
            let phase = match self.phase {
                Phase::Changes => {
                    let changes = self.batch.as_ref().expect("pending batch");
                    if let Some(change) = changes.changes.get(at) {
                        let previous = match &change.expected {
                            CopyState2d::Placed { placement } => {
                                if placement.key() != change.key { return Err(PinAuditInputError::Misaddressed(change.key.clone())); }
                                Some(placement)
                            }
                            _ => None,
                        };
                        if let CopyState2d::Placed { placement } = &change.replacement {
                            if placement.key() != change.key { return Err(PinAuditInputError::Misaddressed(change.key.clone())); }
                            let same_pose = previous.is_some_and(|previous| previous.stock_id == placement.stock_id
                                && previous.stock_copy == placement.stock_copy && previous.pose == placement.pose);
                            if !same_pose {
                                if !placement.pinned { return Err(PinAuditInputError::NonPinChange(change.key.clone())); }
                                self.adoptions.push(placement.clone());
                            }
                        } else if previous.is_some() {
                            return Err(PinAuditInputError::NonPinChange(change.key.clone()));
                        }
                        None
                    } else { Some(if self.adoptions.is_empty() { Phase::Complete } else { Phase::Parts }) }
                }
                Phase::Parts => match self.document.parts.get(at) {
                    Some(part) => { self.index.part(part.id.clone(), at, part.quantity); None }
                    None => Some(Phase::Stock),
                },
                Phase::Stock => match self.document.stock.get(at) {
                    Some(stock) => { self.index.stock(stock.id.clone(), at, stock.quantity); None }
                    None => Some(Phase::Committed),
                },
                Phase::Committed => Self::push(&self.index, &mut self.rows.committed, self.document.placements.get(at), Phase::Displayed)?,
                Phase::Displayed => Self::push(&self.index, &mut self.rows.displayed, self.displayed.get(at), Phase::Adopted)?,
                Phase::Adopted => Self::push(&self.index, &mut self.rows.adopted, self.adoptions.get(at), Phase::Complete)?,
                Phase::Complete => {
                    self.phase = Phase::Done;
                    return Ok(Some((self.batch.take().expect("completed batch"), std::mem::take(&mut self.rows))));
                }
                Phase::Done => return Ok(None),
            };
            if let Some(phase) = phase { self.phase = phase; self.next = 0; } else { self.next += 1; }
        }
        Ok(None)
    }

    fn push(index: &PlacementIndex<String>, out: &mut Vec<PlanarPlacement>, row: Option<&Nest2dPlacement>, next: Phase) -> Result<Option<Phase>, PinAuditInputError> {
        let Some(row) = row else { return Ok(Some(next)) };
        out.push(index.placement(row).ok_or_else(|| PinAuditInputError::MissingInventory(row.key()))?);
        Ok(None)
    }
}
