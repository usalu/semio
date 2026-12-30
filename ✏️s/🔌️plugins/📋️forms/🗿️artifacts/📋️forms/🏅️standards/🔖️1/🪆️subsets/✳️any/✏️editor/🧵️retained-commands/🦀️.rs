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
    "openFill",
    "openThanksLink",
    "importTableFile",
    "openSharedLink",
    "showResponses",
    "importForm",
    "applyImport",
    "cancelImport",
    "patchForm",
    "renameBlock",
    "renameStep",
    "removeBlocks",
    "moveBlocks",
    "duplicateBlocks",
    "duplicateStep",
    "showRows",
    "selectRange",
    "selectAllBlocks",
    "searchOutline",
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
    "openFill",
    "openThanksLink",
    "showResponses",
    "applyImport",
    "cancelImport",
    "renameBlock",
    "renameStep",
    "removeBlocks",
    "moveBlocks",
    "duplicateBlocks",
    "duplicateStep",
    "showRows",
    "selectRange",
    "selectAllBlocks",
    "searchOutline",
];

pub const FORMS_PAGED_VALUE_RAW_BYTES: usize = crate::answering::ANSWER_WIRE_BYTES;

pub fn forms_paged_value_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_PAGED_VALUE_RAW_BYTES, 640, 64, 4_096, 7_500)
}

/// 🗃️ An import carries a whole picked file.
pub const FORMS_IMPORT_RAW_BYTES: usize = super::import_form::plan::IMPORT_PAYLOAD_MAXIMUM_BYTES + 65_536;

pub fn forms_import_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_IMPORT_RAW_BYTES, 64, 64, 4_096, 7_500)
}

/// 📏️ The admitted wire of one imported file: its largest data url plus the name and framing.
pub const FORMS_TABLE_IMPORT_RAW_BYTES: usize = import_table_request::FORMS_TABLE_FILE_BYTES + 4_096;

pub fn forms_table_import_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_TABLE_IMPORT_RAW_BYTES, 64, 64, 4_096, 7_500)
}

pub fn forms_tool_raw_bytes(tool_id: &str) -> usize {
    match tool_id {
        "patchQuestions" | "setTryValue" | "openSharedLink" | "patchForm" => FORMS_PAGED_VALUE_RAW_BYTES,
        "importTableFile" => FORMS_TABLE_IMPORT_RAW_BYTES,
        "importForm" => FORMS_IMPORT_RAW_BYTES,
        _ => FORMS_RETAINED_RAW_BYTES,
    }
}

const FORMS_RETAINED_PAYLOAD_SCHEMA: &str = "forms.tool-command.v1";

pub const FORMS_RETAINED_RAW_BYTES: usize = 16_384;

pub const FORMS_STORE_MUTATION_MAXIMUM_BYTES: usize = store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;

pub fn forms_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FORMS_RETAINED_RAW_BYTES, 64, 64, 4_096, 7_500)
}

pub const FORMS_REPORT_STEP: usize = 250;

/// 🎯️ The framework selection of the form, which gestures without named ids act on.
/// 🧩️ The extension kinds this host offers, so a question it cannot ask never blocks a page or a submission.
fn offered_kinds(config: &crate::forms_config::FormsConfig) -> Vec<String> {
    crate::answering::render::offered_kinds(&crate::editor::forms::contributions::parse_contributions(config))
}

fn selected(interaction: &protocol::InteractionState) -> &[String] {
    interaction.selection.get(FORMS_INTERACTION_FIELDS).map_or(&[], |selection| selection.ids.as_slice())
}

pub struct FormsWindowCommandWork {
    pub tool_id: &'static str,
    completed: bool,
    response_export: Option<crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport>,
    table_export: Option<TableExport>,
    table_import: Option<FormsTableImport>,
    backup_export: Option<export_snapshot::BackupExport>,
    report: Option<(responses::results::transient::FormsResultsWindowTransient, crate::schema::response::report::ReportBuilder)>,
    submission: Option<submit::SubmitWork>,
    import_run: Option<import_form::ImportRun>,
}

/// 📥️ What an import holds between its progress steps.
pub enum FormsTableImport {
    Decoding(import_table_file::OpenedFileReader),
    Opened(Vec<u8>),
    Parsing(semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::DelimitedTableReader),
    MergeFile(Vec<u8>),
    Merging(Box<semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::TableMerge>),
    Merged(Box<Merged>),
}

impl FormsWindowCommandWork {
    pub fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false, response_export: None, table_export: None, table_import: None, backup_export: None, report: None, submission: None, import_run: None } }
}

/// 🚰️ The answers a navigation or submission must see: every edit still waiting is applied first. The second value is what
/// still has to be published.
fn drained_answers(
    snapshot: &FormsSnapshot,
    operation: &semio_plugin::AppOperationContext,
    context: &semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<FormsPlayApp>>,
) -> Result<(try_window::transient::FormsTryWindowTransient, Option<try_window::transient::FormsTryWindowTransient>), Fault> {
    let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
    let published = try_window::transient::from_snapshot(context.window_transient.as_ref());
    let window = try_window::config::from_snapshot(context.window_config.as_ref());
    let restored = if published.try_values.is_empty() { try_window::persisted_answers(&snapshot.definition, &window.answers_json) } else { Default::default() };
    Ok(match set_try_value::drain(snapshot, operation, &lease, &published, &restored)? {
        Some(values) => (values.clone(), Some(values)),
        None => (published, None),
    })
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
            FormsCommand::ImportTableFile(payload) => Some(import_table_file::work_items(&payload.name, payload.payload.len(), snapshot.responses.len())),
            FormsCommand::ExportSnapshot(_) => Some(export_snapshot::BackupExport::work_items(snapshot)),
            FormsCommand::ImportForm(payload) => Some(import_form::ImportRun::work_items(payload.payload.len())),
            FormsCommand::Submit(_) => context?.view_state.as_deref().map(|_| submit::SubmitWork::work_items(snapshot)),
            FormsCommand::SetTryValue(_)
            | FormsCommand::SetTryValues(_)
            | FormsCommand::SetTryValueStep(_)
            | FormsCommand::ResetTry(_)
            | FormsCommand::PreviousStep(_)
            | FormsCommand::NextStep(_) => context?.view_state.as_deref().map(|_| 1),
            FormsCommand::ShowResponses(_) => context?.view_state.as_deref().map(|_| snapshot.responses.len() / FORMS_REPORT_STEP + 2),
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
                    self.response_export = Some(crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport::new(&payload.format, &input.snapshot.definition).map_err(Fault::from)?);
                }
                let Some(data) = self.response_export.as_mut().expect("admitted response exporter").advance(&input.snapshot.responses) else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-export-responses", preview: br#"{"en":"Exporting responses","de":"Antworten werden exportiert"}"# });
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
                    self.table_import = Some(FormsTableImport::Decoding(import_table_file::OpenedFileReader::new(&payload.payload)?));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-read", preview: r#"{"en":"Reading the file","de":"Datei wird gelesen"}"#.as_bytes() });
                }
                Some(FormsTableImport::Decoding(mut reader)) => {
                    self.table_import = Some(match reader.advance(&payload.payload)? {
                        Some(bytes) => FormsTableImport::Opened(bytes),
                        None => FormsTableImport::Decoding(reader),
                    });
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-read", preview: r#"{"en":"Reading the file","de":"Datei wird gelesen"}"#.as_bytes() });
                }
                Some(FormsTableImport::Opened(bytes)) => {
                    if semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::is_delimited_table(&payload.name) {
                        self.table_import = Some(FormsTableImport::Parsing(import_table_file::delimited_reader(&payload.name, bytes)?));
                        return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-parse", preview: r#"{"en":"Reading table rows","de":"Tabellenzeilen werden gelesen"}"#.as_bytes() });
                    }
                    self.table_import = Some(FormsTableImport::MergeFile(bytes));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-merge", preview: r#"{"en":"Merging the rows","de":"Zeilen werden zusammengeführt"}"#.as_bytes() });
                }
                Some(FormsTableImport::Parsing(mut reader)) => {
                    if reader.advance(import_table_file::TABLE_IMPORT_DECODE_SLICE).map_err(|issue| Fault::from(format!("forms-table-import-invalid: {}", issue.en)))? {
                        self.table_import = Some(FormsTableImport::Merging(Box::new(import_table_file::delimited_merge(reader)?)));
                        return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-merge", preview: r#"{"en":"Merging the rows","de":"Zeilen werden zusammengeführt"}"#.as_bytes() });
                    }
                    self.table_import = Some(FormsTableImport::Parsing(reader));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-parse", preview: r#"{"en":"Reading table rows","de":"Tabellenzeilen werden gelesen"}"#.as_bytes() });
                }
                Some(FormsTableImport::MergeFile(bytes)) => {
                    self.table_import = Some(FormsTableImport::Merging(Box::new(import_table_file::read_merge(&payload.name, &bytes)?)));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-merge", preview: r#"{"en":"Merging the rows","de":"Zeilen werden zusammengeführt"}"#.as_bytes() });
                }
                Some(FormsTableImport::Merging(mut merge)) => {
                    let Some(merged) = merge.advance(input.snapshot, import_table_file::TABLE_IMPORT_DECODE_SLICE) else {
                        self.table_import = Some(FormsTableImport::Merging(merge));
                        return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-merge", preview: r#"{"en":"Merging the rows","de":"Zeilen werden zusammengeführt"}"#.as_bytes() });
                    };
                    self.table_import = Some(FormsTableImport::Merged(Box::new(merged)));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-import-table-publish", preview: r#"{"en":"Preparing the import","de":"Import wird vorbereitet"}"#.as_bytes() });
                }
                Some(FormsTableImport::Merged(merged)) => emit = import_table_file::edit(input.snapshot, &payload.name, &merged, input.context.and_then(|context| context.view_state.as_deref())),
            },
            FormsCommand::ImportForm(payload) => {
                let run = self.import_run.get_or_insert_with(Default::default);
                match run.advance(payload, input.snapshot, input.config)? {
                    import_form::ImportTurn::Done(done) => emit = done,
                    import_form::ImportTurn::Working(stage) => {
                        let (stage, preview): (&'static str, &'static [u8]) = match stage {
                            "receiving" => ("forms-import-receiving", br#"{"en":"Receiving the file","de":"Datei wird empfangen"}"#),
                            "responses" => ("forms-import-responses", b"{\"en\":\"Reading responses\",\"de\":\"Antworten werden gelesen\"}"),
                            "planning" => ("forms-import-planning", b"{\"en\":\"Comparing with the form\",\"de\":\"Wird mit dem Formular verglichen\"}"),
                            _ => ("forms-import-reading", br#"{"en":"Reading the file","de":"Datei wird gelesen"}"#),
                        };
                        return Ok(ArtifactCommandWorkStep::Progress { stage, preview });
                    }
                }
            }
            FormsCommand::ExportSnapshot(payload) => {
                let export = self.backup_export.get_or_insert_with(|| export_snapshot::BackupExport::new(input.snapshot));
                let Some(download) = export.advance(payload, input.snapshot)? else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-export-snapshot", preview: br#"{"en":"Preparing the form file","de":"Formulardatei wird vorbereitet"}"# });
                };
                emit = download;
            }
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
                let window = try_window::config::from_snapshot(context.window_config.as_ref());
                let working = try_window::transient::from_snapshot(context.window_transient.as_ref());
                let restored = if working.try_values.is_empty() { try_window::persisted_answers(&input.snapshot.definition, &window.answers_json) } else { Default::default() };
                let output = set_try_value::advance_restored(input.snapshot, payload, input.operation, &working, &lease, &restored)?;
                emit = output.emit;
                if let Some(next) = &output.transient {
                    emit.window_config_mutations.extend(try_window::config::addressed(view, &window, try_window::persisted(&input.snapshot.definition, &window, next))?);
                }
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::ResetTry(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let lease = try_window::transient::FormsTryWindowLease::capture(context.window_transient.as_ref())?;
                let (output, mut config) = reset_try::handle_window(payload, input.operation, &lease)?;
                config.shuffle_seed = try_window::reseeded(try_window::config::from_snapshot(context.window_config.as_ref()).shuffle_seed);
                emit = output.emit;
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), config)?);
                transient = output.transient.map(|state| try_window::transient::addressed(view, state)).transpose()?;
            }
            FormsCommand::PreviousStep(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let (answers, unpublished) = drained_answers(input.snapshot, input.operation, context)?;
                let mut next = previous_step::handle_window(payload, input.snapshot, &try_window::config::from_snapshot(context.window_config.as_ref()), &answers, &offered_kinds(input.config))?;
                if let Some(values) = unpublished {
                    next = try_window::persisted(&input.snapshot.definition, &next, &values);
                    transient = Some(try_window::transient::addressed(view, values)?);
                }
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), next)?);
            }
            FormsCommand::NextStep(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let (answers, unpublished) = drained_answers(input.snapshot, input.operation, context)?;
                let mut next = next_step::handle_window(payload, input.snapshot, &try_window::config::from_snapshot(context.window_config.as_ref()), &answers, &offered_kinds(input.config))?;
                if let Some(values) = unpublished {
                    next = try_window::persisted(&input.snapshot.definition, &next, &values);
                    transient = Some(try_window::transient::addressed(view, values)?);
                }
                emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), next)?);
            }
            FormsCommand::Submit(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-try-window-context-required"))?;
                let view = forms_try_view(context.view_state.as_deref().ok_or_else(|| Fault::from("forms-try-window-view-required"))?, &payload.window_id, &payload.window_kind_id)?;
                let work = self.submission.get_or_insert_with(Default::default);
                if work.claim(&format!("{}/{}", input.operation.app_instance_id, input.operation.parent_document_id), &payload.window_id) {
                    let (answers, unpublished) = drained_answers(input.snapshot, input.operation, context)?;
                    let Some((output, mut config)) = work.advance(input.snapshot, &try_window::config::from_snapshot(context.window_config.as_ref()), &answers, &input.operation.canonical_base_revision_hex(), payload.retry == Some(true), &offered_kinds(input.config))? else {
                        return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-submit", preview: br#"{"en":"Checking your response","de":"Ihre Antwort wird geprueft"}"# });
                    };
                    if let Some(work) = self.submission.take() { work.retire(); }
                    emit = output;
                    if emit.has_artifact_mutations() { emit.effects.push(submit::settle_effect(payload)); }
                    if let Some(values) = unpublished {
                        config = try_window::persisted(&input.snapshot.definition, &config, &values);
                        transient = Some(try_window::transient::addressed(view, values)?);
                    }
                    emit.window_config_mutations.extend(try_window::config::addressed(view, &try_window::config::from_snapshot(context.window_config.as_ref()), config)?);
                }
            }
            FormsCommand::ShowResponses(payload) => {
                let context = input.context.ok_or_else(|| Fault::from("forms-results-window-context-required"))?;
                let view = context.view_state.as_deref().ok_or_else(|| Fault::from("forms-results-window-view-required"))?;
                if view.window_id.as_deref() != Some(payload.window_id.as_str()) || payload.window_kind_id != responses::results::WINDOW { return Err(Fault::from("forms-results-window-route-stale")); }
                let labels = forms_play_labels(view);
                let words = responses::results::report_words(labels, view.locale);
                let revision = &input.operation.canonical_base_revision;
                let finished = if let Some((state, mut builder)) = self.report.take() {
                    if builder.advance(&input.snapshot.responses, &words, FORMS_REPORT_STEP) {
                        Some(responses::results::keep(revision, state, &builder.finish(), view.locale))
                    } else {
                        self.report = Some((state, builder));
                        None
                    }
                } else {
                    let state = responses::results::change(input.snapshot, revision, responses::results::transient::from_snapshot(context.window_transient.as_ref()), payload.field.as_deref(), payload.value.as_deref(), payload.id.as_deref(), view.locale);
                    if responses::results::needs_report(input.snapshot, revision, &state, view.locale) {
                        let builder = crate::schema::response::report::ReportBuilder::new(&input.snapshot.definition, responses::results::query_of(&state), &words);
                        self.report = Some((state, builder));
                        None
                    } else {
                        Some(state)
                    }
                };
                let Some(state) = finished else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "forms-response-statistics", preview: br#"{"en":"Calculating statistics","de":"Auswertung wird berechnet"}"# });
                };
                transient = Some(responses::results::transient::addressed(view, state)?);
            }
            FormsCommand::SetActiveExample(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref());
                let mut payload = payload.clone();
                payload.language = payload.language.or_else(|| view.map(|view| view.locale.as_str().to_owned()));
                emit = set_active_example::handle(&payload, &doc, &cfg)?;
            }
            FormsCommand::ShowRows(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| support::forms_fault("forms.window.context-required"))?;
                transient = Some(builder::transient::addressed(view, builder::transient::FormsBuilderWindowTransient::showing(payload.first, payload.count))?);
            }
            FormsCommand::AddQuestion(payload) => emit = add_question::plan(payload, input.snapshot, selected(input.interaction))?,
            FormsCommand::AddStep(payload) => emit = add_step::plan(payload, input.snapshot, selected(input.interaction))?,
            FormsCommand::RemoveBlocks(payload) => emit = remove_blocks::plan(payload, input.snapshot, selected(input.interaction))?,
            FormsCommand::MoveBlocks(payload) => emit = move_blocks::plan(payload, input.snapshot, selected(input.interaction))?,
            FormsCommand::DuplicateBlocks(payload) => emit = duplicate_blocks::plan(payload, input.snapshot, selected(input.interaction))?,
            FormsCommand::DuplicateStep(payload) => emit = duplicate_step::plan(payload, input.snapshot, selected(input.interaction))?,
            _ => emit = input.command.dispatch(&doc, &cfg)?,
        }
        if matches!(input.command, FormsCommand::AddQuestion(_) | FormsCommand::AddStep(_) | FormsCommand::DropQuestionKind(_)) {
            let german = input.context.and_then(|context| context.view_state.as_deref()).is_some_and(|view| view.locale == semio_ui_locale::Locale::De);
            add_question::localize_seeds(&mut emit.artifact_mutations, german);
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
        if let Some(FormsTableImport::Decoding(reader)) = self.table_import.as_mut() { reader.cancel(); }
        if let Some(FormsTableImport::Parsing(reader)) = self.table_import.as_mut() { reader.cancel(); }
        if let Some(FormsTableImport::Merging(merge)) = self.table_import.as_mut() { merge.cancel(); }
        self.table_import = None;
        if let Some(work) = self.backup_export.as_mut() { work.cancel(); }
        if let Some(work) = self.import_run.as_mut() { work.cancel(); }
        self.report = None;
        if let Some(work) = self.submission.take() { work.retire(); }
    }

    fn terminal_is_empty(&self) -> bool {
        self.report.is_none() && self.submission.is_none() && self.response_export.as_ref().is_none_or(|work| work.is_empty()) && self.backup_export.as_ref().is_none_or(export_snapshot::BackupExport::is_empty) && self.import_run.as_ref().is_none_or(import_form::ImportRun::is_empty) && self.table_export.as_ref().is_none_or(TableExport::is_empty) && self.table_import.is_none()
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

/// ⚖️ Whether every retained tool names its publication lanes: one contract per tool, none empty, and `HostOnly` never beside another lane.
const fn publication_contracts_hold(tools: &[&str], contracts: &[ArtifactToolPublicationContract]) -> bool {
    if tools.len() != contracts.len() { return false; }
    let mut at = 0;
    while at < contracts.len() {
        let lanes = contracts[at].lanes;
        if lanes.is_empty() { return false; }
        let mut lane = 0;
        while lane < lanes.len() {
            if matches!(lanes[lane], ArtifactToolPublicationLane::HostOnly) && lanes.len() != 1 { return false; }
            lane += 1;
        }
        at += 1;
    }
    true
}
const _: () = assert!(publication_contracts_hold(FORMS_STANDARD_TOOL_IDS, <FormsBoundedCommandJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS));

impl semio_plugin::ArtifactOwnedToolJobFactory for FormsBoundedCommandJobFactory {
    type Owner = EditorApp<FormsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FORMS_STANDARD_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "setTryValues", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "resetTry", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "previousStep", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "nextStep", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "submit", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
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
        ArtifactToolPublicationContract { tool_id: "setTryValueStep", lanes: &[ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "exportResponses", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "discardResponse", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "exportTable", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importTableRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "openFill", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "openThanksLink", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "showResponses", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "applyImport", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "cancelImport", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "renameBlock", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "renameStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeBlocks", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "moveBlocks", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "duplicateBlocks", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "duplicateStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "showRows", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "selectRange", lanes: &[ArtifactToolPublicationLane::Interaction] },
        ArtifactToolPublicationContract { tool_id: "selectAllBlocks", lanes: &[ArtifactToolPublicationLane::Interaction] },
        ArtifactToolPublicationContract { tool_id: "searchOutline", lanes: &[ArtifactToolPublicationLane::Config] },
    ];
}
//#endregion 🧵️RetainedCommands

/// 📥️ The import command takes a whole picked file, far more than any other command.
pub struct FormsImportCommandJobFactory { keys: Vec<ToolFactoryKey> }

impl FormsImportCommandJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, "importForm")] } }
}

impl semio_framework::ToolJobFactory for FormsImportCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<FormsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<FormsPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "forms.import-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { forms_import_bounded_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FORMS_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for FormsImportCommandJobFactory {
    type Owner = EditorApp<FormsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &["importForm"];
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importForm", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] }];
}

struct FormsImportProofs;
impl FormsImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<FormsPlayApp>,
        owner_file: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.forms.forms@1/*#editor",
        artifact_schema: "forms.form",
        factory: "FormsImportCommandJobFactory",
        factory_type: FormsImportCommandJobFactory,
        contract: forms_import_bounded_contract(),
        tools: ["importForm"]
    }
}

pub struct FormsPagedValueCommandJobFactory { keys: Vec<ToolFactoryKey> }

impl FormsPagedValueCommandJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, "setTryValue"), ToolFactoryKey::new(controller, "patchQuestions"), ToolFactoryKey::new(controller, "openSharedLink"), ToolFactoryKey::new(controller, "patchForm")] } }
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
    const TOOL_IDS: &'static [&'static str] = &["setTryValue", "patchQuestions", "openSharedLink", "patchForm"];
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "setTryValue", lanes: &[ArtifactToolPublicationLane::WindowTransient] }, ArtifactToolPublicationContract { tool_id: "patchQuestions", lanes: &[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id: "openSharedLink", lanes: &[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id: "patchForm", lanes: &[ArtifactToolPublicationLane::Artifact] }];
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
            "showResponses" => forms_bounded_contract(),
            "applyImport" => forms_bounded_contract(),
            "cancelImport" => forms_bounded_contract(),
            "setTryValueStep" => forms_bounded_contract(),
            "exportTable" => forms_bounded_contract(),
            "importTableRequest" => forms_bounded_contract(),
            "openFill" => forms_bounded_contract(),
            "openThanksLink" => forms_bounded_contract(),
            "renameBlock" => forms_bounded_contract(),
            "renameStep" => forms_bounded_contract(),
            "removeBlocks" => forms_bounded_contract(),
            "moveBlocks" => forms_bounded_contract(),
            "duplicateBlocks" => forms_bounded_contract(),
            "duplicateStep" => forms_bounded_contract(),
            "showRows" => forms_bounded_contract(),
            "selectRange" => forms_bounded_contract(),
            "selectAllBlocks" => forms_bounded_contract(),
            "searchOutline" => forms_bounded_contract(),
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
        tools: ["setTryValue", "patchQuestions", "openSharedLink", "patchForm"]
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
    proofs.extend(FormsImportProofs::bounded_first_step_tool_proofs());
    proofs.sort_by_key(|proof| FORMS_RETAINED_TOOL_IDS.iter().position(|id| *id == proof.tool_id()).unwrap());
    proofs
}

