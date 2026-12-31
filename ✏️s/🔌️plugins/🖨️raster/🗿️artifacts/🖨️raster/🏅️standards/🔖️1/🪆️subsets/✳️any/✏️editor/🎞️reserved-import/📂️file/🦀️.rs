//! 📂️ Uses the same retained PNG decoder and layer candidate as the image input port.
use super::*;
use semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer as preview;
use crate::RASTER_RETAINED_PAYLOAD_SCHEMA;
use crate::commands::import_png::{JSON_PREFIX, MAX_PAYLOAD_BYTES, base64_offset};
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolPublicationContract, ArtifactToolPublicationLane};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_editor_psd_ingress::{is_psd_base64, PsdFileTransaction, PsdFileTransactionPhase, PsdFileTransactionStep, PSD_FILE_MAXIMUM_MUTATIONS};
use semio_s_artifact_raster_raster_model::RasterCanvas;
use std::mem::size_of;

type App = EditorApp<RasterPlayApp>;
const TOOL: &str = "importPngFile";
/// ⏳️ What the running import tells the person.
/// ⛽️ The work one import step may perform: the turn's item and byte grants and the step's deadline
/// bound its time, this only keeps one step from being cut to a few hundred samples.
const IMPORT_WORK_UNITS: u64 = 1 << 24;
const IMPORTING: &str = r#"{"en":"Importing. Your other changes are applied after the import. You can cancel at any time; undo cancels the import.","de":"Import läuft. Ihre anderen Änderungen werden danach angewendet. Abbrechen ist jederzeit möglich; Rückgängig bricht den Import ab."}"#;
pub(crate) const RAW_BYTES: usize = MAX_PAYLOAD_BYTES + 65_536;
const OUTPUT_BYTES: usize = 16_777_216 * 52 + 65_536;
const WORK_ITEMS: usize = semio_plugin::retained_command::ArtifactRetainedWorkCapacity::for_invertible_items(3).work_items();
const PSD_WORK_ITEMS: usize = semio_plugin::retained_command::ArtifactRetainedWorkCapacity::for_invertible_items(PSD_FILE_MAXIMUM_MUTATIONS).work_items();
/// 🧾️ Most rows one JSON import folds into its single edit.
const JSON_ITEMS: usize = 4_096;
const JSON_WORK_ITEMS: usize = semio_plugin::retained_command::ArtifactRetainedWorkCapacity::for_invertible_items(JSON_ITEMS).work_items();
const CLOSE_PAGE: usize = semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;

pub(crate) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    RasterPngFileProofs::bounded_first_step_tool_proofs()
}

struct RasterPngFileProofs;
impl RasterPngFileProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: App,
        owner_file: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.raster.raster@1/*#editor",
        artifact_schema: "raster.document",
        factory: "RasterPngFileJobFactory",
        factory_type: RasterPngFileJobFactory,
        tools: { "importPngFile" => ToolExecutionContract::resumable(RAW_BYTES, 4096, IMPORT_WORK_UNITS, OUTPUT_BYTES, 7500, 64, 1).rebasable() }
    }
}

pub(crate) struct RasterPngFileJobFactory {
    keys: [ToolFactoryKey; 1],
}

impl RasterPngFileJobFactory {
    pub(crate) fn new(controller_id: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller_id, TOOL)] }
    }
}

impl ToolJobFactory for RasterPngFileJobFactory {
    type Payload = ArtifactRetainedCommandPayload<App>;
    type Job = ArtifactRetainedCommandJob<App>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        RASTER_RETAINED_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(RAW_BYTES, 4096, IMPORT_WORK_UNITS, OUTPUT_BYTES, 7500, 64, 1).rebasable()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for RasterPngFileJobFactory {
    type Owner = App;
    const TOOL_IDS: &'static [&'static str] = &[TOOL];
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: TOOL, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Interaction] }];
}

pub(crate) fn build(request: &mut Option<ArtifactOwnedToolJobRequest<App>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !request.as_ref().is_some_and(|request| request.tool_id == TOOL && matches!(&*request.command, RasterCommand::ImportPngFile(_))) {
        return Err(import_invalid().into());
    }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RAW_BYTES, JSON_WORK_ITEMS, false, |_| RasterPngFileWork::default())
}

/// 🎯️ The layer an import creates, which its emission selects.
fn imported_layer_id(mutations: Option<&[RasterMutation]>) -> Option<&str> {
    mutations?.iter().find_map(|mutation| match mutation {
        RasterMutation::CreateLayer(create) => Some(semio_s_artifact_raster_raster_model::layer_node_id(&create.layer)),
        _ => None,
    })
}

#[derive(Default)]
struct RasterPngFileWork {
    import: RasterImportJob,
    json: bool,
    extent: Option<(u32, u32)>,
    preview: preview::PngPreview,
    psd: PsdFileTransaction,
    psd_pending: bool,
}

impl RasterPngFileWork {
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.psd.terminal_is_empty() { return self.psd.close_demands(body); }
        if !self.preview.terminal_is_empty() { return self.preview.close_demands(body); }
        self.import.demands(body)
    }

    /// 🧾️ Decodes the base64 in bounded turns, then opens the document as rows on the current one and publishes them as one edit.
    fn step_json(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        use semio_s_artifact_raster_raster_io_formats as formats;
        let refused = || ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "raster.import.json");
        if !self.import.decoded {
            if self.import.ingress.failure.is_some() {
                return Err(refused().into());
            }
            let Some(bytes) = self.import.ingress.output_mut().and_then(Option::take) else {
                self.import.ingress.step(cx,base64_ingress::MAXIMUM_ENCODED_BYTES,base64_ingress::base64_refusal)?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: IMPORTING.as_bytes() });
            };
            let imported = formats::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|_| refused())?;
            let rows = formats::raster_document_append_mutations(input.snapshot, imported).map_err(|_| refused())?;
            if rows.len() > JSON_ITEMS {
                rows.into_iter().for_each(semio_s_artifact_raster_raster_mutations::retire_raster_mutation);
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "raster.import.json-too-many-layers").into());
            }
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
            if base64_ingress::image_storage::admit_mutations(input.snapshot, &rows, locale).is_err() {
                rows.into_iter().for_each(semio_s_artifact_raster_raster_mutations::retire_raster_mutation);
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, base64_ingress::image_storage::import_too_large_code()).into());
            }
            self.import.mutations = Some(rows);
            self.import.decoded = true;
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: IMPORTING.as_bytes() });
        }
        self.publish_rows(cx)
    }

    /// 🥞️ Drives the ordinary chooser through exact Photoshop admission and single-edit publication.
    fn step_psd(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if self.import.mutations.is_some() {
            return self.publish_rows(cx);
        }
        let before = (cx.retained_progress(), cx.original_work_units_spent());
        let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
        if let Some(error) = &self.import.ingress.failure {
            return Err(base64_ingress::base64_refusal(error).into());
        }
        if let Some(bytes) = self.import.ingress.output_mut() {
            match self.psd.advance(bytes, cx)? {
                PsdFileTransactionStep::Bitmap => self.psd_pending = false,
                PsdFileTransactionStep::Pending => {}
                PsdFileTransactionStep::Prepared(width, height) => {
                    let canvas = RasterCanvas::centered(width, height);
                    let change = crate::commands::change_canvas_size::first_image(input.snapshot, width, height);
                    let asset_slots = semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY.saturating_sub(input.snapshot.assets.len());
                    self.psd.begin(canvas, input.snapshot.layers.len(), asset_slots, change, cx)?;
                }
                PsdFileTransactionStep::Complete => {
                    if self.psd.transfer_mutations(&mut self.import.mutations, cx)? {
                        let rows = self.import.mutations.as_deref().ok_or_else(import_invalid)?;
                        base64_ingress::image_storage::admit_mutations(input.snapshot, rows, locale)
                            .map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, base64_ingress::image_storage::import_too_large_code()))?;
                    }
                }
            }
        } else {
            self.import.ingress.step(cx, base64_ingress::MAXIMUM_ENCODED_BYTES, base64_ingress::base64_refusal)?;
        }
        let (stage, preview): (_, &[u8]) = match self.psd.phase() {
            PsdFileTransactionPhase::Reading => ("raster-import-photoshop-read", r#"{"en":"Reading Photoshop file. You can cancel at any time.","de":"Photoshop-Datei wird gelesen. Abbrechen ist jederzeit möglich."}"#.as_bytes()),
            PsdFileTransactionPhase::Layers => ("raster-import-photoshop-layers", r#"{"en":"Preparing editable layers and masks. You can cancel at any time.","de":"Bearbeitbare Ebenen und Masken werden vorbereitet. Abbrechen ist jederzeit möglich."}"#.as_bytes()),
            PsdFileTransactionPhase::Publication => ("raster-import-photoshop-publish", r#"{"en":"Finishing Photoshop import.","de":"Photoshop-Import wird abgeschlossen."}"#.as_bytes()),
        };
        Ok(if self.psd_pending && before == (cx.retained_progress(), cx.original_work_units_spent()) {
            ArtifactCommandWorkStep::Pending { stage, preview }
        } else {
            ArtifactCommandWorkStep::Progress { stage, preview }
        })
    }

    /// 📤️ Publishes one fully prepared import as a single invertible edit.
    fn publish_rows(&mut self, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        let bytes = size_of::<Option<Vec<RasterMutation>>>() + size_of::<Emit<RasterMutation, RasterConfigMutation>>();
        let layer = imported_layer_id(self.import.mutations.as_deref());
        let selection_bytes = layer.map_or(0, |layer| size_of::<semio_plugin::InteractionWrite>() + size_of::<protocol::InteractionTarget>() + crate::RASTER_INTERACTION_DOMAIN.len() + crate::RASTER_INTERACTION_GRANULARITY.len() + layer.len());
        let mut emit = None;
        admit_original_construction_settled(cx, &mut self.import.construction, &mut emit, OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: selection_bytes, release_bytes: 0, depth: 1 }, 1, |_, actual| {
            let taken = self.import.mutations.take();
            let result = taken.ok_or_else(import_invalid).map(|artifact_mutations| {
                let interaction_writes = imported_layer_id(Some(&artifact_mutations)).map(|layer| semio_plugin::InteractionWrite::replace(crate::RASTER_INTERACTION_DOMAIN, crate::RASTER_INTERACTION_GRANULARITY, Some(layer.to_owned()))).into_iter().collect();
                *actual = Some(selection_bytes);
                let emit = Emit { artifact_mutations, interaction_writes, ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() };
                (emit, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: selection_bytes, ..Default::default() })
            });
            RetainedWorkOutcome { result, work: 1 }
        })?;
        Ok(emit.map_or(ArtifactCommandWorkStep::Pending { stage: "raster-import-publish", preview: b"" }, ArtifactCommandWorkStep::Complete))
    }
}

impl ArtifactCommandWork<App> for RasterPngFileWork {
    fn tool_id(&self) -> &'static str {
        TOOL
    }

    fn original_wire_demands(&self, _: &[u8], _: usize) -> Result<Option<RetirementDemand>, ValueError> {
        Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "Raster PNG import requires the original staged file command"))
    }

    fn extent(&self, command: &RasterCommand, _: &RasterSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        let RasterCommand::ImportPngFile(file) = command else { return None };
        let offset = base64_offset(&file.payload)?;
        Some(if file.payload.starts_with(JSON_PREFIX) {
            JSON_WORK_ITEMS
        } else if is_psd_base64(file.payload.get(offset..)?) {
            PSD_WORK_ITEMS
        } else {
            WORK_ITEMS
        })
    }

    fn receive_original_command(&mut self, command: &mut RasterCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let RasterCommand::ImportPngFile(file) = command else { return Err(import_invalid().into()) };
        let offset = base64_offset(&file.payload).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Raster import requires a bounded image data URL"))?;
        self.json |= file.payload.starts_with(JSON_PREFIX);
        self.psd_pending |= file.payload.get(offset..).is_some_and(is_psd_base64);
        if !self.json {
            self.extent = self.extent.or_else(|| file.payload.get(offset..).and_then(base64_ingress::image_storage::prefix_extent));
        }
        self.import.ingress.begin_at(&mut file.payload, offset, cx)
    }

    fn admitted_work_demands(&self, _: &ArtifactCommandInputs<'_, App>, _: &StepContext<'_>) -> Result<RetirementDemand, ValueError> {
        if self.psd_pending && self.import.mutations.is_none() {
            self.psd.next_demand(self.import.ingress.output())
        } else {
            Ok(RetirementDemand { depth: 1, ..Default::default() })
        }
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> { self.step_with_instance_owner(input, None, cx) }

    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, App>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if self.json {
            return self.step_json(input, cx);
        }
        if let Some((width, height)) = self.extent.take() {
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
            base64_ingress::image_storage::admit_encoded_extent(input.snapshot, width, height, locale)?;
        }
        if self.psd_pending {
            return self.step_psd(input, cx);
        }
        if !self.import.png.started() {
            if let Some(bytes) = self.import.ingress.output() {
                let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
                base64_ingress::image_storage::admit_header(input.snapshot, bytes, locale)?;
            }
        }
        if !self.import.advance_candidate(None, u32::MAX as usize, cx)? {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: IMPORTING.as_bytes() });
        }
        if let Some(owner) = owner.filter(|_| !self.import.png.flattened_psd()) {
            if let Some(added) = self.import.mutations.as_deref().and_then(|rows| rows.iter().find_map(|row| match row { RasterMutation::AddLayerAsset(added) => Some(added), _ => None })) {
                let version = semio_s_artifact_raster_raster_editor_panels::thumbnail_work::RasterThumbnailVersion { generation: input.operation.generation, canonical_revision: input.operation.canonical_base_revision };
                let before = (cx.retained_progress(), cx.original_work_units_spent());
                if !self.preview.step(owner, input.operation.operation_id, &added.asset_id, &added.asset, version, cx)? {
                    return Ok(if before == (cx.retained_progress(), cx.original_work_units_spent()) { ArtifactCommandWorkStep::Pending { stage: "raster-import-thumbnail", preview: IMPORTING.as_bytes() } } else { ArtifactCommandWorkStep::Progress { stage: "raster-import-thumbnail", preview: IMPORTING.as_bytes() } });
                }
            }
        }
        let bytes = size_of::<Option<Vec<RasterMutation>>>() + size_of::<Emit<RasterMutation, RasterConfigMutation>>();
        let layer = imported_layer_id(self.import.mutations.as_deref()).ok_or_else(import_invalid)?;
        let properties = self.import.png.properties.ok_or_else(import_invalid)?;
        let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
        let notice = base64_ingress::image_storage::admit_new_image(input.snapshot, properties.width, properties.height, locale)?;
        let notice = match self.import.builder.fitted_from {
            Some(from) => Some(base64_ingress::image_storage::fit_notice(from, (properties.width, properties.height), notice, locale)),
            None => notice,
        };
        let warning_locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
        let warning = self.import.png.flattened_psd().then(|| base64_ingress::psd_flatten_warning(warning_locale));
        let effect_count = usize::from(notice.is_some()) + usize::from(warning.is_some());
        let notice_bytes = notice.as_ref().map_or(0, |message| message.capacity()) + warning.map_or(0, str::len) + effect_count * size_of::<semio_framework::kernel::Effect>();
        let selection_bytes = notice_bytes + size_of::<semio_plugin::InteractionWrite>() + size_of::<protocol::InteractionTarget>() + crate::RASTER_INTERACTION_DOMAIN.len() + crate::RASTER_INTERACTION_GRANULARITY.len() + layer.len();
        let canvas = crate::commands::change_canvas_size::first_image(input.snapshot, properties.width, properties.height);
        let (rows, room) = self.import.mutations.as_ref().map_or((0, 0), |mutations| (mutations.len(), mutations.capacity()));
        let (moved, grown, released) = if canvas.is_some() { (rows * size_of::<RasterMutation>(), (rows + 1) * size_of::<RasterMutation>(), room * size_of::<RasterMutation>()) } else { (0, 0, 0) };
        let mut emit = None;
        admit_original_construction_settled(cx, &mut self.import.construction, &mut emit, OriginalConstructionDemand { items: 1, copy_bytes: bytes + moved, capacity_bytes: selection_bytes + grown, release_bytes: released, depth: 1 }, 1, |_, actual| {
            let taken = self.import.mutations.take();
            let result = taken.ok_or_else(import_invalid).and_then(|mut artifact_mutations| {
                if let Some(canvas) = canvas {
                    artifact_mutations.try_reserve_exact(1).map_err(|_| import_invalid())?;
                    artifact_mutations.push(canvas);
                }
                let interaction_writes = imported_layer_id(Some(&artifact_mutations)).map(|layer| semio_plugin::InteractionWrite::replace(crate::RASTER_INTERACTION_DOMAIN, crate::RASTER_INTERACTION_GRANULARITY, Some(layer.to_owned()))).into_iter().collect();
                let mut effects = Vec::with_capacity(effect_count); let mut message_bytes = 0;
                if let Some(message) = notice { message_bytes += message.capacity(); effects.push(semio_framework::kernel::Effect::Notify { message }); }
                if let Some(warning) = warning { let message = warning.to_owned(); message_bytes += message.capacity(); effects.push(semio_framework::kernel::Effect::Notify { message }); }
                let capacity = selection_bytes - notice_bytes + grown + effects.capacity() * size_of::<semio_framework::kernel::Effect>() + message_bytes;
                *actual = Some(capacity);
                let emit = Emit { artifact_mutations, interaction_writes, effects, ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() };
                Ok((emit, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes + moved, retained_capacity_bytes: capacity, released_bytes: released, ..Default::default() }))
            });
            RetainedWorkOutcome { result, work: 1 }
        })?;
        Ok(emit.map_or(ArtifactCommandWorkStep::Pending { stage: "raster-import-publish", preview: b"" }, ArtifactCommandWorkStep::Complete))
    }

    fn begin_close(&mut self) {
        self.psd.cancel();
        self.import.begin_close();
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.psd.terminal_is_empty() {
            return Ok(match self.psd.close_step(cx)? { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if !self.preview.terminal_is_empty() {
            return Ok(match self.preview.close_step(cx)? { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        self.import.close_step(cx)
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(CLOSE_PAGE)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands(bytes)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(CLOSE_PAGE)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(CLOSE_PAGE)?.depth)
    }
    fn terminal_is_empty(&self) -> bool {
        self.psd.terminal_is_empty() && self.preview.terminal_is_empty() && self.import.terminal_is_empty()
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
}
