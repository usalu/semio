//! 🌐️ Viewer bindings for the surface-neutral preview evaluation.

use crate::protocol;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Fault, NoConfig, NoConfigMutation, ViewEmit};

mod tick {
    use super::*;
    pub use semio_s_artifact_procedural_2d_preview_eval::FlowEvalTick;
    pub fn handle(_: &FlowEvalTick, _: &ArtifactView<'_, Generation2dSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<ViewEmit<NoConfigMutation>, Fault> {
        Err(Fault::from("generation2d-view-flow-eval-requires-retained-route"))
    }
}

mod resolve {
    use super::*;
    pub use semio_s_artifact_procedural_2d_preview_eval::FlowEvalResolve;
    pub fn handle(_: &FlowEvalResolve, _: &ArtifactView<'_, Generation2dSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<ViewEmit<NoConfigMutation>, Fault> {
        Err(Fault::from("generation2d-view-flow-resolve-requires-retained-route"))
    }
}

#[path = "../🎮️commands/🧩️set-contributions/🦀️.rs"]
pub mod contribution_impl;

mod contributions {
    use super::*;
    pub use super::contribution_impl::SetContributions;
    pub fn handle(_: &SetContributions, _: &ArtifactView<'_, Generation2dSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<ViewEmit<NoConfigMutation>, Fault> {
        Err(Fault::from("generation2d-view-contributions-requires-retained-route"))
    }
}

semio_plugin::view_commands! {
    /// 🎮️ Window-addressed evaluation commands for the 2D viewer.
    pub enum Generation2dViewCommand for Generation2dSnapshot, NoConfig, NoConfigMutation {
        "setContributions" as "set-contributions" => contributions::SetContributions,
        "flowEvalTick" as "flow-eval-tick" => tick::FlowEvalTick,
        "flowEvalResolve" as "flow-eval-resolve" => resolve::FlowEvalResolve,
    }
}

impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for Generation2dViewCommand {
    fn projection_view(&self, path: &[usize]) -> Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>, semio_framework_value::ValueError> { semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_view(self, path) }
    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, semio_framework_value::ValueError> { semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_key(self, path, index) }
}

impl Default for Generation2dViewCommand {
    fn default() -> Self { Self::FlowEvalTick(Default::default()) }
}

pub fn document_digest(generation: u64, revision: &[u8; 32], provisional: u64) -> u64 {
    generation.to_le_bytes().into_iter().chain(revision.iter().copied()).chain(provisional.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// ⏰️ Starts or wakes evaluation for mounted viewer preview windows.
pub fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Generation2dSnapshot>, view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::Effect> {
    use semio_s_artifact_procedural_2d_preview_eval as preview;
    let windows = preview::attached_preview_windows(view, &[(super::preview::WINDOW_KIND_ID, preview::PreviewEvalTarget::Document)]);
    let unserved = if windows.is_empty() { Vec::new() } else { preview::unserved_kinds(&doc.snapshot.host_snapshot) };
    let version = doc.source_version();
    let digest = document_digest(version.generation, &version.canonical_revision, doc.provisional_generation());
    let current = [(preview::PreviewEvalTarget::Document, digest)].into_iter().collect();
    owner.with_mut::<preview::PreviewEvalInstanceOwner, _>(|held| {
        let (sessions, link) = held.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
        let mut effects = preview::preview_eval_run_effects(sessions, link, &windows, &current, doc.tool_run(), unserved.is_empty());
        effects.extend(preview::on_demand_run_effects(link, unserved));
        Ok(effects)
    }).unwrap_or_default()
}

/// 🏃️ Creates the viewer's cancellable preview run.
pub fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, semio_plugin::ViewerApp<super::Generation2dViewer>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
    use semio_s_artifact_procedural_2d_preview_eval as preview;
    if request.tool_id != preview::PREVIEW_EVAL_TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run { return Ok(None); }
    Ok(Some(Box::new(preview::PreviewEvalRunJob::<preview::PreviewEvalInstanceOwner>::new(request.instance_owner, request.port, request.identity)?)))
}

#[path = "👷️work.rs"]
pub mod work;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_stamp_changes_for_each_revision_axis() {
        let revision = [0; 32];
        let base = document_digest(1, &revision, 0);
        let mut changed = revision;
        changed[31] = 1;
        assert_ne!(base, document_digest(2, &revision, 0));
        assert_ne!(base, document_digest(1, &changed, 0));
        assert_ne!(base, document_digest(1, &revision, 1));
    }
}

#[path = "🏭️factory.rs"]
pub mod factory;
