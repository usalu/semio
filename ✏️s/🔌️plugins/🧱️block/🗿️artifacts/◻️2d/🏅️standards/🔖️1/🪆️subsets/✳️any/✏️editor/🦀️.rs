//! 🩻️ Block 2D play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the board window
//! in `🎭️modes/✏️edit/🪟️windows/📋️board`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`,
//! view state in `🦀️config.rs`, document-side compute in `crate::standards::v1::subsets::any::schema`, and this
//! app's own typed media I/O surface + plugin registration (below — constitutional: general, an
//! artifact must never depend on an app, so both live here rather than under `🗿️artifacts`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_s_artifact_block_2d_model::{artifact_kind, Block2dSnapshot, BLOCK_2D_SCHEMA};
use crate::commands::patch_node_kind;
use crate::commands::{add_compatibility_rule, remove_compatibility_rule};
use crate::commands::{add_handle, remove_handle};
use crate::commands::{add_handle_kind, remove_handle_kind};
use crate::commands::{edit, set_active_example};
use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::modes::edit as edit_mode;
use crate::modes::edit::windows::board;
use crate::panels::{document as document_panel, inspection as inspection_panel};
use crate::terminology::block2d_labels;
use semio_framework::{DomainTopology, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, InteractiveJobClassification, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError, TopologyNode};
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use crate::commands::{export_snapshot, import_snapshot, open_import_snapshot};
use semio_s_plugin_block_exchange::Publication;
use semio_plugin::AppIo;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactPresentation;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaPortDirection;
use semio_plugin::MediaPortSpec;
use semio_plugin::MediaType;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::PortMultiplicity;
use std::collections::BTreeMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
pub const BLOCK2D_PLAY_APP_ID: &str = "block2d-play";
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the framework-owned hover/selection
/// domain over this app's rim-handle templates ("handle" granularity, the default) and handle-kind
/// catalog ("handleKind" granularity) — replaces the deleted `Block2dConfig.selected_ids`.
pub const BLOCK2D_INTERACTION_HANDLE: &str = "handle";
pub const BLOCK2D_GRANULARITY_HANDLE: &str = "handle";
pub const BLOCK2D_GRANULARITY_HANDLE_KIND: &str = "handleKind";
/// 🗂️ The `s/plugin/puzzle` 2d catalog artifact kind block2d's `"catalog:out"` port produces — see
/// `block2d_io` and `Block2dPlayApp::export_media`.
use semio_s_plugin_block_catalog::ARTIFACT_ID;

/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`📌️panels/*`, `🎮️commands/*`)? builds its `on_change`/item actions with.
pub fn block2d_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(BLOCK2D_PLAY_APP_ID).action(action, args)
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref())
        .map(semio_plugin::UiValue::Text)
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new()
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder
            .push(value)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new()
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder
            .push(key.to_owned(), value)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

/// 🔤️ Admits one dynamic string into the fixed-capacity UI text owner (control values, icons,
/// commit conventions) — the `UiValue`-free twin of [`ui_value_text`].
pub fn ui_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value.as_ref()).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block2d text admission failed"))
}

/// 🏷️ Admits one dynamic string into the fixed-capacity UI label owner — every panel/window label in
/// this subset goes through here rather than the renderer's unbounded `Label`.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref().to_string()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block2d label admission failed"))
}

//#endregion 🔖️Constants

//#region 🔖️Io
/// 🔌️ `Block2dPlayApp`'s typed media I/O surface (`AppDefinition.io`) — the implicit document ports
/// (`Kit×Type`, matching the `"2d.block"` artifact kind) plus a `"catalog:out"` port giving
/// `puzzle2d_manifest_fragment` a real caller (see `export_media` above).
pub fn block2d_io() -> AppIo {
    let io = ::semio_framework_async::poll::resolve_ready(AppIo::from_artifact(BLOCK_2D_SCHEMA, MediaType { class: MediaClass::Kit, form: MediaForm::Type }, ArtifactPresentation { id: "2d.block".into(), name: "Node Kind".into(), dimension: "2d".into(), component_kind: "block2d".into() }));
    ::semio_framework_async::poll::resolve_ready(io.with_ports(vec![MediaPortSpec {
        id: "catalog:out".into(),
        label: LocalizedLabel::native("Kit Catalog", "Kit-Katalog"),
        direction: MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some("kit.catalog".into()),
        required: false,
        multiplicity: PortMultiplicity::Many,
    }]))
}
//#endregion 🔖️Io

//#region 🔌️Registration
// 🗂️ `Block2dSnapshot`'s pack↔dsl codec, `block2d`'s artifact schema/inference descriptors, its
// composer table and its pilot-language grammars now register declaratively via
// `crate::artifact()` (ticket 26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME,
// `descriptor-prep`; previously `declaration()`, ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE
// M1/W1d), consumed by `.declare_artifact(crate::artifact())` in the plugin root
// (`🧱️block/🦀️.rs`) — replacing this app's former side-effecting `register()`. Nothing
// app-scope-only remains here: `Block2dPlayApp::app_schema()` now returns
// `crate::editor::block2d::config::schema::app_schema_descriptor()` directly (ticket W1c), so the
// plugin root's `.setup()` escape hatch is gone entirely.
//#endregion 🔌️Registration

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `Block2dPlayApp::Command` — the SOLE dispatch surface for block2d's own behavior, covering
    /// every action `create_block2d_app` declares. Row order is the binary variant ordinal: appending
    /// is safe, reordering is a wire-format break. Every id/key pair here is IDENTICAL (the pre-migration
    /// `#[dsl(key)]` already used the camelCase action id, not kebab-case) — preserved verbatim, not
    /// "fixed" to kebab, so the wire format stays byte-identical.
    pub enum Block2dCommand for Block2dSnapshot, Block2dMutation, Block2dConfig, Block2dConfigMutation {
        "patchNodeKind" as "patchNodeKind" => patch_node_kind::PatchNodeKind,
        "addHandleKind" as "addHandleKind" => add_handle_kind::AddHandleKind,
        "removeHandleKind" as "removeHandleKind" => remove_handle_kind::RemoveHandleKind,
        "addHandle" as "addHandle" => add_handle::AddHandle,
        "removeHandle" as "removeHandle" => remove_handle::RemoveHandle,
        "addCompatibilityRule" as "addCompatibilityRule" => add_compatibility_rule::AddCompatibilityRule,
        "removeCompatibilityRule" as "removeCompatibilityRule" => remove_compatibility_rule::RemoveCompatibilityRule,
        "setActiveExample" as "setActiveExample" => set_active_example::SetActiveExample,
        "edit" as "edit" => edit::Edit,
        "exportSnapshot" as "exportSnapshot" => export_snapshot::ExportSnapshot,
        "openImportSnapshot" as "openImportSnapshot" => open_import_snapshot::OpenImportSnapshot,
        "importSnapshot" as "importSnapshot" => import_snapshot::ImportSnapshot,
    }
}
//#endregion 🔖️Commands

//#region 🧵️RetainedCommands
/// 🧵️ Every `Block2dCommand` row, without exception — block2d declares no host-only/config-only verb,
/// so the retained route table and `create_block2d_app`'s `Migrated` classification list are the same
/// nine ids (pinned by `retained_route_dispositions_are_exact_and_exhaustive`).
const BLOCK2D_RETAINED_TOOL_IDS: &[&str] = &["patchNodeKind", "addHandleKind", "removeHandleKind", "addHandle", "removeHandle", "addCompatibilityRule", "removeCompatibilityRule", "setActiveExample", "edit", "exportSnapshot", "openImportSnapshot", "importSnapshot"];
const BLOCK2D_RETAINED_PAYLOAD_SCHEMA: &str = "block.2d.tool-command.v1";
const BLOCK2D_RETAINED_RAW_BYTES: usize = 65_536;
const BLOCK2D_RETAINED_WORK_ITEMS: usize = 4_096;
/// 🛣️ Publication lanes per route — every block2d handler emits `Emit::mutations(..)`/`Emit::default()`
/// over `Block2dMutation` only (`🎮️commands/*/🦀️.rs`), never a `Block2dConfigMutation`, so every route
/// publishes into the artifact lane and nothing else.
const BLOCK2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "patchNodeKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addHandleKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeHandleKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addHandle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeHandle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addCompatibilityRule", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeCompatibilityRule", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "edit", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "openImportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importSnapshot", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

fn block2d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1)
}

fn block2d_retained_extent(command: &Block2dCommand, snapshot: &Block2dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !BLOCK2D_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let collections = [snapshot.handle_kinds.len(), snapshot.handles.len(), snapshot.compatibility.len(), snapshot.attributes.len(), snapshot.authors.len()];
    let items = collections.into_iter().try_fold(1usize, |total, count| total.checked_add(count))?;
    (items <= BLOCK2D_RETAINED_WORK_ITEMS).then_some(1)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
fn block2d_retained_reduce(
    command: &Block2dCommand,
    snapshot: &Block2dSnapshot,
    config: &Block2dConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block2dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Block2dMutation, Block2dConfigMutation, NoDraftMutation>, Fault> {
    command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })
}

/// 📁️ The file commands: the export needs the view's locale for its notice and may stream, the import needs it for a refusal.
struct Block2dFileWork {
    tool_id: &'static str,
    consumed: bool,
}

impl Block2dFileWork {
    fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Block2dPlayApp>> for Block2dFileWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Block2dCommand, _snapshot: &Block2dSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block2dPlayApp>>>) -> Option<usize> {
        (command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block2dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("block2d-file-work-repeated"));
            }
            self.consumed = true;
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
            Ok(match input.command {
                Block2dCommand::ExportSnapshot(payload) => match export_snapshot::export_publication(input.snapshot, &payload.format, locale)? {
                    Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
                    Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                    Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
                },
                Block2dCommand::OpenImportSnapshot(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::open_effect(open_import_snapshot::BLOCK2D_IMPORT_REQUEST, &open_import_snapshot::BLOCK2D_IMPORT_EXTENSIONS))),
                Block2dCommand::ImportSnapshot(payload) => ArtifactCommandWorkStep::Complete(import_snapshot::import_answer(payload, input.snapshot, locale)?),
                _ => return Err(Fault::from("block2d-file-route-mismatch")),
            })
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

struct Block2dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Block2dRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BLOCK2D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Block2dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK2D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { block2d_retained_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Block2dRetainedCommandJobFactory {
    type Owner = EditorApp<Block2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = BLOCK2D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_2D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BLOCK2D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 📬️StorePreparation
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Block2dStorePreparationFactory;

struct Block2dStorePreparation {
    owners: store::OneItemOwners<Block2dSnapshot, Block2dMutation>,
    checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Block2dSnapshot, Block2dMutation> for Block2dStorePreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<Block2dMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<Block2dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &Block2dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("Block2d Store preparation rejected its lane".into());
        }
        Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES))
    }

    fn begin_demand(&self, _mutation: &Block2dMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<Block2dStorePreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &Block2dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block2dSnapshot, Block2dMutation, Block2dMutation>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Block2d preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block2dSnapshot, Block2dMutation, Block2dMutation>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block2dSnapshot, Block2dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block2dSnapshot, Block2dMutation, Block2dMutation>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };
        let item_count = request
            .base
            .get()
            .handle_kinds
            .len()
            .saturating_add(request.base.get().handles.len())
            .saturating_add(request.base.get().compatibility.len())
            .saturating_add(request.base.get().attributes.len())
            .saturating_add(request.base.get().authors.len());
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
            || item_count > BLOCK2D_RETAINED_WORK_ITEMS
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(Block2dStorePreparation {
            owners: store::OneItemOwners::from_request(request),

            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl Block2dStorePreparation {
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        use protocol::ColdMutation as _;
        let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block2d preparation lost its exact base root"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block2d preparation lost its mutation owner"))?;
        let inverse = mutation.inverse(base.get())?;
        let post = protocol::apply_diff_cold(mutation.diff(base.get()).diff(), base.get()).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation could not apply its original mutation"))?;
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block2d preparation lost its Store authority"))?;
        let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block2d preparation lost its mutation owner"))?;
        let edit = authority.next_edit(forward, inverse);
        let prepared = match authority.prepare_one_item(edit, std::sync::Arc::new(post)) {
            Ok(prepared) => prepared,
            Err((error, edit, post)) => {
                *self.owners.refused = Some((edit, post));
                return Err(error);
            }
        };
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: 1, digest: prepared.edit_digest() };
        *self.owners.prepared = Some(prepared);
        Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: 0, ..Default::default() }))
    }
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block2dSnapshot, Block2dMutation> for Block2dStorePreparation {
    fn advance(&mut self, _body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        if self.owners.refused.is_some() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation retains its original semantic refusal").into());
        }
        if self.owners.prepared.is_some() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, Default::default()));
        }
        if !receiving.prepare_work(1)? {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work = 1;
        let outcome = self.advance_owned();
        receiving.commit_work(u128::from(self.last_work))?;
        outcome.map_err(Into::into)
    }

    fn last_turn_work(&self) -> u64 { self.last_work }
    fn has_pending_receiving_recovery(&self) -> bool { false }
    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn finish_receiving_recovery(&mut self, _body: usize, _control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block2d preparation has no pending receiving recovery").into()), work: 0 }
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block2dSnapshot, Block2dMutation>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block2dSnapshot, Block2dMutation>> { self.owners.prepared.take() }
    fn cancel(&mut self) { self.cancelled = true; }
    fn begin_close(&mut self) { self.owners.begin_close(); }
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.close_step(effect) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
//#endregion 📬️StorePreparation

//#region 🔖️Block2dPlayApp
/// 🧪️ B1: unit struct — the former `selected_ids` `RefCell` field now lives in
/// `crate::editor::block2d::config::Block2dConfig`, written through `Block2dConfigMutation`s.
#[derive(Default)]
pub struct Block2dPlayApp;

impl ArtifactEditor for Block2dPlayApp {
    type Snapshot = Block2dSnapshot;
    type Mutation = Block2dMutation;
    type Config = Block2dConfig;
    type ConfigMutation = Block2dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::presence::Block2dPresence;
    type PresenceMutation = crate::presence::Block2dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Block2dCommand;

    const DIALECT: Dialect = semio_s_artifact_block_2d_model::BLOCK2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_2D_SCHEMA;

    /// 🗃️ The exact retirement catalog every retained publication folds against — without it the first
    /// durable gesture (the boot `setActiveExample` swap) faults with `batched fold lacks exact snapshot
    /// or mutation retirement authority`, which the host only ever reports afterwards as a sticky
    /// `plugin.internal.prior-outcome` on the live-cleanup pump.
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(
            semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |value| value == &Self::Presence::default())
                .expect("default Block2d presence is the exact empty terminal"),
        ))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Block2dStorePreparationFactory))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Block2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.block.block2d@1/*#editor",
        artifact_schema: "block.2d",
        factory: "Block2dRetainedCommandJobFactory",
        factory_type: Block2dRetainedCommandJobFactory,
        contract: ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1),
        tools: ["patchNodeKind", "addHandleKind", "removeHandleKind", "addHandle", "removeHandle", "addCompatibilityRule", "removeCompatibilityRule", "setActiveExample", "edit", "exportSnapshot", "openImportSnapshot", "importSnapshot"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Block2dRetainedCommandJobFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !BLOCK2D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || block2d_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "block2d-retained-command-tool-mismatch").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block2dCommand::command_id, if tool_id == "importSnapshot" { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { BLOCK2D_RETAINED_RAW_BYTES }, BLOCK2D_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match tool_id {
            "exportSnapshot" | "openImportSnapshot" | "importSnapshot" => Box::new(Block2dFileWork::new(tool_id)),
            _ => Box::new(BoundedArtifactCommandWork::new(tool_id, block2d_retained_reduce, block2d_retained_extent)),
        } })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::config::schema::app_schema_descriptor())
    }

    /// 📄️ Boots on the bundled `hexagonal-cut-concrete-forest-left` example document (the same DSL
    /// `setActiveExample` parses), so every window renders real content instead of the all-`Default`
    /// empty node kind — see `crate::standards::v1::subsets::any::io::text::snapshot::default_block2d_snapshot`.
    fn reference_birth()->Option<fn()->Result<Block2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_2d_io::text::snapshot::default_block2d_snapshot())
    })}

    fn io() -> Option<AppIo> {
        Some(block2d_io())
    }

    fn command_id(command: &Block2dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Block2dCommand` — React/wgpu still speak the stringly
    /// `{action,args}` wire; this is the typed-command bridge until those call sites send `OpBinary`
    /// bytes directly.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let str_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        match action {
            "patchNodeKind" => Ok(Block2dCommand::PatchNodeKind(patch_node_kind::PatchNodeKind { field: str_field("field").unwrap_or_default(), value: str_field("value").unwrap_or_default() })),
            "addHandleKind" => Ok(Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})),
            "removeHandleKind" => Ok(Block2dCommand::RemoveHandleKind(remove_handle_kind::RemoveHandleKind { id: str_field("id").unwrap_or_default() })),
            "addHandle" => Ok(Block2dCommand::AddHandle(add_handle::AddHandle {})),
            "removeHandle" => Ok(Block2dCommand::RemoveHandle(remove_handle::RemoveHandle { id: str_field("id").unwrap_or_default() })),
            "addCompatibilityRule" => Ok(Block2dCommand::AddCompatibilityRule(add_compatibility_rule::AddCompatibilityRule { source: str_field("source").unwrap_or_default(), target: str_field("target").unwrap_or_default() })),
            "removeCompatibilityRule" => Ok(Block2dCommand::RemoveCompatibilityRule(remove_compatibility_rule::RemoveCompatibilityRule { id: str_field("id").unwrap_or_default() })),
            "setActiveExample" => Ok(Block2dCommand::SetActiveExample(set_active_example::SetActiveExample { id: str_field("exampleId").or_else(|| str_field("id")).unwrap_or_default() })),
            "edit" => Ok(Block2dCommand::Edit(edit::Edit { text: str_field("text").unwrap_or_default() })),
            "exportSnapshot" => Ok(Block2dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: str_field("format").unwrap_or_default() })),
            "openImportSnapshot" => Ok(Block2dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {})),
            "importSnapshot" => Ok(Block2dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
            other => Err(Fault::from(format!(
                "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
                 app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
            ))),
        }
    }

    /// 📥️ Only an import carries a whole file over the wire.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, |command| if command.command_id() == "importSnapshot" { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM }))
    }

    fn handle(
        command: &Block2dCommand,
        doc: &ArtifactView<'_, Block2dSnapshot>,
        cfg: &ConfigView<'_, Block2dConfig>,
        _interaction: &InteractionView<'_>, _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Block2dMutation, Block2dConfigMutation, Self::DraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `handle` domain's
    /// `HierarchyProvider::Topology` — every handle-kind is a root (`handleKind` granularity), every
    /// handle nests under its own `handle_kind` (`handle` granularity), so a stale selection is
    /// pruned the moment `removeHandleKind`/`removeHandle` deletes its target, and hovering/selecting
    /// a kind can transitively reach its handles.
    fn interaction_topology(doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut ordered: Vec<TopologyNode> = Vec::new();
        for kind in &doc.snapshot.handle_kinds {
            ordered.push(TopologyNode { id: format!("handleKind:{}", kind.id), granularity: BLOCK2D_GRANULARITY_HANDLE_KIND.into(), parent: None });
        }
        for handle in &doc.snapshot.handles {
            ordered.push(TopologyNode { id: format!("handle:{}", handle.id), granularity: BLOCK2D_GRANULARITY_HANDLE.into(), parent: Some(format!("handleKind:{}", handle.handle_kind)) });
        }
        let mut domains = BTreeMap::new();
        domains.insert(BLOCK2D_INTERACTION_HANDLE.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    fn render(body_key: &str, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = block2d_labels(view_state);
        let node = match body_key {
            board::BLOCK2D_BODY_BOARD => board::render(doc.snapshot, labels)?,
            document_panel::BLOCK2D_BODY_ARTIFACT => document_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BLOCK2D_BODY_ARTIFACT))?,
            inspection_panel::BLOCK2D_BODY_INSPECTOR => inspection_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK2D_BODY_INSPECTOR))?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block2d unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }

    /// 🌉️ `puzzle2d_manifest_fragment`'s first real caller — wraps the block-2d document's
    /// puzzle2d-shaped catalog fragment (`portKinds`/`wireKinds`/`edgeKinds`/`nodeKinds`/
    /// `kindCompatibility`) as a `kit.catalog`-schema `Media` value for the `"catalog:out"` port
    /// declared in `block2d_io`. Falls through to the default whole-document pack export for every
    /// other port (`"artifact:out"`).
    fn export_media(port: &str, doc: &ArtifactView<'_, Block2dSnapshot>) -> Result<Media, MediaError> {
        if port != "catalog:out" {
            if port != "artifact:out" {
                return Err(MediaError::NotImplemented);
            }
            let media_type = Self::io().map_or(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, |io| io.artifact_media_type);
            let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
            return Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } });
        }
        let fragment = semio_s_artifact_block_2d_io_write::puzzle_catalog::puzzle2d_manifest_fragment(doc.snapshot);
        Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: MediaPayload::Structured { schema: ARTIFACT_ID.into(), json: fragment.to_string() } })
    }
}
//#endregion 🔖️Block2dPlayApp

//#region 🔖️Manifest
/// 🎛️ The `format` argument of the export command.
fn block2d_format_arg() -> semio_plugin::ActionArgDef {
    let option = |value: &str, en: &str, de: &str| semio_plugin::ActionArgOption::new(value, LocalizedLabel::native(en, de));
    semio_plugin::ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![
        option("json", "JSON — the whole node kind", "JSON – die gesamte Knotenart"),
        option("puzzle-catalog", "Puzzle 2D catalog", "Puzzle-2D-Katalog"),
        option("zip", "ZIP — the whole node kind as an archive", "ZIP – die gesamte Knotenart als Archiv"),
        option("txt", "Text — the whole node kind", "Text – die gesamte Knotenart"),
        option("svg", "SVG — shape and handles as a drawing", "SVG – Form und Anschlüsse als Zeichnung"),
        option("dxf", "DXF — shape and handles as a drawing", "DXF – Form und Anschlüsse als Zeichnung"),
        option("dwg", "DWG — shape and handles as a drawing", "DWG – Form und Anschlüsse als Zeichnung"),
        option("pdf", "PDF — shape and handles as a drawing", "PDF – Form und Anschlüsse als Zeichnung"),
        option("png", "PNG — a picture, not a document", "PNG – ein Bild, kein Dokument"),
    ])
    .default_value(&"json")
}

pub fn create_block2d_app() -> semio_plugin::AppDefinition {
    Editor::builder(semio_s_artifact_block_2d_model::BLOCK2D_DIALECT)
            .document(["semio", "block", "2d"])
            .artifact_kind(artifact_kind())
            .artifact_kind(semio_s_plugin_block_catalog::artifact_kind())
            .icon_id("layout-grid")
            .mode_def(edit_mode::definition())
            .default_mode_id(edit_mode::BLOCK2D_PLAY_MODE_EDIT)
            .window_kind_def(board::definition())
            .interaction(InteractionDefinition {
                id: BLOCK2D_INTERACTION_HANDLE.into(),
                label: LocalizedLabel::native("Handles", "Griffe"),
                granularities: vec![
                    GranularityDefinition { id: BLOCK2D_GRANULARITY_HANDLE.into(), label: LocalizedLabel::native("Handle", "Griff"), icon_id: "circle-dot".into() },
                    GranularityDefinition { id: BLOCK2D_GRANULARITY_HANDLE_KIND.into(), label: LocalizedLabel::native("Handle Kind", "Griffart"), icon_id: "circle".into() },
                ],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive], transitive: false, broadcast: true },
            })
            .window_kind_interactions(board::BLOCK2D_WINDOW_BOARD, vec![InteractionRef::new(BLOCK2D_INTERACTION_HANDLE)])
            .default_layout(edit_mode::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .app_command("patchNodeKind", LocalizedLabel::native("Patch Node Kind", "Knotenart bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addHandleKind", LocalizedLabel::native("Add Handle Kind", "Griffart hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("removeHandleKind", LocalizedLabel::native("Remove Handle Kind", "Griffart entfernen"), "document", semio_plugin::ActionKind::Mutation)
            .action_destructive("removeHandleKind")
            .app_command("addHandle", LocalizedLabel::native("Add Handle", "Griff hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("removeHandle", LocalizedLabel::native("Remove Handle", "Griff entfernen"), "document", semio_plugin::ActionKind::Mutation)
            .action_destructive("removeHandle")
            .app_command("addCompatibilityRule", LocalizedLabel::native("Add Compatibility Rule", "Kompatibilitätsregel hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("removeCompatibilityRule", LocalizedLabel::native("Remove Compatibility Rule", "Kompatibilitätsregel entfernen"), "document", semio_plugin::ActionKind::Mutation)
            .action_destructive("removeCompatibilityRule")
            .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", semio_plugin::ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .app_command("edit", LocalizedLabel::native("Edit", "Bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
            .action_interactive_job("patchNodeKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addHandleKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeHandleKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addHandle", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeHandle", InteractiveJobClassification::Migrated)
            .action_interactive_job("addCompatibilityRule", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeCompatibilityRule", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("edit", InteractiveJobClassification::Migrated)
            .io(block2d_io())
            .action_describe("patchNodeKind", LocalizedLabel::native("Sets one field of the 2D block's node kind: its name, label, variant, description or icon.", "Setzt ein Feld der Knotenart des 2D-Blocks: Name, Bezeichnung, Variante, Beschreibung oder Symbol."))
            .action_describe("addHandleKind", LocalizedLabel::native("Adds a new handle kind (a named, coloured connector type with a default wire kind) to the 2D block.", "Fügt dem 2D-Block eine neue Griffart hinzu (einen benannten, farbigen Verbindertyp mit Standard-Leitungsart)."))
            .action_describe("removeHandleKind", LocalizedLabel::native("Removes one handle kind by id from the 2D block.", "Entfernt eine Griffart anhand ihrer Id aus dem 2D-Block."))
            .action_describe("addHandle", LocalizedLabel::native("Adds a new handle of the first handle kind to the 2D block at a default angle and radius; without any handle kind nothing happens.", "Fügt dem 2D-Block einen neuen Griff der ersten Griffart mit Standardwinkel und -radius hinzu; ohne Griffart geschieht nichts."))
            .action_describe("removeHandle", LocalizedLabel::native("Removes one handle by id from the 2D block.", "Entfernt einen Griff anhand seiner Id aus dem 2D-Block."))
            .action_describe("addCompatibilityRule", LocalizedLabel::native("Adds a two-way compatibility rule saying which handle kinds (source and target) may connect to each other.", "Fügt eine beidseitige Kompatibilitätsregel hinzu, welche Griffarten (Quelle und Ziel) miteinander verbunden werden dürfen."))
            .action_describe("removeCompatibilityRule", LocalizedLabel::native("Removes one compatibility rule by id, so its two handle kinds may no longer connect.", "Entfernt eine Kompatibilitätsregel anhand ihrer Id, sodass ihre zwei Griffarten nicht mehr verbunden werden dürfen."))
            .action_describe("setActiveExample", LocalizedLabel::native("Loads one of the plugin's bundled 2D block examples into the document, replacing what differs, by example id.", "Lädt eines der mitgelieferten 2D-Block-Beispiele in das Dokument und ersetzt Abweichendes, anhand der Beispiel-Id."))
            .action_describe("edit", LocalizedLabel::native("Replaces the whole 2D block document with one parsed from the given JSON text; invalid or identical JSON changes nothing.", "Ersetzt das gesamte 2D-Block-Dokument durch eines aus dem angegebenen JSON-Text; ungültiges oder identisches JSON ändert nichts."))
            .app_command("exportSnapshot", LocalizedLabel::native("Export", "Exportieren"), "transfer", semio_plugin::ActionKind::Shell)
            .command_args("exportSnapshot", vec![block2d_format_arg()])
            .app_command("openImportSnapshot", LocalizedLabel::native("Import", "Importieren"), "transfer", semio_plugin::ActionKind::Shell)
            .app_command("importSnapshot", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", semio_plugin::ActionKind::Mutation)
            .command_args("importSnapshot", semio_plugin::ActionArgDef::file_drop(&open_import_snapshot::BLOCK2D_IMPORT_EXTENSIONS, semio_s_plugin_block_exchange::IMPORT_FILE_BYTES as u32))
            .action_interactive_job("exportSnapshot", InteractiveJobClassification::Migrated)
            .action_interactive_job("openImportSnapshot", InteractiveJobClassification::Migrated)
            .action_interactive_job("importSnapshot", InteractiveJobClassification::Migrated)
            .action_describe("exportSnapshot", LocalizedLabel::native("Downloads the node kind as JSON, ZIP or text, or its drawing as SVG, DXF, DWG, PDF or PNG.", "Lädt die Knotenart als JSON, ZIP oder Text herunter, oder ihre Zeichnung als SVG, DXF, DWG, PDF oder PNG."))
            .action_describe("openImportSnapshot", LocalizedLabel::native("Opens the file picker: a JSON, text or ZIP file replaces the node kind, an SVG, DXF, DWG or PDF drawing replaces its shape and handles.", "Öffnet die Dateiauswahl: eine JSON-, Text- oder ZIP-Datei ersetzt die Knotenart, eine SVG-, DXF-, DWG- oder PDF-Zeichnung ersetzt Form und Anschlüsse."))
            .action_describe("importSnapshot", LocalizedLabel::native("Reads an opened or dropped file: JSON, text or ZIP replaces the node kind, an SVG, DXF, DWG or PDF drawing replaces its shape and handles.", "Liest eine geöffnete oder abgelegte Datei: JSON, Text oder ZIP ersetzt die Knotenart, eine SVG-, DXF-, DWG- oder PDF-Zeichnung ersetzt Form und Anschlüsse."))
            .action_destructive("edit")
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
//#endregion 🧪️UnitTests

//#region 🪢️Mounts
#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "👥️presence/🦀️.rs"]
pub mod presence;
#[path = "🗣️terminology/🦀️.rs"]
pub mod terminology;
#[path = "."]
pub mod commands {
    #[path = "🎮️commands/🔗️add-compatibility-rule/🦀️.rs"]
    pub mod add_compatibility_rule;
    #[path = "🎮️commands/🌱️add-handle/🦀️.rs"]
    pub mod add_handle;
    #[path = "🎮️commands/🔘️add-handle-kind/🦀️.rs"]
    pub mod add_handle_kind;
    #[path = "🎮️commands/🎨️edit/🦀️.rs"]
    pub mod edit;
    #[path = "🎮️commands/🏷️patch-node-kind/🦀️.rs"]
    pub mod patch_node_kind;
    #[path = "🎮️commands/🚫️remove-compatibility-rule/🦀️.rs"]
    pub mod remove_compatibility_rule;
    #[path = "🎮️commands/📤️export-snapshot/🦀️.rs"]
    pub mod export_snapshot;
    #[path = "🎮️commands/📥️import-snapshot/🦀️.rs"]
    pub mod import_snapshot;
    #[path = "🎮️commands/🗂️open-import-snapshot/🦀️.rs"]
    pub mod open_import_snapshot;
    #[path = "🎮️commands/➖️remove-handle/🦀️.rs"]
    pub mod remove_handle;
    #[path = "🎮️commands/🗑️remove-handle-kind/🦀️.rs"]
    pub mod remove_handle_kind;
    #[path = "🎮️commands/🎬️set-active-example/🦀️.rs"]
    pub mod set_active_example;
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/✏️edit/🦀️.rs"]
    pub mod edit;
}
#[path = "."]
pub mod panels {
    #[path = "📌️panels/🗿️artifact/🦀️.rs"]
    pub mod document;
    #[path = "📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}
//#endregion 🪢️Mounts
