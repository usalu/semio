//! 🔁️ GIS map file exchange and retained export work.

pub use semio_s_artifact_gis_gismap_gis2d_transfer::*;
use crate::GisMapSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation};

pub mod export_map_file {
    use super::*;
    use crate::editor::gis2d::{Gis2dCommand, Gis2dPlayApp};
    use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
    use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
    use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks, EphemeralEmit};
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
    use semio_plugin::EditorApp;

    type App = EditorApp<Gis2dPlayApp>;
    type Step = ArtifactCommandWorkStep<App>;

    const STAGE: &str = "gis-map-file-export";
    const PREVIEW: &[u8] = "{\"en\":\"Writing the map file\",\"de\":\"Kartendatei wird geschrieben\"}".as_bytes();

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-map-file")]
    pub struct ExportMapFile {
        pub format: String,
    }

    pub fn handle(payload: &ExportMapFile, doc: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (target, bytes) = export_bytes(doc.snapshot, &payload.format)?;
        download_effect(&target, bytes).map(Emit::effect)
    }

    #[derive(Default, semio_framework_value::RetireOwned)]
    struct Owners {
        chunks: Option<ArtifactOutputChunks>,
        document: Vec<u8>,
        offset: usize,
        page: Vec<u8>,
        pending_page: Option<Vec<u8>>,
    }

    /// 🧵️ Writes the file once, then hands it to the download queue one page per turn.
    pub struct Work {
        owners: ControlledRetirement<Owners>,
    }

    impl Default for Work {
        fn default() -> Self {
            Self { owners: ControlledRetirement::retain(Owners::default()) }
        }
    }

    fn status(pending: bool) -> Step {
        if pending { Step::Pending { stage: STAGE, preview: PREVIEW } } else { Step::Progress { stage: STAGE, preview: PREVIEW } }
    }

    fn charge(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes })?;
        cx.consume_fuel(1);
        Ok(())
    }

    impl ArtifactCommandWork<App> for Work {
        fn tool_id(&self) -> &'static str {
            EXPORT_ACTION
        }

        fn extent(&self, command: &Gis2dCommand, _: &GisMapSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
            (command.command_id() == EXPORT_ACTION).then_some(1)
        }

        fn receive_original_output_chunks(&mut self, chunks: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if owners.chunks.is_some() {
                return Ok(true);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ArtifactOutputChunks>>() * 2, depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            owners.chunks = Some(chunks.take().ok_or_else(|| ValueError::invariant("map file export lost its output queue"))?);
            charge(cx, demand)?;
            Ok(true)
        }

        fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Step, OriginalTurnFailure> {
            let Gis2dCommand::ExportMapFile(command) = input.command else { return Err(Fault::from("gis-map-file-export-command").into()) };
            let target = target(&command.format)?;
            let (filename, mime_type) = (format!("map.{}", target.extension), target.mime);
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(status(true));
            }
            let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("map file export requires its supplied queue"))?;
            if owners.pending_page.is_some() {
                return Ok(status(!chunks.push_original(&mut owners.pending_page, None, cx)?));
            }
            if owners.document.is_empty() && owners.offset == 0 {
                let (_, document) = export_bytes(input.snapshot, &command.format)?;
                let demand = RetirementDemand { capacity_bytes: document.capacity(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                owners.document = document;
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if owners.offset < owners.document.len() {
                let bytes = (owners.document.len() - owners.offset).min(ArtifactOutputChunks::CHUNK_BYTES);
                let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: ArtifactOutputChunks::CHUNK_BYTES, depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let mut page = Vec::with_capacity(ArtifactOutputChunks::CHUNK_BYTES);
                page.extend_from_slice(&owners.document[owners.offset..owners.offset + bytes]);
                owners.offset += bytes;
                if !target.binary && owners.document.len() <= ArtifactOutputChunks::CHUNK_BYTES {
                    owners.page = page;
                } else {
                    owners.pending_page = Some(page);
                }
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if !owners.page.is_empty() {
                let demand = RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let data = String::from_utf8(std::mem::take(&mut owners.page)).map_err(|_| ValueError::invariant("map file writer produced invalid UTF-8"))?;
                charge(cx, demand)?;
                return Ok(Step::Complete(Emit::effect(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })));
            }
            if !chunks.is_sealed() {
                return Ok(status(!chunks.seal_original(cx)?));
            }
            let demand = RetirementDemand { copy_bytes: size_of::<ArtifactDownloadOutput>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(status(true));
            }
            let chunks = owners.chunks.take().ok_or_else(|| ValueError::invariant("map file download lost its sealed queue"))?;
            let download = ArtifactDownloadOutput::new(filename, mime_type, None, chunks)?;
            charge(cx, demand)?;
            Ok(Step::CompleteDownload { download, ephemeral: EphemeralEmit::default() })
        }

        fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.owners.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.copy_bytes) }
        fn next_close_capacity_byte_demand(&self, size: usize) -> Result<usize, ValueError> { Ok(self.owners.next_demand(size)?.capacity_bytes) }
        fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.release_bytes) }
        fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.depth) }
        fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
        fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    }
}

#[cfg(test)]
#[path = "🧪️app/🦀️.rs"]
mod tests;
