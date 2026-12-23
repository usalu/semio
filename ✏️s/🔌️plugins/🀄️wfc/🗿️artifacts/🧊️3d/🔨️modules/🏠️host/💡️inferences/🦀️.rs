//! 🏠️ Inference admission, publication and retained job lifecycle.
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::Wfc3dSnapshot;
use semio_s_plugin_wfc_engine as engine;
use std::collections::BTreeMap;
use crate::standards::v1::subsets::any::schema::inferences::*;

#[path = "📜️contract-and-request/🦀️.rs"]
mod contract_and_request;
pub use contract_and_request::*;

#[path = "🧮️job-core/🦀️.rs"]
mod job_core;
pub(crate) use job_core::*;

#[path = "🔁️job-lifecycle/🦀️.rs"]
mod job_lifecycle;

#[path = "🏭️factory-and-solve/🦀️.rs"]
mod factory_and_solve;
pub use factory_and_solve::*;

/// ✂️ The most slot and tile text, as JSON writes it, a partial result names; the service leaves a partial result above 1 MiB out.
pub const WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES: usize = 1 << 19;

/// 🛣️ The production service of `s.wfc.wfc3d.solve`.
pub fn wfc3d_inference_service() -> semio_plugin::ArtifactInferenceService {
    semio_plugin::retained_job_inference_service::<Wfc3dInferenceJob>(wfc3d_inference_metadata())
}

impl Wfc3dInferenceJob {
    /// 🚏️ The stage the job is in and how far it got within it.
    pub fn position(&self) -> (Wfc3dInferenceStage, usize) {
        (self.stage, self.cursor)
    }

    /// ⚙️ Whether an engine job is at work, fresh or restoring from a checkpoint.
    pub fn has_engine_job(&self) -> bool {
        self.child.is_some() || self.restore.is_some()
    }

    /// 🤫️ Publishes no intermediate results from the engine job, for a caller that reads none.
    pub fn without_intermediate_results(&mut self) {
        self.publish_intermediate = false;
    }

    /// 🧩️ Every node the solver has decided, with its tile.
    fn decided(&self) -> Vec<(usize, &String)> {
        let mut patterns = Vec::new();
        if let Some(child) = self.child.as_ref() {
            child.write_singleton_patterns(&mut patterns);
        }
        patterns.iter().enumerate().filter_map(|(node, pattern)| self.tile_ids.get(*pattern as usize).map(|tile| (node, tile))).collect()
    }
}

impl semio_plugin::RetainedInferenceJob for Wfc3dInferenceJob {
    fn admit(operation: semio_framework_job::Operation, document_pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Result<Self, String> {
        let mut snapshot = <Wfc3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(document_pack).map_err(|error| format!("wfc3d-document:{error:?}"))?;
        if let Some(seed) = request.seed {
            snapshot.seed = seed;
        }
        Self::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot), checkpoint: request.checkpoint })
    }

    fn turn(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::InferenceJobTurn, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        let refused = match self.step_value(cx)? {
            Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => {
                let mut bytes = Vec::new();
                let mut index = 0;
                while let Some(page) = state.page(index) {
                    bytes.extend_from_slice(page);
                    index += 1;
                }
                return Ok(semio_plugin::InferenceJobTurn::Checkpoint(bytes));
            }
            Some(JobOutcomeBorrow::Complete { .. }) => false,
            Some(JobOutcomeBorrow::Cancelled { .. } | JobOutcomeBorrow::Fault { .. }) => true,
            _ => return Ok(semio_plugin::InferenceJobTurn::Working),
        };
        if refused {
            return Ok(semio_plugin::InferenceJobTurn::Refused);
        }
        let mut bytes = Vec::new();
        if let Some(payload) = self.output_payload.as_ref() {
            let mut index = 0;
            while let Some(page) = payload.page(index) {
                bytes.extend_from_slice(page);
                index += 1;
            }
        }
        Ok(semio_plugin::InferenceJobTurn::Complete(bytes))
    }

    fn cells(&self) -> (usize, usize) {
        let solved = self.decided().into_iter().filter(|(node, _)| self.snapshot.slots.get(*node).is_some()).count();
        (solved, self.snapshot.slots.len())
    }

    fn partial(&self) -> Option<Vec<u8>> {
        let mut commit = Wfc3dInferenceCommit::default();
        let mut room = WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES;
        for (node, tile) in self.decided() {
            if let Some(slot) = self.snapshot.slots.get(node) {
                let text = semio_framework_pack_json::to_json_string(&slot.id).len() + semio_framework_pack_json::to_json_string(tile).len() + 2;
                let Some(left) = room.checked_sub(text) else { break };
                room = left;
                commit.assignments.insert(slot.id.clone(), tile.clone());
            }
        }
        Some(semio_framework_pack_json::to_json_string(&commit).into_bytes())
    }
}
