//! 🧵️ Forms retained commands: the retained tool ids and limits, the window command work cursor and the bounded command job factory.

use super::*;
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::{Merged, TableExport};

//#region 🧵️RetainedCommands
/// 🧾️ Every Forms tool id in `FormsCommand` declaration order, kept exact against the generated
/// command catalog, proof rows, and publication contracts by the exhaustiveness law below.
pub const FORMS_RETAINED_TOOL_IDS: &[&str] = &[
    "setTryValue",
    "setTryValues",
    "resetTry",
    "previousStep",
    "nextStep",
    "submit",
    "setContributions",
    "addStep",
    "patchStep",
    "removeStep",
    "moveStep",
    "updateForm",
    "addBlock",
    "removeBlock",
    "patchQuestions",
    "patchQuestionOptions",
    "addQuestionOption",
    "removeQuestionOption",
    "patchVectorField",
    "addVectorField",
    "removeVectorField",
    "moveBlock",
    "dropQuestionKind",
    "setSpecJson",
    "setActiveExample",
    "exportSnapshot",
    "setTryValueStep",
    "exportResponses",
    "discardResponse",
    "exportTable",
    "importTableRequest",
    "importTableFile",
];

pub const FORMS_STANDARD_TOOL_IDS: &[&str] = &[
    "setTryValues",
    "resetTry",
    "previousStep",
    "nextStep",
    "submit",
    "setContributions",
    "addStep",
    "patchStep",
    "removeStep",
    "moveStep",
    "updateForm",
    "addBlock",
    "removeBlock",
    "patchQuestionOptions",
    "addQuestionOption",
    "removeQuestionOption",
    "patchVectorField",
    "addVectorField",
    "removeVectorField",
    "moveBlock",
    "dropQuestionKind",
    "setSpecJson",
    "setActiveExample",
    "exportSnapshot",
    "setTryValueStep",
    "exportResponses",
    "discardResponse",
    "exportTable",
    "importTableRequest",
];

pub const FORMS_PAGED_VALUE_RAW_BYTES: usize = 131_072;

pub fn forms_paged_value_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_PAGED_VALUE_RAW_BYTES, 640, 64, 4_096, 7_500)
}

/// 📏️ The admitted wire of one imported file: its largest data url plus the name and framing.
pub const FORMS_TABLE_IMPORT_RAW_BYTES: usize = import_table_request::FORMS_TABLE_FILE_BYTES + 4_096;

/// 🪜️ Decoding, merging and publishing are one progress step each.
pub const FORMS_TABLE_IMPORT_STEPS: usize = 3;

pub fn forms_table_import_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_TABLE_IMPORT_RAW_BYTES, 64, 64, 4_096, 7_500)
}

pub fn forms_tool_raw_bytes(tool_id: &str) -> usize {
    match tool_id {
        "patchQuestions" | "setTryValue" => FORMS_PAGED_VALUE_RAW_BYTES,
        "importTableFile" => FORMS_TABLE_IMPORT_RAW_BYTES,
        _ => FORMS_RETAINED_RAW_BYTES,
    }
}

const FORMS_RETAINED_PAYLOAD_SCHEMA: &str = "forms.tool-command.v1";

pub const FORMS_RETAINED_RAW_BYTES: usize = 16_384;

pub const FORMS_STORE_MUTATION_MAXIMUM_BYTES: usize = store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;

pub fn forms_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_RETAINED_RAW_BYTES, 64, 64, 4_096, 7_500)
}

pub struct FormsWindowCommandWork {
    pub tool_id: &'static str,
    completed: bool,
    response_export: Option<crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport>,
    table_export: Option<TableExport>,
    table_import: Option<FormsTableImport>,
}

/// 📥️ What an import holds between its progress steps.
pub enum FormsTableImport {
    Opened(Vec<u8>),
    Merged(Box<Merged>),
}

impl FormsWindowCommandWork {
    pub fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false, response_export: None, table_export: None, table_import: None } }
}

pub fn forms_try_view<'a>(view: &'a semio_plugin::ViewModel, window_id: &str, window_kind_id: &str) -> Result<&'a semio_plugin::ViewModel, Fault> {
    if view.window_id.as_deref() != Some(window_id)
        || window_kind_id != support::FORMS_PLAY_WINDOW_TRY
        || !view.window_instances.iter().any(|window| window.id == window_id && window.window_kind_id == window_kind_id)
    {
        return Err(Fault::from("forms-try-window-route-stale"));
    }
    Ok(view)
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<FormsPlayApp>> for FormsWindowCommandWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str { self.tool_id }

    fn extent(
        &self,
        command: &FormsCommand,
        snapshot: &FormsSnapshot,
        _interaction: &protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<FormsPlayApp>>>,
    ) -> Option<usize> {
        if self.completed || command.command_id() != self.tool_id { return None; }
        match command {
            FormsCommand::ExportResponses(_) => Some(crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport::work_items(&snapshot.responses)),
            FormsCommand::ExportTable(_) => Some(TableExport::work_items(snapshot)),
            FormsCommand::ImportTableFile(_) => Some(FORMS_TABLE_IMPORT_STEPS),
            FormsCommand::SetTryValue(_)
            | FormsCommand::SetTryValues(_)
            | FormsCommand::SetTryValueStep(_)
            | FormsCommand::ResetTry(_)
            | FormsCommand::PreviousStep(_)
            | FormsCommand::NextStep(_)
            | FormsCommand::Submit(_) => context?.view_state.as_deref().map(|_| 1),
            _ => Some(1),
        }
    }

    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<FormsPlayApp>>,
    _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<FormsPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if self.completed || input.command.command_id() != self.tool_id { return Err(Fault::from("forms-window-work-terminal")); }
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
        let mut emit = Emit::default();
        let mut transient = None;
        match input.command {
            FormsCommand::ExportResponses(payload) => {
                if self.response_export.is_none() {
                    self.response_export = Some(crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport::new(&payload.format).map_err(Fault::from)?);
                }
                let Some(data) = self.response_export.as_mut().expect("admitted response exporter").advance(&input.snapshot.responses) else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-export-responses", preview: br#"{"en":"Exporting answers","de":"Antworten werden exportiert"}"# });
                };
                emit = export_responses::download(payload, input.snapshot, data)?;
            }
            FormsCommand::ExportTable(payload) => {
                if self.table_export.is_none() {
                    self.table_export = Some(TableExport::new(&payload.format, payload.table.as_deref()).map_err(export_table::fault)?);
                }
                let Some((file, issues)) = self.table_export.as_mut().expect("admitted table exporter").advance(input.snapshot).map_err(export_table::fault)? else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-export-table", preview: r#"{"en":"Exporting the table","de":"Tabelle wird exportiert"}"#.as_bytes() });
                };
                emit = export_table::download(file, &issues, input.context.and_then(|context| context.view_state.as_deref()));
            }
            FormsCommand::ImportTableFile(payload) => match self.table_import.take() {
                None => {
                    self.table_import = Some(FormsTableImport::Opened(import_table_file::opened_file_bytes(&payload.payload)?));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-read", preview: r#"{"en":"Reading the file","de":"Datei wird gelesen"}"#.as_bytes() });
                }
                Some(FormsTableImport::Opened(bytes)) => {
                    self.table_import = Some(FormsTableImport::Merged(Box::new(import_table_file::merge(input.snapshot, &payload.name, &bytes)?)));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-merge", preview: r#"{"en":"Merging the rows","de":"Zeilen werden zusammengeführt"}"#.as_bytes() });
                }
                Some(FormsTableImport::Merged(merged)) => emit = import_table_file::edit(input.snapshot, &payload.name, &merged, input.context.and_then(|context| context.view_state.as_deref())),
            },
            FormsCommand::SetTryValue(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
                let output = set_try_value::start_window(payload, input.operation, &try_window::transient::from_snapshot(context.window_transient.as_ref()), &lease)?;
                emit = output.emit;
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::SetTryValues(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
                let output = set_try_values::start_window(payload, input.operation, &try_window::transient::from_snapshot(context.window_transient.as_ref()), &lease)?;
                emit = output.emit;
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::SetTryValueStep(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
                let output = set_try_value::advance_window(input.snapshot, payload, input.operation, &try_window::transient::from_snapshot(context.window_transient.as_ref()), &lease)?;
                emit = output.emit;
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::ResetTry(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
                let (output, config) = reset_try::handle_window(payload, input.operation, &lease)?;
                emit = output.emit;
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), config)?);
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::PreviousStep(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let next = previous_step::handle_window(payload, &try_window::config::from_snapshot(context.window_config.as_ref()))?;
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), next)?);
            }
            FormsCommand::NextStep(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let next = next_step::handle_window(payload, input.snapshot, &try_window::config::from_snapshot(context.window_config.as_ref()), &try_window::transient::from_snapshot(context.window_transient.as_ref()))?;
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), next)?);
            }
            FormsCommand::Submit(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let (output, config) = submit::handle_window(input.snapshot, &try_window::config::from_snapshot(context.window_config.as_ref()), &try_window::transient::from_snapshot(context.window_transient.as_ref()), input.operation.canonical_base_revision_hex())?;
                emit = output;
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), config)?);
            }
            _ => emit = input.command.dispatch(&doc, &cfg)?,
        }
        self.completed = true;
        match transient {
            Some(mutation) => Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                emit,
                ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![mutation] },
            }),
            None => Ok(ArtifactCommandWorkStep::Complete(emit)),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) {
        if let Some(work) = self.response_export.as_mut() { work.cancel(); }
        if let Some(work) = self.table_export.as_mut() { work.cancel(); }
        self.table_import = None;
    }

    fn terminal_is_empty(&self) -> bool {
        self.response_export.as_ref().is_none_or(|work| work.is_empty()) && self.table_export.as_ref().is_none_or(TableExport::is_empty) && self.table_import.is_none()
    }
}

pub struct FormsBoundedCommandJobFactory {
    pub keys: Vec<ToolFactoryKey>,
}

impl FormsBoundedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: FORMS_STANDARD_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for FormsBoundedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<FormsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<FormsPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        FORMS_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        forms_bounded_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FORMS_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for FormsBoundedCommandJobFactory {
    type Owner = EditorApp<FormsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FORMS_STANDARD_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "setTryValues", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "resetTry", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "previousStep", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "nextStep", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "submit", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "addStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "moveStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "updateForm", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addBlock", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeBlock", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchQuestionOptions", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addQuestionOption", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeQuestionOption", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchVectorField", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addVectorField", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeVectorField", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "moveBlock", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "dropQuestionKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setSpecJson", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "exportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "setTryValueStep", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportResponses", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "discardResponse", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "exportTable", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importTableRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}
//#endregion 🧵️RetainedCommands

pub struct FormsPagedValueCommandJobFactory { keys: Vec<ToolFactoryKey> }

impl FormsPagedValueCommandJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, "setTryValue"), ToolFactoryKey::new(controller, "patchQuestions")] } }
}

impl semio_framework::ToolJobFactory for FormsPagedValueCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<FormsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<FormsPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "forms.paged-value-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { forms_paged_value_bounded_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FORMS_PAGED_VALUE_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for FormsPagedValueCommandJobFactory {
    type Owner = EditorApp<FormsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &["setTryValue", "patchQuestions"];
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "setTryValue", lanes: &[ArtifactToolPublicationLane::WindowTransient] }, ArtifactToolPublicationContract { tool_id: "patchQuestions", lanes: &[ArtifactToolPublicationLane::Artifact] }];
}

pub struct FormsTableImportJobFactory { keys: Vec<ToolFactoryKey> }

impl FormsTableImportJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, "importTableFile")] } }
}

impl semio_framework::ToolJobFactory for FormsTableImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<FormsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<FormsPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "forms.table-import-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { forms_table_import_bounded_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FORMS_TABLE_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for FormsTableImportJobFactory {
    type Owner = EditorApp<FormsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &["importTableFile"];
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importTableFile", lanes: &[ArtifactToolPublicationLane::Artifact] }];
}

struct FormsStandardProofs;
impl FormsStandardProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<FormsPlayApp>,
        owner_file: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.forms.forms@1/*#editor",
        artifact_schema: "forms.form",
        factory: "FormsBoundedCommandJobFactory",
        factory_type: FormsBoundedCommandJobFactory,
        tools: {
            "setTryValues" => forms_bounded_contract(),
            "resetTry" => forms_bounded_contract(),
            "previousStep" => forms_bounded_contract(),
            "nextStep" => forms_bounded_contract(),
            "submit" => forms_bounded_contract(),
            "setContributions" => forms_bounded_contract(),
            "addStep" => forms_bounded_contract(),
            "patchStep" => forms_bounded_contract(),
            "removeStep" => forms_bounded_contract(),
            "moveStep" => forms_bounded_contract(),
            "updateForm" => forms_bounded_contract(),
            "addBlock" => forms_bounded_contract(),
            "removeBlock" => forms_bounded_contract(),
            "patchQuestionOptions" => forms_bounded_contract(),
            "addQuestionOption" => forms_bounded_contract(),
            "removeQuestionOption" => forms_bounded_contract(),
            "patchVectorField" => forms_bounded_contract(),
            "addVectorField" => forms_bounded_contract(),
            "removeVectorField" => forms_bounded_contract(),
            "moveBlock" => forms_bounded_contract(),
            "dropQuestionKind" => forms_bounded_contract(),
            "setSpecJson" => forms_bounded_contract(),
            "setActiveExample" => forms_bounded_contract(),
            "exportSnapshot" => forms_bounded_contract(),
            "exportResponses" => forms_bounded_contract(),
            "discardResponse" => forms_bounded_contract(),
            "setTryValueStep" => forms_bounded_contract(),
            "exportTable" => forms_bounded_contract(),
            "importTableRequest" => forms_bounded_contract(),
        }
    }
}

struct FormsPagedValueProofs;
impl FormsPagedValueProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<FormsPlayApp>,
        owner_file: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.forms.forms@1/*#editor",
        artifact_schema: "forms.form",
        factory: "FormsPagedValueCommandJobFactory",
        factory_type: FormsPagedValueCommandJobFactory,
        contract: forms_paged_value_bounded_contract(),
        tools: ["setTryValue", "patchQuestions"]
    }
}

struct FormsTableImportProofs;
impl FormsTableImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<FormsPlayApp>,
        owner_file: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.forms.forms@1/*#editor",
        artifact_schema: "forms.form",
        factory: "FormsTableImportJobFactory",
        factory_type: FormsTableImportJobFactory,
        contract: forms_table_import_bounded_contract(),
        tools: ["importTableFile"]
    }
}

pub fn forms_command_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    let mut proofs = FormsStandardProofs::bounded_first_step_tool_proofs();
    proofs.extend(FormsPagedValueProofs::bounded_first_step_tool_proofs());
    proofs.extend(FormsTableImportProofs::bounded_first_step_tool_proofs());
    proofs.sort_by_key(|proof| FORMS_RETAINED_TOOL_IDS.iter().position(|id| *id == proof.tool_id()).unwrap());
    proofs
}

