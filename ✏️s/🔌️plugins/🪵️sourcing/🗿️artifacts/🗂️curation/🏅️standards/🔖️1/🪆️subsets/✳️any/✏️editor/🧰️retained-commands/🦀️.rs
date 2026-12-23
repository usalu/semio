//! 🧰️ Retained commands: the tool id catalog, the bounded contract, the retained reducer, the bounded command job factory and the finish emit.

use super::*;

#[path = "🧵️stock-work/🦀️.rs"]
mod stock_work;
pub use stock_work::*;

//#region 🧵️RetainedCommands
/// 🧵️ Every UI-reachable command of this app, all on the retained bounded first-step lane. A command
/// left off this list is unreachable at runtime, not merely untested: `validate_ui_dispatch_classification`
/// rejects any dispatch whose registry classification is not `Migrated`, and `qualified_tool_proof`
/// refuses a typed command that owns no tool proof — so the eight ids that used to sit in a
/// `BATCH_ONLY_PENDING_REWRITE` list (the whole curation vocabulary plus the module filter and both
/// whole-document replacements) could not be invoked from the browser at all.
pub const SOURCING_CURATION_BOUNDED_TOOL_IDS: &[&str] = &[
    "setActiveExample",
    "loadDocumentJson",
    "curationAdd",
    "curationSetCount",
    "curationRemove",
    "dropOnPool",
    "dropOnCurated",
    "setFilterQuery",
    "setFilterModule",
    "setFilterTypology",
    "setFilterMinAvailability",
    "sortTable",
    "setContributions",
    "setGridInstanceDisplay",
];
const SOURCING_CURATION_RETAINED_SCHEMA: &str = "sourcing.curation/v1.tool-command.v1";
pub const SOURCING_CURATION_RETAINED_RAW_BYTES: usize = 8_192;

/// 📏️ The raw-wire ceiling one retained tool id is admitted against. `setContributions` is the ONE
/// retained command whose wire is a host pack, not a gesture — it carries the whole capability
/// closure the receiver's registry `consumes` row names — so it is priced on
/// [`semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES`], never on the gesture envelope.
pub fn sourcing_curation_retained_raw_bytes(tool_id: &str) -> usize {
    if tool_id == "setContributions" {
        semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES
    } else {
        SOURCING_CURATION_RETAINED_RAW_BYTES
    }
}
pub const SOURCING_CURATION_RETAINED_WORK_ITEMS: usize = 1;

/// 📁️ The file commands: they carry a whole file in or out, so they own a factory with a larger envelope than a gesture.
pub const SOURCING_CURATION_FILE_TOOL_IDS: &[&str] = &["exportCurationFile", "openCurationFile", "importCurationFile"];
/// 📏️ The wire ceiling of `importCurationFile`: the file payload, its name and the record framing.
pub const SOURCING_CURATION_IMPORT_RAW_BYTES: usize = crate::editor::sourcing::commands::files::CURATION_FILE_BYTES + 4_096 + 32;
/// 📏️ The output ceiling of one file command: the largest written file.
pub const SOURCING_CURATION_FILE_OUTPUT_BYTES: usize = 8 * 1024 * 1024;

/// 📏️ The raw-wire ceiling one file tool id is admitted against.
pub fn sourcing_curation_file_raw_bytes(tool_id: &str) -> usize {
    if tool_id == "importCurationFile" {
        SOURCING_CURATION_IMPORT_RAW_BYTES
    } else {
        SOURCING_CURATION_RETAINED_RAW_BYTES
    }
}

/// 🧾️ The execution contract of the file tools.
pub fn sourcing_curation_file_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(SOURCING_CURATION_IMPORT_RAW_BYTES, 4_096, 1, SOURCING_CURATION_FILE_OUTPUT_BYTES, 7_500)
}

/// 🧾️ The ONE execution contract every retained sourcing tool is admitted under. Its wire ceiling is
/// the contributions pack, because one of those tools carries a host pack rather than a gesture and a
/// factory declares one contract for every tool it serves, which the proof catalogue must join
/// exactly. Widening the ADMISSION does not widen what a gesture may send: the payload reserves, and
/// the wire factory refuses past, `sourcing_curation_retained_raw_bytes(tool_id)`.
pub fn sourcing_curation_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, 64, 1, 16_384, 7_500)
}

/// ⏳️ The ONE resumable sourcing tool: Restock merges one installed module per step, so it checkpoints, reports progress and can be cancelled.
pub const SOURCING_CURATION_STOCK_TOOL_IDS: &[&str] = STOCK_FROM_CATALOGUE_TOOL_IDS;
pub const SOURCING_CURATION_STOCK_CONTRACT: ToolExecutionContract = stock_from_catalogue_contract();

pub fn sourcing_curation_bounded_extent(command: &SourcingCurationCommand, _snapshot: &CurationSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    let command = command.command_id();
    (SOURCING_CURATION_BOUNDED_TOOL_IDS.contains(&command) || SOURCING_CURATION_FILE_TOOL_IDS.contains(&command)).then_some(1)
}

/// 🧵️ Admits one resumable Restock job: the framework lists it as visible progress, with its Cancel control, from its first checkpoint on.
pub fn sourcing_curation_stock_build_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<SourcingCurationApp>>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if original.command.command_id() != original.tool_id {
        return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "sourcing-curation-command-tool-mismatch").into());
    }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, SourcingCurationCommand::command_id, SOURCING_CURATION_RETAINED_RAW_BYTES, STOCK_FROM_CATALOGUE_WORK_ITEMS, true, |_request| StockFromCatalogueWork::new())
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
pub fn sourcing_curation_retained_reduce(
    command: &SourcingCurationCommand,
    snapshot: &CurationSnapshot,
    config: &SourcingCurationConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<SourcingCurationApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<SourcingMutation, SourcingCurationConfigMutation, NoDraftMutation>, Fault> {
    if !SOURCING_CURATION_BOUNDED_TOOL_IDS.contains(&command.command_id()) && !SOURCING_CURATION_FILE_TOOL_IDS.contains(&command.command_id()) { return Err(Fault::from("sourcing-curation-retained-route-mismatch")); }
    let window = _context.and_then(|context| context.window_config.as_ref());
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window };
    let view = _context.and_then(|context| context.view_state.as_deref());
    let emit = sourcing_curation_dispatch(command, &doc, &cfg, view.map(|view| view.locale))?;
    sourcing_curation_finish_emit(command, emit, window, view)
}

pub struct SourcingCurationBoundedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl SourcingCurationBoundedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: SOURCING_CURATION_BOUNDED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for SourcingCurationBoundedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<SourcingCurationApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<SourcingCurationApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        SOURCING_CURATION_RETAINED_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        sourcing_curation_bounded_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for SourcingCurationBoundedCommandJobFactory {
    type Owner = EditorApp<SourcingCurationApp>;
    const TOOL_IDS: &'static [&'static str] = SOURCING_CURATION_BOUNDED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SOURCING_CURATION_SCHEMA;
    /// 🛤️ The lane each tool publishes on. `HostOnly` is a whole-document replacement carried as an
    /// `Effect::LoadDocument` rather than a store edit (`loadDocumentJson` shares
    /// `setActiveExample`'s `reset_document_effect` path); `Artifact` is the curated-selection
    /// vocabulary, admitted by `sourcing_curation_artifact_preparation_factory`; `Config` is view state.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "loadDocumentJson", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "curationAdd", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "curationSetCount", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "curationRemove", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "dropOnPool", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "dropOnCurated", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setFilterQuery", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setFilterModule", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setFilterTypology", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setFilterMinAvailability", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "sortTable", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setGridInstanceDisplay", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}

pub struct SourcingCurationFileJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl SourcingCurationFileJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: SOURCING_CURATION_FILE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for SourcingCurationFileJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<SourcingCurationApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<SourcingCurationApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        SOURCING_CURATION_RETAINED_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        sourcing_curation_file_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for SourcingCurationFileJobFactory {
    type Owner = EditorApp<SourcingCurationApp>;
    const TOOL_IDS: &'static [&'static str] = SOURCING_CURATION_FILE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SOURCING_CURATION_SCHEMA;
    /// 🛤️ Export and the file picker only answer host effects; an import is curated-selection mutations.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "exportCurationFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "openCurationFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importCurationFile", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}

pub struct SourcingCurationStockJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl SourcingCurationStockJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: SOURCING_CURATION_STOCK_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for SourcingCurationStockJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<SourcingCurationApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<SourcingCurationApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        SOURCING_CURATION_RETAINED_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        SOURCING_CURATION_STOCK_CONTRACT
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: SOURCING_CURATION_RETAINED_RAW_BYTES, checkpoint_resume: true);
}

impl ArtifactOwnedToolJobFactory for SourcingCurationStockJobFactory {
    type Owner = EditorApp<SourcingCurationApp>;
    const TOOL_IDS: &'static [&'static str] = SOURCING_CURATION_STOCK_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SOURCING_CURATION_SCHEMA;
    /// 🛤️ Restock replaces the whole document through an `Effect::LoadDocument`, like `setActiveExample`.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "stockFromCatalogue", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

fn sourcing_grid_window_mutation(command: &SourcingCurationCommand, _config: &grid_config::GridWindowConfig) -> Option<GridWindowConfigMutation> {
    match command {
        SourcingCurationCommand::SetGridInstanceDisplay(payload) if !payload.value.is_empty() => {
            Some(GridWindowConfigMutation::SetInstanceDisplay(grid_config::GridSetInstanceDisplay { instance_display: payload.value.clone() }))
        }
        _ => None,
    }
}

pub fn sourcing_curation_finish_emit(
    command: &SourcingCurationCommand,
    mut emit: Emit<SourcingMutation, SourcingCurationConfigMutation, NoDraftMutation>,
    window: Option<&semio_plugin::WindowConfigSnapshot>,
    view_state: Option<&semio_plugin::ViewModel>,
) -> Result<Emit<SourcingMutation, SourcingCurationConfigMutation, NoDraftMutation>, Fault> {
    let grid_cfg = grid_config::from_snapshot(window);
    if let (Some(view), Some(mutation)) = (view_state, sourcing_grid_window_mutation(command, &grid_cfg)) {
        emit.window_config_mutations.push(grid_config::addressed(view, mutation)?);
    }
    Ok(emit)
}

//#endregion 🧵️RetainedCommands
