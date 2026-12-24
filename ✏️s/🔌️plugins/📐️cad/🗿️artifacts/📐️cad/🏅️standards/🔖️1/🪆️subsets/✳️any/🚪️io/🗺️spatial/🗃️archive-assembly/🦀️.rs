//! 🗃️ Assembles a typed CAD parent and reserves the exact archive roster under the original turn.
use super::{validation::SpatialModelspaceValidation, SpatialModelspaceWire};
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_job::{close_original_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{retained_clone::RetainedCloneClose, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_kernel::{os_spr::{DocumentArchivePack, OwnedDocumentMemberPackEntry}, os_store::artifact_child::ArtifactChild};
use semio_s_artifact_cad_cad_model::{snapshot::{cad_pane_from_model_definition_id, cad_pane_model_mut, CadBrepChild, CadModelChild, CadSnapshot, CAD_PLAY_DOCUMENT_SCHEMA}, CadReferenceIndex};
use std::mem::{size_of, ManuallyDrop};

fn invalid(message: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message).into()
}

fn extent<T>(length: usize) -> Result<usize, OriginalTurnFailure> {
    length.checked_mul(size_of::<T>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| invalid("spatial archive roster capacity overflow"))
}

fn pay(cx: &mut StepContext<'_>, copy_bytes: usize, capacity_bytes: usize) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: capacity_bytes, ..Default::default() };
    let demand = RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() };
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) || !progress.fits(cx.retained_grant()) {
        return Ok(false);
    }
    cx.consume_retained(progress)?;
    cx.consume_fuel(1);
    Ok(true)
}

fn range(text: &str) -> (usize, usize) { (text.as_ptr() as usize, text.len()) }

#[derive(Default)]
struct ExactCopy {
    donors: Option<[(usize, usize); 2]>,
    compared: usize,
}

impl ExactCopy {
    fn advance(&mut self, original: &str, first: &str, second: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let donors = [range(first), range(second)];
        if original.len() != first.len() || original.len() != second.len() || self.donors.is_some_and(|selected| selected != donors) {
            return Err(invalid("spatial archive lost an exact admitted identity copy"));
        }
        if self.compared == original.len() { return Ok(true); }
        let available = cx.retained_grant().maximum_copy_bytes.saturating_sub(size_of::<Self>()) / 3;
        let length = (original.len() - self.compared).min(available).min(256);
        if length == 0 || !pay(cx, 3 * length + size_of::<Self>(), 0)? { return Ok(false); }
        self.donors = Some(donors);
        let end = self.compared + length;
        let expected = &original.as_bytes()[self.compared..end];
        if expected != &first.as_bytes()[self.compared..end] || expected != &second.as_bytes()[self.compared..end] {
            return Err(invalid("spatial archive member identity differs from its original wire"));
        }
        self.compared = end;
        Ok(false)
    }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value")]
struct Owners {
    snapshot: CadSnapshot,
    archive: Option<DocumentArchivePack>,
}

/// 🧱️ Holds the parent snapshot and archive at stable addresses until each original owner transfers or closes.
pub struct SpatialArchiveAssembly {
    binding: OriginalSourceBinding,
    wire: usize,
    parent_id: (usize, usize),
    roster_length: usize,
    topology_count: usize,
    snapshot_children: usize,
    identity: ExactCopy,
    owners: ManuallyDrop<Option<Owners>>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl SpatialArchiveAssembly {
    pub fn new(wire: &SpatialModelspaceWire, exact_parent_id: &str, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        let roster_length = wire.models.len().checked_add(wire.breps.len()).filter(|length| u32::try_from(*length).is_ok()).ok_or_else(|| invalid("spatial archive roster count overflow"))?;
        if exact_parent_id.is_empty() { return Err(invalid("spatial archive requires its live parent document ID")); }
        Ok(Self {
            binding: OriginalSourceBinding::borrow(cx), wire: std::ptr::from_ref(wire) as usize, parent_id: range(exact_parent_id),
            roster_length, topology_count: wire.breps.len(), snapshot_children: 0, identity: ExactCopy::default(),
            owners: ManuallyDrop::new(None), retirement: RetainedCloneClose::default(), closing: false,
        })
    }

    fn verify(&self, wire: &SpatialModelspaceWire, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.closing || self.wire != std::ptr::from_ref(wire) as usize || !self.binding.matches(cx) {
            return Err(invalid("spatial assembly changed its captured wire or original turn"));
        }
        Ok(())
    }

    pub fn admit(&mut self, wire: &SpatialModelspaceWire, validation: &SpatialModelspaceValidation, exact_parent_id: &str, parent_id: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.verify(wire, cx)?;
        if !validation.matches_completed(wire, cx) || range(exact_parent_id) != self.parent_id { return Err(invalid("spatial assembly requires its exact validated wire and live parent")); }
        if self.owners.is_some() { return Ok(true); }
        let id = parent_id.as_deref().ok_or_else(|| invalid("spatial assembly needs an independently paid parent ID"))?;
        if !self.identity.advance(exact_parent_id, id, id, cx)? { return Ok(false); }
        let bytes = extent::<CadBrepChild>(self.topology_count)?
            .checked_add(extent::<OwnedDocumentMemberPackEntry>(self.roster_length)?)
            .and_then(|bytes| bytes.checked_add(CAD_PLAY_DOCUMENT_SCHEMA.len()))
            .ok_or_else(|| invalid("spatial archive allocation extent overflow"))?;
        if !pay(cx, size_of::<Option<Owners>>() + size_of::<Option<String>>() + CAD_PLAY_DOCUMENT_SCHEMA.len(), bytes)? { return Ok(false); }
        let snapshot = CadSnapshot {
            schema: CAD_PLAY_DOCUMENT_SCHEMA.into(), id: parent_id.take().expect("paid document ID"),
            shape_model: None, building_model: None, energy_model: None, structure_classic_model: None,
            drawings: Vec::new(), breps: Vec::with_capacity(self.topology_count),
            references_by_model_definition_id: CadReferenceIndex::new(), nodes: Vec::new(), layers: Vec::new(), annotations: Vec::new(), construction_planes: Vec::new(),
        };
        let archive = DocumentArchivePack { parent_pack: Vec::new(), parent_spr: Vec::new(), members: Vec::with_capacity(self.roster_length) };
        *self.owners = Some(Owners { snapshot, archive: Some(archive) });
        self.identity = ExactCopy::default();
        Ok(true)
    }

    pub fn append_snapshot_child(&mut self, wire: &SpatialModelspaceWire, target: &mut Option<ArtifactRef>, child_id: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.verify(wire, cx)?;
        let ordinal = self.snapshot_children;
        if ordinal >= self.roster_length { return Err(invalid("spatial parent roster is already complete")); }
        let (source, subset, pane) = if let Some(model) = wire.models.get(ordinal) {
            let pane = cad_pane_from_model_definition_id(&model.id).ok_or_else(|| invalid("validated spatial pane is absent"))?;
            (model.child_id.as_str(), "model", Some(pane))
        } else {
            let member = &wire.breps[ordinal - wire.models.len()];
            (member.child_id.as_str(), "brep", None)
        };
        let declared = target.as_ref().ok_or_else(|| invalid("spatial parent needs an independently paid child reference"))?;
        let identity = child_id.as_deref().ok_or_else(|| invalid("spatial parent needs an independently paid child ID"))?;
        if declared.dialect.artifact_kind != "s.stdio.semio" || declared.dialect.standard != "v1" || declared.dialect.subset != subset {
            return Err(invalid("spatial child target dialect differs from its typed wire entry"));
        }
        if !self.identity.advance(source, &declared.artifact_id, identity, cx)? { return Ok(false); }
        let snapshot = &mut self.owners.as_mut().ok_or_else(|| invalid("spatial parent has no admitted snapshot"))?.snapshot;
        let bytes = size_of::<Option<ArtifactRef>>() + size_of::<Option<String>>() + size_of::<CadModelChild>().max(size_of::<CadBrepChild>()) + size_of::<ExactCopy>() + size_of::<usize>();
        if !pay(cx, bytes, 0)? { return Ok(false); }
        if let Some(pane) = pane {
            let slot = cad_pane_model_mut(snapshot, pane);
            if slot.is_some() { return Err(invalid("spatial pane child slot is already occupied")); }
            *slot = Some(ArtifactChild::new(child_id.take().expect("paid child ID"), target.take().expect("paid child reference")));
        } else {
            if snapshot.breps.len() >= snapshot.breps.capacity() { return Err(invalid("spatial topology roster capacity changed")); }
            snapshot.breps.push(ArtifactChild::new(child_id.take().expect("paid child ID"), target.take().expect("paid child reference")));
        }
        self.identity = ExactCopy::default();
        self.snapshot_children += 1;
        Ok(true)
    }

    /// 📊️ Reports the number of paid parent snapshot children.
    pub fn snapshot_child_count(&self) -> usize { self.snapshot_children }

    pub fn snapshot(&self) -> Option<&CadSnapshot> {
        self.owners.as_ref().filter(|_| self.snapshot_children == self.roster_length).map(|owners| &owners.snapshot)
    }

    /// 🧩️ Borrows the completed parent and its distinct retained archive together.
    pub fn parent_output_parts(&mut self) -> Option<(&CadSnapshot, &mut DocumentArchivePack)> {
        if self.snapshot_children != self.roster_length { return None; }
        let owners = self.owners.as_mut()?;
        Some((&owners.snapshot, owners.archive.as_mut()?))
    }

    pub fn archive(&self) -> Option<&DocumentArchivePack> { self.owners.as_ref()?.archive.as_ref() }
    pub fn archive_mut(&mut self) -> Option<&mut DocumentArchivePack> { self.owners.as_mut()?.archive.as_mut() }

    pub fn take_archive(&mut self, wire: &SpatialModelspaceWire, validation: &SpatialModelspaceValidation, output: &mut Option<DocumentArchivePack>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.verify(wire, cx)?;
        if !validation.matches_completed(wire, cx) || output.is_some() || self.snapshot().is_none() {
            return Err(invalid("spatial archive take requires its validated wire, complete snapshot and empty recipient"));
        }
        let archive = self.archive().ok_or_else(|| invalid("spatial archive source has already transferred"))?;
        if archive.members.len() != self.roster_length || archive.parent_pack.is_empty() || archive.parent_spr.is_empty() {
            return Err(invalid("spatial archive is missing its exact completed parent or member roster"));
        }
        if !pay(cx, 2 * size_of::<Option<DocumentArchivePack>>(), 0)? { return Ok(false); }
        *output = self.owners.as_mut().expect("spatial output is still owned").archive.take();
        Ok(true)
    }

    /// 📏️ Quotes the actual retained archive assembly owner.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        self.retirement.next_owner_demands::<Owners>(self.owners.is_some(), &None, body)
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(invalid("spatial archive assembly close changed its original turn")); }
        self.closing = true;
        if self.terminal_is_empty() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.retirement.next_owner_demands::<Owners>(self.owners.is_some(), &None, body)?;
        close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.owners, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(self.terminal_is_empty())
    }

    pub fn terminal_is_empty(&self) -> bool { self.owners.is_none() && self.retirement.is_empty() }
}

impl Drop for SpatialArchiveAssembly {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "spatial archive assembly requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
