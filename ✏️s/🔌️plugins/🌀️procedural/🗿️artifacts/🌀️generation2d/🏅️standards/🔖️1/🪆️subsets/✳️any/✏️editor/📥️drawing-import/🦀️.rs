//! 📥️ The retained `importDrawing` route: one file is read in steps with progress and cancellation between steps. A drawing
//! lands as one source of the graph in one undoable edit; a `.json` or `.txt` document replaces the whole generator.
//!
//! @see ../../🚪️io/📥️import/🖊️drawing/🦀️.rs

use super::*;
use semio_framework_diagnostic::notice::{notice_line, ItemNotice};
use semio_s_artifact_procedural_2d_io::import::deserializers::artifacts::{json::v_rfc8259::any as json_in, txt::v_utf_8::any as txt_in};
use semio_s_artifact_procedural_2d_io::import::drawing::{bytes_of, drawing_source_leaves, DrawingImport};

//#region 📥️DrawingImportRoute
pub(super) const GENERATION2D_DRAWING_IMPORT_TOOL_IDS: &[&str] = &["importDrawing"];

/// 🎒️ One whole picked file with its envelope: what the paged command ingress can assemble.
pub(super) const GENERATION2D_DRAWING_IMPORT_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

/// 📏️ The most transferred bytes the framework reassembles for one import, leaving the envelope its room. The shell sends
/// the file in chunks, with progress and cancel; the drawing it yields is bounded by the document, not the file.
pub(super) const GENERATION2D_DRAWING_IMPORT_STAGING_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES - 65_536;

pub(super) fn generation2d_drawing_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION2D_DRAWING_IMPORT_RAW_BYTES, GENERATION2D_RETAINED_DECODED_ITEMS, GENERATION2D_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

const PROGRESS: [&str; 5] = [
    r#"{"en":"Reading the drawing file","de":"Zeichnungsdatei wird gelesen"}"#,
    r#"{"en":"Importing the drawing","de":"Zeichnung wird importiert"}"#,
    r#"{"en":"Importing the drawing: a quarter done","de":"Zeichnung wird importiert: ein Viertel fertig"}"#,
    r#"{"en":"Importing the drawing: half done","de":"Zeichnung wird importiert: zur Hälfte fertig"}"#,
    r#"{"en":"Importing the drawing: almost done","de":"Zeichnung wird importiert: fast fertig"}"#,
];

/// 📄️ The reader of a whole document, where the file name states one.
fn document_reader(name: &str) -> Option<fn(&[u8]) -> Result<Generation2dSnapshot, semio_framework_diagnostic::TextError>> {
    match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "json" => Some(json_in::deserialize_bytes),
        "txt" => Some(txt_in::deserialize_bytes),
        _ => None,
    }
}

pub(super) struct Generation2dDrawingImportWork {
    instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    import: Option<DrawingImport>,
    consumed: bool,
}

impl Generation2dDrawingImportWork {
    pub(super) fn new(instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { instance_owner, import: None, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Generation2dPlayApp>> for Generation2dDrawingImportWork {
    fn tool_id(&self) -> &'static str {
        "importDrawing"
    }

    fn extent(&self, command: &Generation2dCommand, snapshot: &Generation2dSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation2dPlayApp>>>) -> Option<usize> {
        generation2d_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        command_work_step_demands::<EditorApp<Generation2dPlayApp>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("generation2d-drawing-import-work-repeated"));
            }
            let Generation2dCommand::ImportDrawing(payload) = input.command else {
                return Err(Fault::from("generation2d-drawing-import-route-rejected"));
            };
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "drawingImport", preview: b"" });
            }
            if let Some(read) = document_reader(&payload.name) {
                let refused = |message: String| Fault::new(FaultOrigin::App, FaultCode::new("generation2d.import.unreadable"), message);
                let bytes = bytes_of(&payload.payload).map_err(|refusal| refused(refusal.to_string()))?;
                let document = read(&bytes).map_err(|error| refused(format!("the document cannot be read: {error} | das Dokument kann nicht gelesen werden: {error}")))?;
                self.consumed = true;
                let effect = semio_s_artifact_procedural_2d_editor_commands::set_active_example::reset_generation2d_document_effect(&document);
                let selected = document.generation.selected_generation_id.clone();
                document.retire_cold();
                let config_mutations = if input.config.selected_generation_id == selected { Vec::new() } else { vec![Generation2dConfigMutation::SetSelectedGeneration(semio_s_artifact_procedural_2d_editor_config::SetSelectedGenerationSetting { selected_generation_id: selected })] };
                return Ok(ArtifactCommandWorkStep::Complete(Emit { effects: vec![effect], config_mutations, ..Default::default() }));
            }
            let import = self.import.get_or_insert_with(|| DrawingImport::new(&payload.name, &payload.payload));
            let step = import.step().map_err(|refusal| Fault::new(FaultOrigin::App, FaultCode::new(refusal.code()), refusal.to_string()))?;
            let Some(scene) = step else {
                let (written, total) = import.progress();
                let phase = if total == 0 { 0 } else { 1 + (written * 4 / total).min(3) };
                return Ok(ArtifactCommandWorkStep::Progress { stage: "drawingImport", preview: PROGRESS[phase].as_bytes() });
            };
            self.consumed = true;
            self.import = None;
            let found: Vec<ItemNotice> = scene.notices.iter().map(|notice| ItemNotice { item: Vec::new(), notice: notice.clone() }).collect();
            let mut emit = Emit { artifact_mutations: drawing_source_leaves(&input.snapshot.host_snapshot, scene.value), ..Default::default() };
            if let (Some(en), Some(de)) = (notice_line(&found, "en"), notice_line(&found, "de")) {
                emit.effects.push(Effect::Notify { message: format!("en: {en} | de: {de}") });
            }
            let windows = generation2d_preview_windows(input.context.and_then(|context| context.view_state.as_deref()));
            let unserved = semio_s_artifact_procedural_2d_preview_eval::unserved_kinds(&input.snapshot.host_snapshot);
            self.instance_owner.with_mut::<Generation2dInstanceOperationOwner, _>(|owner| owner.owe_attached_previews_for_mutations(&windows, &unserved, &mut emit, input.operation.retained))?;
            Ok(ArtifactCommandWorkStep::Complete(emit))
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) {
        self.import = None;
    }
}

pub struct Generation2dDrawingImportJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation2dDrawingImportJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION2D_DRAWING_IMPORT_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Generation2dDrawingImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Generation2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Generation2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION2D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation2d_drawing_import_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION2D_DRAWING_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for Generation2dDrawingImportJobFactory {
    type Owner = EditorApp<Generation2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GENERATION2D_DRAWING_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_2D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importDrawing", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] }];
}

pub(super) struct Generation2dDrawingImportJobFactoryProofs;

impl Generation2dDrawingImportJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#editor",
        artifact_schema: "generation.2d",
        factory: "Generation2dDrawingImportJobFactory",
        factory_type: Generation2dDrawingImportJobFactory,
        contract: generation2d_drawing_import_contract(),
        tools: ["importDrawing"]
    }

    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }
}
//#endregion 📥️DrawingImportRoute
