//! 🧲️ The retained merge: the selected set is admitted here and baked by the layer bake owner, which composites it on the pixel grid of the whole view.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_s_artifact_raster_raster_editor_commands::commands::flatten_layers::{LayerBakeOwner, LayerBakeWork};
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_session::layer_selection::select_layers_effect;
use semio_s_artifact_raster_raster_editor_session::RASTER_INTERACTION_DOMAIN;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_merge_set::{merge_set, MergeNotes};
use semio_s_artifact_raster_raster_model::layer_node_id;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

const PREPARE: &[u8] = r#"{"en":"Preparing layers","de":"Ebenen werden vorbereitet"}"#.as_bytes();
const RENDER: &[u8] = r#"{"en":"Merging layers","de":"Ebenen werden zusammengeführt"}"#.as_bytes();

fn refused(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

/// 🎟️ Admits the merge of `ids` as one bake of that set, with what the user has to be told about it.
pub fn admit(command: &RasterCommand, document: &RasterSnapshot, ids: &[String]) -> Result<(LayerBakeOwner<true>, MergeNotes), ValueError> {
    let set = merge_set(&document.layers, ids).map_err(refused)?;
    let notes = set.notes;
    Ok((LayerBakeOwner::over_selection(command, document, set)?, notes))
}

/// 🧲️ Admits the selected set once, then drives the merge bake and selects the layer it leaves.
#[derive(Default)]
pub struct MergeLayersWork {
    bake: LayerBakeWork<true>,
    notes: MergeNotes,
}

impl<A: RasterWorkApp> ArtifactCommandWork<A> for MergeLayersWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn tool_id(&self) -> &'static str { "mergeLayers" }

    fn extent(&self, command: &RasterCommand, _snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, RasterCommand::MergeLayers(_)).then_some(1)
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, A>, body: usize) -> Result<RetirementDemand, ValueError> {
        ArtifactCommandWork::<A>::work_demands(&self.bake, input, body)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if !self.bake.admitted() {
            if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "raster merge is closing").into()); }
            if cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 { return Ok(ArtifactCommandWorkStep::Progress { stage: "merge-prepare", preview: PREPARE }); }
            let RasterCommand::MergeLayers(command) = input.command else { return Err(refused("raster.bake-command-invalid").into()) };
            let ids: Vec<String> = if command.layer_ids.is_empty() { input.interaction.selection.get(RASTER_INTERACTION_DOMAIN).map(|selection| selection.ids.iter().map(ToString::to_string).collect()).unwrap_or_default() } else { command.layer_ids.clone() };
            let (owner, notes) = admit(input.command, input.snapshot, &ids)?;
            self.bake.adopt(owner);
            self.notes = notes;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(ArtifactCommandWorkStep::Progress { stage: "merge-prepare", preview: PREPARE });
        }
        Ok(match ArtifactCommandWork::<A>::step(&mut self.bake, input, cx)? {
            ArtifactCommandWorkStep::Progress { .. } => ArtifactCommandWorkStep::Progress { stage: "merge-layers", preview: RENDER },
            ArtifactCommandWorkStep::Complete(mut emit) => {
                let merged = emit.artifact_mutations.iter().find_map(|mutation| match mutation { RasterMutation::CreateLayer(create) => Some(layer_node_id(&create.layer).to_owned()), _ => None });
                emit.effects.extend(merged.map(|id| select_layers_effect(&[id])));
                let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
                emit.effects.extend(self.notes.notice(locale).map(|message| semio_plugin::Effect::Notify { message }));
                ArtifactCommandWorkStep::Complete(emit)
            }
            other => other,
        })
    }

    fn begin_close(&mut self) { ArtifactCommandWork::<A>::begin_close(&mut self.bake) }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        ArtifactCommandWork::<A>::close_step(&mut self.bake, cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { ArtifactCommandWork::<A>::next_close_copy_byte_demand(&self.bake) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { ArtifactCommandWork::<A>::next_close_capacity_byte_demand(&self.bake, body) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { ArtifactCommandWork::<A>::next_close_release_byte_demand(&self.bake) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { ArtifactCommandWork::<A>::next_close_depth_demand(&self.bake) }
    fn terminal_is_empty(&self) -> bool { ArtifactCommandWork::<A>::terminal_is_empty(&self.bake) }
}
