//! 📕️ Xlsx editor (ecma-376/🌉️transitional) — the first authored `ArtifactEditor` surface for
//! `s.stdio.xlsx@ecma-376/transitional`. Transitional reuses `🧱️base`'s own `XlsxSnapshot` verbatim
//! (same Rust type, same `s.stdio.xlsx` schema id). Its shared canonical editor renders windowed
//! worksheet grids and inserts cells into explicitly addressed vacancies.

use crate::standards::v_ecma_376::subsets::transitional::io;
use crate::editor::xlsx::standards::v_ecma_376::subsets::transitional::modes::edit;
use crate::editor::xlsx::standards::v_ecma_376::subsets::transitional::modes::edit::windows::main;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_editor_labels;
use semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows as worksheet_windows;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::activity;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::edit_rules;
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::xlsx_cell_address, set_cell};
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::STDIO_XLSX_DOCUMENT_SCHEMA;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{admit_xlsx_document_store_owners, xlsx_document_store_owners_demand};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};

//#region 🔖️Dialect
/// 🪪️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1: the canonical surface-id
/// coordinate for this subset — `s.stdio.xlsx@ecma-376/transitional`. The sibling schema facet
/// (owned by the live peer ticket 26/08/16/FULL-STDIO-ARTIFACT-STANDARDS-CODECS-INFERENCES-AND-
/// MUTATIONS) already exports an identical `pub const DIALECT` at `🧬️schema/🦀️component.rs`, but
/// this ticket's own scope excludes importing across that boundary — restated here directly from
/// this ticket's own contract, matching `🧱️base`/`🔒️strict`'s sibling surfaces' identical restating.
pub const XLSX_TRANSITIONAL_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId("transitional") };
//#endregion 🔖️Dialect

//#region 🔖️TableProjection
//#endregion 🔖️TableProjection

pub use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditorCommand as XlsxTransitionalEditorCommand;

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct XlsxTransitionalEditor;

impl ArtifactEditor for XlsxTransitionalEditor {
    fn document_query(snapshot: &Self::Snapshot, revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::draft_preview_query(snapshot, revision, capability, payload, output, admit)
    }
    type Snapshot = XlsxSnapshot;
    type Mutation = XlsxMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<XlsxTransitionalEditorCommand>;

    const DIALECT: Dialect = XLSX_TRANSITIONAL_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_XLSX_DOCUMENT_SCHEMA;

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        edit_rules::xlsx_edit_fault_notices()
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        xlsx_document_store_owners_demand()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(admit_xlsx_document_store_owners(grant))
    }

    /// 📂️ Opening a natural file or a document pack is the whole-document LOAD (genesis path), never a history mutation.
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    const SINGLE_TURN_NATURAL_DECODE: bool = true;

    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::controlled::XLSX_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES;

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::controlled::build_xlsx_natural_decode(bytes, contract, io::natural_conformance)
    }

    fn admit_natural_file_decode_owner(
        bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract,
        owner: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, context: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::controlled::admit_xlsx_natural_decode(bytes, contract, io::natural_conformance, owner, context)
    }

    fn admit_paged_natural_file_decode_owner(
        source: &mut Option<semio_plugin::NaturalFilePagedSource>, contract: semio_plugin::ToolExecutionContract,
        owner: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, context: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::controlled::admit_xlsx_paged_natural_decode(source, contract, io::natural_conformance, owner, context)
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec {
            format_kind: "s.stdio.xlsx@ecma-376",
            extension: ".xlsx",
            media_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            binary: true,
        })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        io::encode_xlsx(snapshot)
            .map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        io::decode_xlsx(bytes)
            .map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs",
        controller: "s.stdio.xlsx@ecma-376/transitional#editor",
        artifact_schema: "stdio.xlsx",
        preparation: "stdio-xlsx-transitional-snapshot-edit",
        bounded_native: true,
        native: {
            factory_name: "WorksheetPinFactory",
            factory_type: semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::WorksheetPinFactory<semio_plugin::EditorApp<Self>>,
            contract: semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::contract(),
            build: semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::build,
            tools: ["set-worksheet-pin"]
        },
        native: {
            factory_name: "CellNavigationFactory",
            factory_type: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::CellNavigationFactory<semio_plugin::EditorApp<Self>>,
            contract: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::contract(),
            build: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::build,
            tools: ["find-cells", "go-to-cell"]
        }
    }

    fn command_id(command: &Self::Command) -> &'static str {
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_id(command, XlsxTransitionalEditorCommand::action_id)
    }

    fn agent_target_revision(_action: &str, args: &semio_framework_value::DslValue, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_agent_target_revision(doc.snapshot, args)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_from_action(action, args, |action, args| match action {
            semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::ACTION => semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::parse(args).map(|pin| XlsxTransitionalEditorCommand::SetWorksheetPin { relationship_id: pin.relationship_id }),
            semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::ACTION => semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::parse(args),
            semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::GOTO_ACTION => semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::parse_goto(args),
            "set-cell" | "set-array-formula" | "create-array-formula" => semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_cell_command_from_action(action, args),
            "add-worksheet" | "rename-worksheet" | "move-worksheet" | "remove-worksheet" | "freeze-top-row" | "unfreeze-panes" => semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::workbook_commands::from_action(action, args),
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.xlsx.transitional.unhandled-action"), format!("unknown xlsx editor action '{other}'"))),
        })
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::media_type())
    }

    fn clipboard_accepts() -> Vec<semio_plugin::MediaType> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::accepts()
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::copy_active(doc.snapshot, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(cfg), interaction, "s.stdio.xlsx@ecma-376/transitional#editor")
    }

    fn cut_operations(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Self::Mutation> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::cut_active(doc.snapshot, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(cfg), interaction, "stdio.xlsx.transitional")
    }

    fn paste_placement(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>, placement: semio_plugin::kernel::PastePlacement) -> Result<semio_plugin::kernel::PastePlacement, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::placement_active(doc.snapshot, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(cfg), interaction, placement)
    }

    fn paste_operations(doc: &ArtifactView<'_, Self::Snapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Self::Mutation>, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::paste(doc.snapshot, fragment, placement, "stdio.xlsx.transitional", None)
    }

    fn paste_emit_into(
        doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>,
        fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement,
    ) -> Result<semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::paste_active(doc.snapshot, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(_cfg), interaction, fragment, placement, "stdio.xlsx.transitional").map(semio_plugin::Emit::mutations)
    }

    fn reference_birth() -> Option<fn() -> Result<XlsxSnapshot, Fault>> {
        Some(|| {
            use semio_plugin::ArtifactBuilder;
            use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::new_xlsx_editor_workbook;
            io::XlsxTransitionalBuilderConstruction::new(new_xlsx_editor_workbook())
                .build()
                .map_err(|error| semio_plugin::reference_birth_fault("valid authored transitional XLSX initial owner", format_args!("{error:?}")))
        })
    }

    /// ✏️ Resolves the rendered worksheet/row/column identity and optimistic revision, then emits
    /// one `XlsxMutation::SetCell`. Stale addresses and revisions return a fault without mutation.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let emit = match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) => xlsx_set_cell_emit(doc.snapshot, command, None)?,
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot)?,
        };
        if emit.artifact_mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::InsertSheet(_))) {
            <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::finalize_edit_emission(emit, doc.snapshot, doc.operation()?)
        } else {
            Ok(emit)
        }
    }

    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope { activity::progress_scope() }

    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_plugin::kernel::UiDirtyScope> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::worksheet_interaction_scope(verb, domains)
    }

    fn window_engagements_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel, _transient: &semio_plugin::TransientView<'_, Self::Transient>, interaction: &semio_plugin::app::InteractionView<'_>) -> std::collections::HashMap<String, semio_plugin::WindowEngagement> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::engagements(doc.snapshot, cfg, view, interaction, "s.stdio.xlsx@ecma-376/transitional#editor")
    }

    fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::measures(doc.snapshot, cfg, view, "s.stdio.xlsx@ecma-376/transitional#editor")
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::WorksheetPinOwner>()
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(doc.snapshot).map_err(|_| semio_framework_value::ValueError::invariant("xlsx worksheet index failed"))?;
        Ok(worksheet_windows::sheet_topology(&worksheets))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered = match body_key {
            worksheet_windows::NAVIGATOR_BODY_KEY => worksheet_windows::render_editor_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, worksheet_windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/transitional#editor", xlsx_editor_labels(view_state.locale).sheets.as_str(), view_state.locale, semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc).ok()).map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::BODY_KEY => (|| { let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(doc.snapshot).map_err(|error| semio_plugin::PluginAssemblyError::new("xlsx.projection", error.to_string()))?; let selected = semio_s_artifact_stdio_xlsx_base::worksheet_pin::displayed_index(doc.snapshot, &worksheets, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(cfg), interaction); let revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::render_indexed(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::BODY_KEY), "s.stdio.xlsx@ecma-376/transitional#editor", revision, &worksheets, selected, Some(interaction)).map(semio_plugin::built_to_component_tree) })(),
            _ => Self::render(body_key, doc, cfg, view_state),
        };
        rendered.map(Some).map_err(Into::into)
    }


    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            worksheet_windows::NAVIGATOR_BODY_KEY => worksheet_windows::render_editor_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, worksheet_windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/transitional#editor", xlsx_editor_labels(view_state.locale).sheets.as_str(), view_state.locale, semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc).ok()).map(semio_plugin::built_to_component_tree),
            activity::BODY_KEY => activity::render(doc.operations(), "s.stdio.xlsx@ecma-376/transitional#editor", view_state.locale),
            main::BODY_KEY => {
                let publication_revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                main::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY), publication_revision).map(semio_plugin::built_to_component_tree)
            }
            semio_s_artifact_stdio_contract::editing::ARTIFACT_TREE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.xlsx@ecma-376/transitional#editor").map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.xlsx@ecma-376/transitional#editor",
                &semio_plugin::TreeWindows::for_body(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY => {
                let rendered = match semio_plugin::WindowResourceRequests::scene(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY) {
                    Some(requests) => semio_s_artifact_stdio_contract::editing::render_snapshot_source_with_resources(doc, view_state.locale, &requests),
                    None => semio_s_artifact_stdio_contract::editing::render_snapshot_source(doc, view_state.locale),
                };
                rendered.map(semio_plugin::built_to_component_tree)
            },
            _ => semio_plugin::built_text_to_component_tree(semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_editor_labels(view_state.locale).unknown_body.fill(&[("body", body_key)])),
        }
    }
}

fn xlsx_set_cell_emit(snapshot: &XlsxSnapshot, command: &XlsxTransitionalEditorCommand, locale: Option<semio_ui_locale::Locale>) -> Result<Emit<XlsxMutation>, Fault> {
    semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_set_cell_command_emit(snapshot, command, locale, "stdio.xlsx.transitional")
}

impl semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor for XlsxTransitionalEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&semio_s_artifact_stdio_contract::editing::SnapshotEditEvent> {
        match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => Some(event),
            _ => None,
        }
    }

    fn snapshot_edit_rules() -> &'static semio_s_artifact_stdio_contract::editing::EditRules {
        &edit_rules::EDIT_RULES
    }

    fn finalize_edit_emission(emit: semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, snapshot: &Self::Snapshot, operation: &semio_plugin::AppOperationContext) -> Result<semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::edit_rules::finalize_sheet_identities(emit, snapshot, operation)
    }

    fn snapshot_edit_special(event: &semio_s_artifact_stdio_contract::editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::special(event, snapshot).map_err(semio_s_artifact_stdio_contract::editing::snapshot_edit_fault)
    }
}

semio_s_artifact_stdio_contract::bounded_native_editing_editor! {
    editor: XlsxTransitionalEditor,
    tools: ["set-cell", "set-array-formula", "create-array-formula", "rename-worksheet", "move-worksheet", "remove-worksheet"],
    payload_schema: "semio.stdio.xlsx-transitional-cell-edit-command.v2",
    reduce: |command, snapshot| {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) = command else {
            return Err(Fault::from("stdio-xlsx-transitional-native-edit-command-mismatch"));
        };
        xlsx_set_cell_emit(snapshot, command, None)
    },
    encoded_size: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_native_edit_encoded_size,
    work_items: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_native_edit_work_items,
    artifact_interaction_tools: ["add-worksheet"],
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_xlsx_transitional_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(XLSX_TRANSITIONAL_DIALECT)
        .document(["stdio", "xlsx", "transitional"])
        .icon_id("table")
        .mode_def(edit::definition())
        .default_mode_id(edit::XLSX_TRANSITIONAL_EDIT_MODE_ID)
        .window_kind_def(semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::definition(main::definition()))
        .window_kind_def(worksheet_windows::navigator_definition())
        .window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_details_window_definition()).window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_source_window_definition())
        .panel_tab_def(activity::panel())
        .panel_slot(activity::BODY_KEY, activity::SLOT)
        .default_layout(worksheet_windows::layout(&[semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID]));
    let builder = semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::install(semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::workbook_commands::with_commands(builder));
    let mut definition = semio_s_artifact_stdio_contract::editing::snapshot_edit_commands_with(builder).build_definition();
    semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::find::view::install_shortcut(&mut definition, main::WINDOW_KIND_ID);
    semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::install_interaction(&mut definition, main::WINDOW_KIND_ID);
    worksheet_windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, worksheet_windows::NAVIGATOR_KIND_ID);
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️media-in/🦀️.rs"]
mod media_in_tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_xlsx_transitional_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::XlsxTransitionalEditor>(&definition, &(<super::XlsxTransitionalEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
