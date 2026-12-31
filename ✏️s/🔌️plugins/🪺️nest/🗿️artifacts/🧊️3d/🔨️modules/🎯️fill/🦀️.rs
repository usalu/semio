//! 🎯️ Retained spatial fill computation and its guarded copy-state publication.
use crate::problem::{Nest3dProblem, Nest3dProblemError};
use crate::schema::mutations::change_copy_states::{ChangeCopyStates, CopyState3d, CopyStateChange};
use crate::schema::snapshot::{inventory_row_source, Nest3dSnapshot, Placement3d};
use crate::Nest3dMutation;
use semio_s_plugin_nest_spatial::{Advance, Hold, InstanceId, SpatialNester, SpatialNesterPreparation};
use std::collections::BTreeSet;

pub fn copy_state_batch_with_source(document: &Nest3dSnapshot, changes: Vec<CopyStateChange>, packing_source: Option<String>) -> Nest3dMutation {
    let part_ids: BTreeSet<_> = changes.iter().map(|change| change.key.part_id.as_str()).collect();
    let container_ids: BTreeSet<_> = changes.iter().flat_map(|change| [&change.expected, &change.replacement]).filter_map(|state| match state {
        CopyState3d::Placed { placement } => Some(placement.container_id.as_str()),
        _ => None,
    }).collect();
    let part_sources = part_ids.into_iter().map(|id| document.part(id).map(inventory_row_source)).collect();
    let container_sources = container_ids.into_iter().map(|id| document.container(id).map(inventory_row_source)).collect();
    Nest3dMutation::ChangeCopyStates(ChangeCopyStates { changes, part_sources, container_sources, packing_source })
}

/// 🧮️ Solver state retained between fill steps, separate from publication.
pub struct SpatialFillWork {
    problem: Nest3dProblem,
    preparation: Option<SpatialNesterPreparation>,
    nester: Option<SpatialNester>,
    reserved: Vec<InstanceId>,
    initial_waiting: usize,
    exhausted: bool,
    packing_source: String,
}

impl SpatialFillWork {
    pub fn prepare(document: &Nest3dSnapshot, suggestions: &[Placement3d], compile: impl FnOnce() -> Result<Nest3dProblem, Nest3dProblemError>) -> Result<Option<Self>, String> {
        let Some(mut work) = Self::prepare_retained(document, suggestions, compile)? else { return Ok(None); };
        work.advance(&mut || false);
        Ok(Some(work))
    }

    pub fn prepare_retained(document: &Nest3dSnapshot, suggestions: &[Placement3d], compile: impl FnOnce() -> Result<Nest3dProblem, Nest3dProblemError>) -> Result<Option<Self>, String> {
        let occupied: BTreeSet<_> = document.placements.iter().map(|row| (row.part_id.as_str(), row.copy))
            .chain(document.waiting_reservations.iter().map(|key| (key.part_id.as_str(), key.copy))).collect();
        let initial_waiting = document.parts.iter().fold(0_usize, |count, part| {
            let id = part.id.as_str();
            count.saturating_add((part.quantity as usize).saturating_sub(occupied.range((id, 0)..(id, part.quantity)).count()))
        });
        if initial_waiting == 0 { return Ok(None); }
        let problem = compile().map_err(|error| error.id().to_string())?;
        let mut warm = problem.engine_placements(&document.placements);
        warm.iter_mut().for_each(|placement| placement.hold = Hold::Pinned);
        warm.extend(suggestions.iter()
            .filter(|row| !occupied.contains(&(row.part_id.as_str(), row.copy)))
            .filter_map(|row| problem.engine_placement(row))
            .map(|mut placement| { placement.hold = Hold::Free; placement }));
        let preparation = SpatialNesterPreparation::new(problem.problem().clone(), &warm, document.rules.seed).map_err(|refusal| refusal.to_string())?;
        let reserved = document.waiting_reservations.iter().filter_map(|key| problem.instance(key)).collect();
        Ok(Some(Self { problem, preparation: Some(preparation), nester: None, reserved, initial_waiting, exhausted: false, packing_source: crate::schema::snapshot::packing_source(document) }))
    }

    pub fn preparing(&self) -> bool { self.preparation.is_some() }

    pub fn preparation_progress(&self) -> Option<(u64, u64)> { self.preparation.as_ref().map(SpatialNesterPreparation::progress) }

    pub fn waiting(&self) -> usize {
        self.nester.as_ref().map_or(self.initial_waiting, |nester| nester.best().unplaced.len().saturating_sub(self.reserved.len()))
    }

    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        if let Some(preparation) = &mut self.preparation {
            if !preparation.step(should_yield) { return false; }
            let mut nester = self.preparation.take().and_then(SpatialNesterPreparation::finish).expect("completed spatial fill preparation");
            nester.amend_exclusions(&self.reserved, &[]).expect("reservations belong to the compiled problem");
            self.nester = Some(nester);
            return false;
        }
        if !self.exhausted && self.waiting() != 0 {
            self.exhausted = self.nester.as_mut().expect("prepared spatial fill").step(should_yield) == Advance::Exhausted;
        }
        self.exhausted || self.waiting() == 0
    }

    pub fn additions(&self) -> Vec<Placement3d> {
        self.nester.as_ref().map_or_else(Vec::new, |nester| self.problem.rows(&nester.best().placements).into_values().filter(|row| !row.pinned).collect())
    }

    pub fn mutations(self, document: &Nest3dSnapshot) -> Vec<Nest3dMutation> {
        let added: Vec<_> = self.additions().into_iter().map(|row| CopyStateChange {
            key: row.placement_key(), expected: CopyState3d::Waiting,
            replacement: CopyState3d::Placed { placement: row },
        }).collect();
        (!added.is_empty()).then(|| copy_state_batch_with_source(document, added, Some(self.packing_source))).into_iter().collect()
    }
}

