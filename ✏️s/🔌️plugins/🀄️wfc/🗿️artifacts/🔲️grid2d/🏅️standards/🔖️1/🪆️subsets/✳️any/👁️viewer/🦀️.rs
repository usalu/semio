//! 👁️ 2D-grid viewer — the read-only counterpart of `✏️editor` for this subset. `Grid2dViewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`, so this surface can never structurally emit
//! an artifact mutation. It must not import anything from the sibling mutation-capable surface
//! (`policyViewerPurityBreaches`).

use crate::viewer::grid2d::modes::view;
use crate::viewer::grid2d::modes::view::windows::preview;
use crate::{Grid2dMutation, Grid2dSnapshot, WFC_GRID2D_DIALECT, WFC_GRID2D_DOCUMENT_SCHEMA};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_plugin::ViewerApp;

//#region 🔖️Command
/// 👁️ The viewer authors no verb of its own; every row here is a HOST-dispatched one it must still
/// declare, or the shell drops it (`refused: undeclared-action` on the navbar picker, and once per
/// pointer sample over the pane). Every route is inert: a viewer emits no mutation by construction,
/// and `ArtifactViewer` has no `build_document_store_initialization_job`, so it cannot admit a
/// whole-document replacement either — switching examples is an editor gesture.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslEnum, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum Grid2dViewCommand {
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    #[dsl(key = "canvas-pointer-down")]
    CanvasPointerDown,
    #[dsl(key = "canvas-pointer-move")]
    #[default]
    CanvasPointerMove,
    #[dsl(key = "canvas-pointer-up")]
    CanvasPointerUp,
    #[dsl(key = "canvas-double-click")]
    CanvasDoubleClick,
    #[dsl(key = "set-camera")]
    SetCamera,
}

impl protocol::OpBinary for Grid2dViewCommand {
    /// 🎯️ Without this the trait default (`["typed-command"]`) empties the expected proof set and
    /// every host dispatch at this read-only surface is refused `interactive-job.missing-factory`.
    const TOOL_JOB_IDS: &'static [&'static str] = GRID2D_VIEW_TOOL_IDS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🏷️ Every manifest action id this viewer is dispatched with, in command row order.
pub const GRID2D_VIEW_TOOL_IDS: &[&str] = &["setActiveExample", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "setCamera"];

pub fn grid2d_view_command_id(command: &Grid2dViewCommand) -> &'static str {
    match command {
        Grid2dViewCommand::SetActiveExample { .. } => "setActiveExample",
        Grid2dViewCommand::CanvasPointerDown => "canvasPointerDown",
        Grid2dViewCommand::CanvasPointerMove => "canvasPointerMove",
        Grid2dViewCommand::CanvasPointerUp => "canvasPointerUp",
        Grid2dViewCommand::CanvasDoubleClick => "canvasDoubleClick",
        Grid2dViewCommand::SetCamera => "setCamera",
    }
}
//#endregion 🔖️Command

//#region 🧵️RetainedCommands
const GRID2D_VIEW_RETAINED_COMMAND_SCHEMA: &str = "s.wfc.grid2d/v1.view-tool-command.v1";
const GRID2D_VIEW_RETAINED_RAW_BYTES: usize = 8_192;

/// 🚦️ Nothing this viewer runs publishes into a store: the example switch rides a host effect and
/// every pointer verb is inert, so every route is `HostOnly`.
const GRID2D_VIEW_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasDoubleClick", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

fn grid2d_view_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GRID2D_VIEW_RETAINED_RAW_BYTES, 64, 1, 262_144, 7_500)
}

/// 📚️ The bundled example a picker row names. Restated rather than imported: this file must not
/// reach into the sibling mutation-capable surface.
fn view_example_document(example_id: &str) -> Option<Grid2dSnapshot> {
    match example_id {
        crate::examples::grid2d::pipes::ID => Some(crate::examples::grid2d::pipes::document()),
        crate::examples::grid2d::terrain::ID => Some(crate::examples::grid2d::terrain::document()),
        _ => None,
    }
}

/// 🔑️ The example id the navbar picker names, under any of the spellings it sends.
fn view_example_id(args: Option<&semio_framework_value::DslValue>) -> String {
    let semio_framework_value::DslValue::Object(entries) = args.unwrap_or(&semio_framework_value::DslValue::Null) else { return String::new() };
    ["exampleId", "id", "value"]
        .iter()
        .find_map(|key| entries.iter().find(|(name, _)| name == key).and_then(|(_, value)| if let semio_framework_value::DslValue::String(text) = value { Some(text.clone()) } else { None }))
        .unwrap_or_default()
}

struct Grid2dViewCommandWork {
    tool_id: &'static str,
    consumed: bool,
}

impl ArtifactCommandWork<ViewerApp<Grid2dViewer>> for Grid2dViewCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn extent(
        &self,
        command: &Grid2dViewCommand,
        _snapshot: &Grid2dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<Grid2dViewer>>>,
    ) -> Option<usize> {
        GRID2D_VIEW_TOOL_IDS.contains(&grid2d_view_command_id(command)).then_some(1)
    }

    /// 🚧️ A picked example is VALIDATED here but not loaded: `ArtifactViewer` declares no
    /// `build_document_store_initialization_job`, so a viewer cannot admit the replacement
    /// envelope an `Effect::LoadDocument` carries. Declaring and accepting the verb is still what
    /// removes the shell's boot-time `undeclared-action` refusal; switching examples is an editor
    /// gesture.
    fn step(&mut self, input: &ArtifactCommandInputs<'_, ViewerApp<Grid2dViewer>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<ViewerApp<Grid2dViewer>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(refused("wfc.grid2d.view.work-repeated"));
        }
        self.consumed = true;
        if grid2d_view_command_id(input.command) != self.tool_id {
            return Err(refused("wfc.grid2d.view.route"));
        }
        if let Grid2dViewCommand::SetActiveExample { example_id } = input.command {
            if !example_id.is_empty() && view_example_document(example_id).is_none() {
                return Err(refused("wfc.grid2d.view.unknown-example").with_param("example", example_id.to_string()));
            }
        }
        Ok(ArtifactCommandWorkStep::Complete(Emit::default()))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub struct Grid2dViewCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Grid2dViewCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GRID2D_VIEW_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }

    fn register(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Grid2dViewer>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Self::new(&controller))
    }
}

impl semio_framework::ToolJobFactory for Grid2dViewCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<Grid2dViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<Grid2dViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        GRID2D_VIEW_RETAINED_COMMAND_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        grid2d_view_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GRID2D_VIEW_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for Grid2dViewCommandJobFactory {
    type Owner = ViewerApp<Grid2dViewer>;
    const TOOL_IDS: &'static [&'static str] = GRID2D_VIEW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID2D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GRID2D_VIEW_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Grid2dViewer;

/// 🚫️ A refusal the shell words by its notice.
fn refused(code: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

impl ArtifactViewer for Grid2dViewer {
    /// 📢️ The localized notices of this viewer's refusals.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            vec![
                ("wfc.grid2d.view.work-repeated", LocalizedLabel::native("This step already ran. Repeat the action.", "Dieser Schritt lief bereits. Die Aktion wiederholen.")),
                ("wfc.grid2d.view.route", LocalizedLabel::native("This step belongs to another action. Repeat the action.", "Dieser Schritt gehört zu einer anderen Aktion. Die Aktion wiederholen.")),
                ("wfc.grid2d.view.unknown-example", LocalizedLabel::native("There is no example named {example}.", "Es gibt kein Beispiel namens {example}.")),
                ("wfc.grid2d.view.unknown-action", LocalizedLabel::native("This viewer has no action named {action}.", "Dieser Betrachter hat keine Aktion namens {action}.")),
            ]
        });
        &*NOTICES
    }

    type Snapshot = Grid2dSnapshot;
    type Mutation = Grid2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Grid2dViewCommand;

    const DIALECT: Dialect = WFC_GRID2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID2D_DOCUMENT_SCHEMA;

    /// 🗃️♻️ The same owned-store declaration the editor carries: the instance close ladder walks one
    /// store lane per stage and faults the whole close with `interactive-job.close-owned-disposer-missing`
    /// (or, one layer down, `artifact store has no owner-supplied bounded disposer`) the moment a lane
    /// answers `None`. A viewer never edits these stores, but it still owns and must release them.


    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 👁️ The viewer boots the subset's own committed default example, so editor and viewer share
    /// one scene instead of the viewer falling back to a hardcoded empty grid.
    fn reference_birth()->Option<fn()->Result<Grid2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::grid2d::pipes::document())
    })}

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        Grid2dViewCommandJobFactory::register(registry)
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<Grid2dViewer>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.wfc.grid2d@1/*#viewer",
        artifact_schema: "s.wfc.grid2d",
        factory: "Grid2dViewCommandJobFactory",
        factory_type: Grid2dViewCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 64, 1, 262_144, 7_500),
        tools: ["setActiveExample", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "setCamera"]
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GRID2D_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = grid2d_view_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC grid 2D view command does not match its exact registered tool").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, grid2d_view_command_id, GRID2D_VIEW_RETAINED_RAW_BYTES, 1, false, |request| Grid2dViewCommandWork { tool_id, consumed: false })
    }

    fn command_id(command: &Self::Command) -> &'static str {
        grid2d_view_command_id(command)
    }

    /// 👁️ The canvas host dispatches pointer and camera verbs at any `Canvas2d` surface, read-only
    /// or not, and the shell's navbar picker dispatches `setActiveExample`. Anything else is refused
    /// rather than silently swallowed, so a real typo still surfaces.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        Ok(match action {
            "setActiveExample" => Grid2dViewCommand::SetActiveExample { example_id: view_example_id(args) },
            "canvasPointerDown" => Grid2dViewCommand::CanvasPointerDown,
            "canvasPointerMove" => Grid2dViewCommand::CanvasPointerMove,
            "canvasPointerUp" => Grid2dViewCommand::CanvasPointerUp,
            "canvasDoubleClick" => Grid2dViewCommand::CanvasDoubleClick,
            "setCamera" => Grid2dViewCommand::SetCamera,
            other => return Err(refused("wfc.grid2d.view.unknown-action").with_param("action", other.to_string())),
        })
    }

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            preview::BODY_KEY => preview::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_grid2d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(WFC_GRID2D_DIALECT)
        .document(["semio", "wfc", "grid2d"])
        .icon_id("puzzle")
        .mode_def(view::definition())
        .default_mode_id(view::GRID2D_VIEW_MODE_ID)
        .window_kind_def(preview::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems
pub mod artifact_items {
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
pub use crate::standards::v1::subsets::any::schema::snapshot::WFC_GRID2D_DOCUMENT_SCHEMA;

//#region 🔖️Dialect
/// 🪪️ The one `Dialect` coordinate every surface (`✏️editor`, `👁️viewer`) of the `✳️any` subset binds
/// `ArtifactEditor::DIALECT`/`ArtifactViewer::DIALECT` to. Lives at the ARTIFACT root (never under
/// `editor`/`viewer`) so a viewer file reads it without importing through the mutation-capable
/// sibling — `policyViewerPurityBreaches` is watching. NOT `artifact_kind()`'s OS-level
/// `"2d.wfcgrid2d"` id, which is a different, unrelated namespace.
pub const WFC_GRID2D_DIALECT: Dialect = Dialect { artifact_kind: WFC_GRID2D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::Grid2dViewer>>(super::create_grid2d_viewer).await;
    }
}
