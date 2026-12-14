//! 🪪️ Candidate lane custody bound to the existing stepped manifest authority.
use super::{CandidateLane, PageFrontier, VerifiedSegment, invalid};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_ui_retained_tree::tree::UiDocumentTree;
use semio_ui_world_resources::WorldManifestCursor;
use std::mem::size_of;

#[path = "📍️index/🦀️.rs"]
pub mod index;

/// 🪪️ Borrows the completed manifest and its exact document for the candidate lifetime.
pub struct ManifestBoundLane {
    manifest: WorldManifestCursor,
    frontier: PageFrontier,
    lane: CandidateLane,
}
impl ManifestBoundLane {
    /// 📏️ Quotes the inline owner and output slot before construction.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<WorldManifestCursor>>(), depth: 1, ..Default::default() } }
    /// 🌱️ Binds only a completed manifest from the exact current document and window.
    pub fn birth(manifest: &mut Option<WorldManifestCursor>, document: &UiDocumentTree, window_generation: u64, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = manifest.as_ref().ok_or_else(invalid)?;
        if output.is_some() || !current.matches(document, window_generation) || current.len() == 0 || current.segment(0).is_none() { return Err(invalid()); }
        let demand = Self::birth_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let frontier = PageFrontier { window_generation, document_generation: document.generation(), document_revision: document.revision().0, surface: current.surface_id().0 };
        let lane = CandidateLane::new(frontier, current.len(), current.bytes(), current.expected_hash());
        *output = Some(Self { manifest: manifest.take().ok_or_else(invalid)?, frontier, lane });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn current(&self, document: &UiDocumentTree, window_generation: u64) -> Result<(), ValueError> {
        if self.frontier.window_generation != window_generation || !self.manifest.matches(document, window_generation) { Err(invalid()) } else { Ok(()) }
    }
    fn selected(&self, document: &UiDocumentTree, window_generation: u64) -> Result<ui_contract::window_resource::WindowResource, ValueError> {
        self.current(document, window_generation)?;
        self.manifest.segment(self.lane.segment_count()).map(|(page, _, _)| page.resource).ok_or_else(invalid)
    }
    pub fn reserve_demand(&self, document: &UiDocumentTree, window_generation: u64) -> Result<RetirementDemand, ValueError> { self.current(document, window_generation)?; self.lane.reserve_demand() }
    pub fn reserve_work_demand(&self, document: &UiDocumentTree, window_generation: u64) -> Result<u64, ValueError> { self.current(document, window_generation)?; self.lane.reserve_work_demand() }
    pub fn reserve_step(&mut self, document: &UiDocumentTree, window_generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.current(document, window_generation)?; self.lane.reserve_step(effect) }
    /// 📏️ Quotes final-snapshot rebinding of one complete, exactly revalidated segment.
    pub fn rebind_demand(&self, document: &UiDocumentTree, window_generation: u64, donor: &VerifiedSegment) -> Result<RetirementDemand, ValueError> {
        let expected = self.selected(document, window_generation)?;
        if donor.closing || !donor.pages.original_is_untouched() || donor.resource != expected || donor.byte_len != expected.bytes as usize || donor.frontier.window_generation != self.frontier.window_generation || donor.frontier.document_generation != self.frontier.document_generation || donor.frontier.surface != self.frontier.surface || donor.frontier.document_revision > self.frontier.document_revision { return Err(invalid()); }
        Ok(RetirementDemand { copy_bytes: size_of::<u64>(), depth: 1, ..Default::default() })
    }
    /// 🔁️ Rebinds only the revision; an active page cursor is never accepted.
    pub fn rebind_segment(&self, document: &UiDocumentTree, window_generation: u64, donor: &mut VerifiedSegment, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.rebind_demand(document, window_generation, donor)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        donor.frontier.document_revision = self.frontier.document_revision;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📏️ Selects the next resource from the completed manifest, not from the caller.
    pub fn stage_demand(&self, document: &UiDocumentTree, window_generation: u64, donor: &VerifiedSegment) -> Result<RetirementDemand, ValueError> { self.lane.stage_demand(self.frontier, self.lane.segment_count(), self.selected(document, window_generation)?, donor) }
    pub fn stage_work_demand(&self, document: &UiDocumentTree, window_generation: u64, donor: &VerifiedSegment) -> Result<u64, ValueError> { self.lane.stage_work_demand(self.frontier, self.lane.segment_count(), self.selected(document, window_generation)?, donor) }
    pub fn stage(&mut self, document: &UiDocumentTree, window_generation: u64, donor: &mut VerifiedSegment, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { let expected = self.selected(document, window_generation)?; self.lane.stage(self.frontier, self.lane.segment_count(), expected, donor, effect) }
    pub fn place_demand(&self, document: &UiDocumentTree, window_generation: u64) -> Result<RetirementDemand, ValueError> { self.current(document, window_generation)?; self.lane.place_demand() }
    pub fn place_work_demand(&self, document: &UiDocumentTree, window_generation: u64) -> Result<u64, ValueError> { self.current(document, window_generation)?; self.lane.place_work_demand() }
    pub fn place_step(&mut self, document: &UiDocumentTree, window_generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.current(document, window_generation)?; self.lane.place_step(effect) }
    pub fn hash_demand(&self, document: &UiDocumentTree, window_generation: u64) -> Result<(RetirementDemand, u64), ValueError> { self.current(document, window_generation)?; self.lane.hash_demand(self.frontier) }
    pub fn hash_step(&mut self, document: &UiDocumentTree, window_generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.current(document, window_generation)?; self.lane.hash_step(self.frontier, effect) }
    /// ✅️ The current manifest and ordered lane bytes agree; the caller still owns scene-reference publication.
    pub fn verified(&self, document: &UiDocumentTree, window_generation: u64) -> bool { self.current(document, window_generation).is_ok() && self.lane.content_hash_verified() }
    pub fn cancel(&mut self) { self.lane.cancel(); }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.lane.close_demand(body) }
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> { self.lane.close_work_demand(body) }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.lane.close_step(body, effect) }
    pub fn terminal_is_empty(&self) -> bool { self.lane.terminal_is_empty() }
}
