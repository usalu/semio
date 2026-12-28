//! 📤️ Prepares canonical genesis under the same retained call as the original glTF snapshot.
use super::snapshot_candidate::SnapshotCandidate;
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_retained_step};
use semio_framework_value::{
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError,
    retirement::controlled::ControlledRetirement,
};
use semio_os_kernel::{
    os_store::serialization::{ArtifactStoreSnapshot, OriginalSnapshotPackExport},
    os_vcs::io::binary::genesis::AdmittedArtifactGenesis,
};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;

type Genesis = AdmittedArtifactGenesis<GltfSnapshot>;

type App = semio_plugin::EditorApp<super::super::GltfAnyEditor>;

/// 🧳️ Holds both the native exporter and its unpublished original genesis until mounted completion.
pub(super) struct SnapshotPublication {
    export: Option<Box<OriginalSnapshotPackExport>>,
    genesis: ControlledRetirement<Genesis>,
    closing: bool,
}

impl Default for SnapshotPublication {
    fn default() -> Self {
        Self { export: None, genesis: ControlledRetirement::empty(), closing: false }
    }
}

impl SnapshotPublication {
    pub(super) fn started(&self) -> bool { self.export.is_some() }

    pub(super) fn ready(&self) -> bool { !self.closing && self.genesis.original().is_some() }

    /// 🧾️ Captures at most one original Pack action, keeping the candidate available until its verified handoff.
    pub(super) fn advance(
        &mut self,
        candidate: &mut SnapshotCandidate,
        maximum: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() || cx.should_yield() {
            return Ok(false);
        }
        if self.ready() {
            return Ok(true);
        }
        let epoch = cx.generation().0;
        if let Some(export) = self.export.as_mut().filter(|export| export.ready()) {
            let source = candidate.publication_slot(cx)
                .ok_or_else(|| ValueError::invariant("glTF original snapshot publication slot is absent"))?;
            let genesis = self.genesis.original_slot_mut()
                .ok_or_else(|| ValueError::invariant("glTF genesis destination is closing"))?;
            return export.take_genesis(source, epoch, genesis, cx);
        }
        let source = candidate.output().and_then(ArtifactStoreSnapshot::native_pack_source)
            .ok_or_else(|| ValueError::invariant("glTF original Pack projection is absent"))?;
        if let Some(export) = self.export.as_mut() {
            export.advance(source, epoch, cx)?;
        } else {
            OriginalSnapshotPackExport::admit(source, epoch, maximum, cx, &mut self.export)?;
        }
        Ok(false)
    }

    /// 🌱️ Releases the confirmed original genesis only into the mounted replacement lane.
    pub(super) fn publish(
        &mut self,
        publication: &mut semio_plugin::retained_command::ArtifactGenesisPublication<'_, App>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.ready() || cx.is_cancelled() {
            return Ok(false);
        }
        let source = self.genesis.original_slot_mut()
            .ok_or_else(|| ValueError::invariant("glTF original genesis is closing"))?;
        publication.publish(source, cx)
    }

    /// 📏️ Quotes the exporter, its frame, or the unpublished genesis on its actual close frontier.
    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.export.as_ref() {
            Some(export) if !export.terminal_is_empty() => export.close_demands(),
            Some(_) => Ok(OriginalSnapshotPackExport::boxed_release_demands()),
            None => self.genesis.selected_demand(body),
        }
    }

    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.closing = true;
        if let Some(export) = self.export.as_mut() {
            if !export.terminal_is_empty() {
                export.close(cx)?;
                return Ok(false);
            }
            let demand = OriginalSnapshotPackExport::boxed_release_demands();
            close_original_retained_step(cx, demand, |_| {
                self.export = None;
                let progress = RetainedCloneProgress {
                    copied_items: 1,
                    copied_bytes: demand.copy_bytes,
                    released_bytes: demand.release_bytes,
                    ..Default::default()
                };
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: 1 }
            })?;
            return Ok(false);
        }
        super::retirement::step(&mut self.genesis, cx)
    }

    pub(super) fn empty(&self) -> bool { self.export.is_none() && self.genesis.terminal_is_empty() }
}
