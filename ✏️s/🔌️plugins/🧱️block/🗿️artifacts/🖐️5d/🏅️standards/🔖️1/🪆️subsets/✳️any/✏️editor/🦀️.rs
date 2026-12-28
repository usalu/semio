//! 👯️ Block 5D play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the board/world
//! windows in `🎭️modes/✏️edit/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`,
//! view state in `🦀️config.rs`, document-side compute in `crate::standards::v1::subsets::any::schema`/
//! `crate::standards::v1::subsets::any::schema::inferences`, and this app's own typed media I/O surface (below —
//! constitutional: general, an artifact must never depend on an app, so it lives here rather than under
//! `🗿️artifacts`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::{artifact_kind, Block5dSnapshot, BLOCK_5D_SCHEMA};
use crate::commands::patch_part_kind;
use crate::commands::{export_snapshot, import_snapshot, open_import_snapshot};
use semio_s_plugin_block_exchange::Publication;
use crate::commands::{add_grip, remove_grip};
use crate::commands::{add_grip_kind, remove_grip_kind};
use crate::commands::{edit, set_active_example};
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::modes::edit as edit_mode;
use crate::modes::edit::windows::{board, world};
use crate::panels::{document as document_panel, inspection as inspection_panel};
use crate::terminology::block5d_labels;
use semio_framework::{DomainTopology, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, InteractiveJobClassification, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError, TopologyNode};
use semio_plugin::app::{Dialect, InteractionView};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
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
use semio_plugin::MediaType;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_framework_pack_json::Value;
use std::collections::BTreeMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
pub const BLOCK5D_PLAY_APP_ID: &str = "block5d-play";
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the framework-owned hover/selection
/// domain over this app's rim-grip templates ("grip" granularity, the default) and grip-kind catalog
/// ("gripKind" granularity) — replaces the deleted `Block5dConfig.selected_ids`.
pub const BLOCK5D_INTERACTION_GRIP: &str = "grip";
pub const BLOCK5D_GRANULARITY_GRIP: &str = "grip";
pub const BLOCK5D_GRANULARITY_GRIP_KIND: &str = "gripKind";
/// 🗂️ The `s/plugin/puzzle` 5d catalog artifact kind block5d's `"catalog:out"` port produces — see
/// `block5d_io` and `Block5dPlayApp::export_media`.
use semio_s_plugin_block_catalog::ARTIFACT_ID;
const BLOCK5D_GEOMETRY_OUTPUT: &str = "geometry:out";

/// 🎯️ One action binding addressed at this app — the single factory every taxonomy node's chrome
/// (`📌️panels/*`, `🎮️commands/*`)? builds its `on_change`/item actions with.
pub fn block5d_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(BLOCK5D_PLAY_APP_ID).action(action, args)
}

/// 🏷️ Admits one fixed UI contract label — the type every contract node builder takes, distinct from
/// the SDK's retained authoring `Label`.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block5d UI label admission failed"))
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

//#endregion 🔖️Constants

//#region 🔖️Io
/// 🔌️ `Block5dPlayApp`'s typed media I/O surface (`AppDefinition.io`) — the implicit document ports
/// (`Kit×Type`, matching the `"5d.block"` artifact kind) plus a `"catalog:out"` port giving
/// `puzzle5d_catalog_fragment` a real caller (see `export_media` below).
pub fn block5d_io() -> semio_plugin::AppIo {
    let io = ::semio_framework_async::poll::resolve_ready(semio_plugin::AppIo::from_artifact(
        BLOCK_5D_SCHEMA,
        MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        semio_plugin::ArtifactPresentation { id: "5d.block".into(), name: "Part Kind".into(), dimension: "5d".into(), component_kind: "block5d".into() },
    ));
    ::semio_framework_async::poll::resolve_ready(io.with_ports(vec![semio_plugin::MediaPortSpec {
        id: "catalog:out".into(),
        label: LocalizedLabel::native("Kit Catalog", "Kit-Katalog"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some("kit.catalog".into()),
        required: false,
        multiplicity: semio_plugin::PortMultiplicity::Many,
    }, semio_plugin::MediaPortSpec {
        id: BLOCK5D_GEOMETRY_OUTPUT.into(),
        label: LocalizedLabel::native("Puzzle Geometry Catalog", "Puzzle-Geometriekatalog"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some("kit.catalog".into()),
        required: false,
        multiplicity: semio_plugin::PortMultiplicity::Many,
    }]))
}
//#endregion 🔖️Io

//#region 🔖️Commands
#[path = "🎮️commands/📤️export-puzzle-catalog/🦀️.rs"]
mod export_puzzle_catalog;

semio_plugin::app_commands! {
    /// 🎯️ `Block5dPlayApp::Command` — the SOLE dispatch surface for block5d's own behavior, covering
    /// every action `create_block5d_app` declares. Row order is the binary variant ordinal: appending
    /// is safe, reordering is a wire-format break. Every id/key pair here is IDENTICAL (the pre-migration
    /// `#[dsl(key)]` already used the camelCase action id, not kebab-case) — preserved verbatim.
    pub enum Block5dCommand for Block5dSnapshot, Block5dMutation, Block5dConfig, Block5dConfigMutation {
        "patchPartKind" as "patchPartKind" => patch_part_kind::PatchPartKind,
        "addGripKind" as "addGripKind" => add_grip_kind::AddGripKind,
        "removeGripKind" as "removeGripKind" => remove_grip_kind::RemoveGripKind,
        "addGrip" as "addGrip" => add_grip::AddGrip,
        "removeGrip" as "removeGrip" => remove_grip::RemoveGrip,
        "setActiveExample" as "setActiveExample" => set_active_example::SetActiveExample,
        "edit" as "edit" => edit::Edit,
        "exportSnapshot" as "exportSnapshot" => export_snapshot::ExportSnapshot,
        "openImportSnapshot" as "openImportSnapshot" => open_import_snapshot::OpenImportSnapshot,
        "importSnapshot" as "importSnapshot" => import_snapshot::ImportSnapshot,
        "exportPuzzleCatalog" as "exportPuzzleCatalog" => export_puzzle_catalog::ExportPuzzleCatalog,
    }
}
//#endregion 🔖️Commands

//#region 🧵️RetainedCommands
const BLOCK5D_RETAINED_TOOL_IDS: &[&str] = &["patchPartKind", "addGripKind", "removeGripKind", "addGrip", "removeGrip", "setActiveExample", "edit", "exportSnapshot", "openImportSnapshot", "importSnapshot", "exportPuzzleCatalog"];
const BLOCK5D_RETAINED_PAYLOAD_SCHEMA: &str = "block.5d.tool-command.v1";
const BLOCK5D_RETAINED_RAW_BYTES: usize = 65_536;
const BLOCK5D_RETAINED_WORK_ITEMS: usize = 4_096;
const BLOCK5D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "patchPartKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addGripKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeGripKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addGrip", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeGrip", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "edit", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportPuzzleCatalog", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "openImportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importSnapshot", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

fn block5d_retained_extent(command: &Block5dCommand, snapshot: &Block5dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !BLOCK5D_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let collections = [snapshot.representations.len(), snapshot.grip_kinds.len(), snapshot.grips.len(), snapshot.compatibility.len(), snapshot.attributes.len(), snapshot.authors.len()];
    let items = collections.into_iter().try_fold(1usize, |total, count| total.checked_add(count))?;
    (items <= BLOCK5D_RETAINED_WORK_ITEMS).then_some(1)
}

#[expect(clippy::too_many_arguments, reason = "ArtifactCommandReducer requires the eight operation, document, configuration, history, and interaction inputs.")]
fn block5d_retained_reduce(
    command: &Block5dCommand,
    snapshot: &Block5dSnapshot,
    config: &Block5dConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Block5dMutation, Block5dConfigMutation, NoDraftMutation>, Fault> {
    command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })
}

/// 📁️ The file commands: the export needs the view's locale for its notice and may stream, the import needs it for a refusal.
struct Block5dFileWork {
    tool_id: &'static str,
    consumed: bool,
}

impl Block5dFileWork {
    fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Block5dPlayApp>> for Block5dFileWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Block5dCommand, _snapshot: &Block5dSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>) -> Option<usize> {
        (command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block5dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block5dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("block5d-file-work-repeated"));
            }
            self.consumed = true;
            if let Block5dCommand::ExportPuzzleCatalog(payload) = input.command {
                match payload.retained_zip_transport.as_deref() {
                    Some("retained-zip-v1") => {
                        if let Some(effect) = export_puzzle_catalog::retained_effect(input.snapshot, input.operation.canonical_base_revision)? {
                            return Ok(ArtifactCommandWorkStep::Complete(Emit::effect(effect)));
                        }
                    }
                    Some(_) => return Err(Fault::from("invalid-catalog-transport")),
                    None => {}
                }
            }
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
            let format = match input.command {
                Block5dCommand::ExportSnapshot(payload) => Some(payload.format.as_str()),
                Block5dCommand::ExportPuzzleCatalog(_) => Some("puzzle-catalog"),
                _ => None,
            };
            if let Some(format) = format {
                return Ok(match export_snapshot::export_publication(input.snapshot, format, locale)? {
                    Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
                    Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                    Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
                });
            }
            Ok(match input.command {
                Block5dCommand::OpenImportSnapshot(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::open_effect(open_import_snapshot::BLOCK5D_IMPORT_REQUEST, &semio_s_plugin_block_exchange::IMPORT_EXTENSIONS))),
                Block5dCommand::ImportSnapshot(payload) => ArtifactCommandWorkStep::Complete(import_snapshot::import_answer(payload, input.snapshot, locale)?),
                _ => return Err(Fault::from("block5d-file-route-mismatch")),
            })
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

struct Block5dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Block5dRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BLOCK5D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Block5dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block5dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block5dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK5D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Block5dRetainedCommandJobFactory {
    type Owner = EditorApp<Block5dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = BLOCK5D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BLOCK5D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 📬️StorePreparation
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Block5dStorePreparationFactory;

struct Block5dStorePreparation {
    owners: store::OneItemOwners<Block5dSnapshot, Block5dMutation>,
    checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Block5dSnapshot, Block5dMutation> for Block5dStorePreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<Block5dMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<Block5dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &Block5dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("Block5d Store preparation rejected its lane".into());
        }
        Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES))
    }

    fn begin_demand(&self, _mutation: &Block5dMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<Block5dStorePreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &Block5dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Block5d preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dSnapshot, Block5dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };
        let item_count = request
            .base
            .get()
            .representations
            .len()
            .saturating_add(request.base.get().grip_kinds.len())
            .saturating_add(request.base.get().grips.len())
            .saturating_add(request.base.get().compatibility.len())
            .saturating_add(request.base.get().attributes.len())
            .saturating_add(request.base.get().authors.len());
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
            || item_count > BLOCK5D_RETAINED_WORK_ITEMS
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(Block5dStorePreparation {
            owners: store::OneItemOwners::from_request(request),

            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl Block5dStorePreparation {
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        use protocol::ColdMutation as _;
        let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its exact base root"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its mutation owner"))?;
        let inverse = mutation.inverse(base.get())?;
        let post = protocol::apply_diff_cold(mutation.diff(base.get()).diff(), base.get()).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation could not apply its original mutation"))?;
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its Store authority"))?;
        let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its mutation owner"))?;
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

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dSnapshot, Block5dMutation> for Block5dStorePreparation {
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
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation has no pending receiving recovery").into()), work: 0 }
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dSnapshot, Block5dMutation>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dSnapshot, Block5dMutation>> { self.owners.prepared.take() }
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

//#region 🔖️Block5dPlayApp
/// 🧪️ B1: unit struct — the former `selected_ids` `RefCell` field now lives in
/// `crate::editor::block5d::config::Block5dConfig`, written through `Block5dConfigMutation`s.
#[derive(Default)]
pub struct Block5dPlayApp;

impl ArtifactEditor for Block5dPlayApp {
    fn snapshot_byte_references(snapshot: &Block5dSnapshot, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let count = snapshot.representations.len();
        if count > 1024 || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut written = 0;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { return None; }
            let parsed = semio_os_kernel::StoredReference::parse(line);
            let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
            *output.get_mut(written)? = *reference; written += 1;
        }
        output[..written].sort_unstable();
        if output[..written].windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
        Some(written)
    }

    fn mutation_byte_references(mutation: &Block5dMutation, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if !admit(1) { return None; }
        let url = match mutation {
            Block5dMutation::CreateRepresentation(value) => value.representation.mesh_url.as_deref(),
            Block5dMutation::ChangeRepresentationMeshUrl(value) => value.new_mesh_url.as_deref(),
            Block5dMutation::RenamePartKind(_) |
            Block5dMutation::ChangePartKindLabel(_) |
            Block5dMutation::ChangePartKindVariant(_) |
            Block5dMutation::ChangePartKindDescription(_) |
            Block5dMutation::ChangePartKindIcon(_) |
            Block5dMutation::ChangePartKindUnit(_) |
            Block5dMutation::UpdatePart2d(_) |
            Block5dMutation::UpdatePart3d(_) |
            Block5dMutation::DeleteRepresentation(_) |
            Block5dMutation::RenameRepresentation(_) |
            Block5dMutation::ChangeRepresentationLod(_) |
            Block5dMutation::ChangeRepresentationDescription(_) |
            Block5dMutation::AddRepresentationTag(_) |
            Block5dMutation::RemoveRepresentationTag(_) |
            Block5dMutation::AddRepresentationAttribute(_) |
            Block5dMutation::RemoveRepresentationAttribute(_) |
            Block5dMutation::CreateGripKind(_) |
            Block5dMutation::DeleteGripKind(_) |
            Block5dMutation::RenameGripKind(_) |
            Block5dMutation::ChangeGripKindLabel(_) |
            Block5dMutation::ChangeGripKindColor(_) |
            Block5dMutation::ChangeGripKindDefaultRopeKind(_) |
            Block5dMutation::CreateGrip(_) |
            Block5dMutation::DeleteGrip(_) |
            Block5dMutation::MoveGrip2d(_) |
            Block5dMutation::MoveGrip3d(_) |
            Block5dMutation::ResizeGrip3d(_) |
            Block5dMutation::ChangeGripGripKind(_) |
            Block5dMutation::AddCompatibilityRule(_) |
            Block5dMutation::RemoveCompatibilityRule(_) |
            Block5dMutation::AddAttribute(_) |
            Block5dMutation::RemoveAttribute(_) |
            Block5dMutation::AddAuthor(_) |
            Block5dMutation::RemoveAuthor(_) |
            Block5dMutation::MoveCamera2d(_) |
            Block5dMutation::ScaleCamera2d(_) |
            Block5dMutation::MoveCamera3d(_) |
            Block5dMutation::ScaleCamera3d(_) |
            Block5dMutation::ChangeMetaDescription(_) => None,
        };
        let Some(line) = url.and_then(|url| url.strip_prefix("semio-blob:")) else { return Some(0) };
        if line.len() > 76 { return None; }
        let parsed = semio_os_kernel::StoredReference::parse(line);
        let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
        *output.first_mut()? = *reference; Some(1)
    }

    fn document_query(snapshot: &Block5dSnapshot, _revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if capability != "archive-byte-references-v1" || !payload.is_empty() { return None; }
        let count = snapshot.representations.len();
        if count.checked_mul(std::mem::size_of::<semio_os_kernel::ByteReference>())? > output.len() || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut references = Vec::new();
        let mut invalid = false;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { invalid = true; break; }
            match semio_os_kernel::StoredReference::parse(line).as_deref() {
                Some([semio_os_kernel::StoredReference::Bytes(reference)]) => references.push(*reference),
                _ => { invalid = true; break; }
            }
        }
        references.sort_unstable();
        references.dedup();
        invalid |= references.windows(2).any(|pair| pair[0].root == pair[1].root);
        let reply = if invalid { String::from("{\"version\":1,\"error\":\"invalid-reference\"}") } else {
            let mut text = String::from("{\"version\":1,\"references\":[");
            for (index, reference) in references.into_iter().enumerate() {
                let line = semio_os_kernel::StoredReference::line(&[reference.into()])?;
                if text.len().checked_add(line.len())?.checked_add(3)? > output.len() { return None; }
                if index > 0 { text.push(','); }
                text.push('"'); text.push_str(&line); text.push('"');
            }
            text.push_str("]}"); text
        };
        output.get_mut(..reply.len())?.copy_from_slice(reply.as_bytes());
        Some(reply.len())
    }
    type Snapshot = Block5dSnapshot;
    type Mutation = Block5dMutation;
    type Config = Block5dConfig;
    type ConfigMutation = Block5dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::presence::Block5dPresence;
    type PresenceMutation = crate::presence::Block5dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Block5dCommand;

    const DIALECT: Dialect = semio_s_artifact_block_5d_model::BLOCK5D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;

    /// 🗃️ The exact retirement catalog every retained publication folds against — without it the first
    /// durable gesture faults with `batched fold lacks exact snapshot or mutation retirement
    /// authority`, which the host only ever reports afterwards as a sticky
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
                .expect("default Block5d presence is the exact empty terminal"),
        ))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Block5dStorePreparationFactory))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Block5dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.block.block5d@1/*#editor",
        artifact_schema: "block.5d",
        factory: "Block5dRetainedCommandJobFactory",
        factory_type: Block5dRetainedCommandJobFactory,
        contract: ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1),
        tools: ["patchPartKind", "addGripKind", "removeGripKind", "addGrip", "removeGrip", "setActiveExample", "edit", "exportSnapshot", "openImportSnapshot", "importSnapshot", "exportPuzzleCatalog"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Block5dRetainedCommandJobFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !BLOCK5D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || block5d_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "block5d-retained-command-tool-mismatch").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block5dCommand::command_id, if tool_id == "importSnapshot" { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { BLOCK5D_RETAINED_RAW_BYTES }, BLOCK5D_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match tool_id {
            "exportSnapshot" | "exportPuzzleCatalog" | "openImportSnapshot" | "importSnapshot" => Box::new(Block5dFileWork::new(tool_id)),
            _ => Box::new(BoundedArtifactCommandWork::new(tool_id, block5d_retained_reduce, block5d_retained_extent)),
        } })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::config::schema::app_schema_descriptor())
    }

    /// 📄️ Boots on the bundled `hexagonal-cut-concrete-forest-left` example document (the same DSL
    /// `setActiveExample` parses), so the board window shows a part kind and the World3d window a
    /// `mesh_url` instead of the all-`Default` empty part kind — see
    /// `crate::standards::v1::subsets::any::io::text::snapshot::default_block5d_snapshot`.
    fn reference_birth()->Option<fn()->Result<Block5dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_5d_io::text::snapshot::default_block5d_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(block5d_io())
    }

    fn command_id(command: &Block5dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Block5dCommand` — React/wgpu still speak the stringly
    /// `{action,args}` wire; this is the typed-command bridge until those call sites send `OpBinary`
    /// bytes directly.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let args = args.map(semio_framework_pack_json::from_dsl_value);
        let str_field = |key: &str| args.as_ref().and_then(|value| value.get(key)).and_then(Value::as_str).map(str::to_string);
        match action {
            "patchPartKind" => Ok(Block5dCommand::PatchPartKind(patch_part_kind::PatchPartKind { field: str_field("field").unwrap_or_default(), value: str_field("value").unwrap_or_default() })),
            "addGripKind" => Ok(Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})),
            "removeGripKind" => Ok(Block5dCommand::RemoveGripKind(remove_grip_kind::RemoveGripKind { id: str_field("id").unwrap_or_default() })),
            "addGrip" => Ok(Block5dCommand::AddGrip(add_grip::AddGrip {})),
            "removeGrip" => Ok(Block5dCommand::RemoveGrip(remove_grip::RemoveGrip { id: str_field("id").unwrap_or_default() })),
            "setActiveExample" => Ok(Block5dCommand::SetActiveExample(set_active_example::SetActiveExample { id: str_field("exampleId").or_else(|| str_field("id")).unwrap_or_default() })),
            "edit" => Ok(Block5dCommand::Edit(edit::Edit { text: str_field("text").unwrap_or_default() })),
            "exportSnapshot" => Ok(Block5dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: str_field("format").unwrap_or_default() })),
            "exportPuzzleCatalog" => Ok(Block5dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: match args.as_ref().and_then(|value| value.get("retainedZipTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-catalog-transport"))?.to_string()) } })),
            "openImportSnapshot" => Ok(Block5dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {})),
            "importSnapshot" => Ok(Block5dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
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
        command: &Block5dCommand,
        doc: &ArtifactView<'_, Block5dSnapshot>,
        cfg: &ConfigView<'_, Block5dConfig>,
        _interaction: &InteractionView<'_>, _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Block5dMutation, Block5dConfigMutation, Self::DraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `grip` domain's
    /// `HierarchyProvider::Topology` — every grip-kind is a root (`gripKind` granularity), every grip
    /// nests under its own `grip_kind` (`grip` granularity), so a stale selection is pruned the moment
    /// `removeGripKind`/`removeGrip` deletes its target, and hovering/selecting a kind can transitively
    /// reach its grips.
    fn interaction_topology(doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut ordered: Vec<TopologyNode> = Vec::new();
        for kind in &doc.snapshot.grip_kinds {
            ordered.push(TopologyNode { id: format!("gripKind:{}", kind.id), granularity: BLOCK5D_GRANULARITY_GRIP_KIND.into(), parent: None });
        }
        for grip in &doc.snapshot.grips {
            ordered.push(TopologyNode { id: format!("grip:{}", grip.id), granularity: BLOCK5D_GRANULARITY_GRIP.into(), parent: Some(format!("gripKind:{}", grip.grip_kind)) });
        }
        let mut domains = BTreeMap::new();
        domains.insert(BLOCK5D_INTERACTION_GRIP.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    fn render(body_key: &str, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = block5d_labels(view_state);
        let node = match body_key {
            board::BLOCK5D_BODY_BOARD => board::render(doc.snapshot, labels)?,
            world::BLOCK5D_BODY_WORLD => world::render(doc.snapshot, labels)?,
            document_panel::BLOCK5D_BODY_ARTIFACT => document_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BLOCK5D_BODY_ARTIFACT))?,
            inspection_panel::BLOCK5D_BODY_INSPECTOR => inspection_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK5D_BODY_INSPECTOR))?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}")))
                .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block5d unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }

    /// 🎯️ Render the world from the shared grip-domain selection.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Block5dSnapshot>,
        cfg: &ConfigView<'_, Block5dConfig>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered = if body_key == world::BLOCK5D_BODY_WORLD {
            world::render_with_selection(doc.snapshot, block5d_labels(view_state), &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids).map(semio_plugin::built_to_component_tree)
        } else {
            Self::render(body_key, doc, cfg, view_state)
        };
        rendered.map(Some).map_err(Into::into)
    }

    /// 🌉️ `puzzle5d_catalog_fragment`'s first real caller — wraps the block-5d document's
    /// puzzle5d-shaped catalog fragment (`parts`/`grips`/`fasteners`/`ropes`/`kindCompatibility`) as
    /// a `kit.catalog`-schema `Media` value for the `"catalog:out"` port declared in `block5d_io`.
    /// Falls through to the default whole-document pack export for every other port
    /// (`"artifact:out"`).
    fn export_media(port: &str, doc: &ArtifactView<'_, Block5dSnapshot>) -> Result<Media, MediaError> {
        if port == BLOCK5D_GEOMETRY_OUTPUT {
            use semio_s_artifact_block_5d_io_write::puzzle_catalog::{PUZZLE5D_BUNDLE_SCHEMA, PUZZLE5D_GEOMETRY_SCHEMA, puzzle5d_geometry_bundle, puzzle5d_geometry_json};
            let invalid = |error: &'static str| MediaError::Payload(port.into(), error.into());
            let payload = match puzzle5d_geometry_json(doc.snapshot) {
                Ok(json) => MediaPayload::Intrinsic {
                    schema: PUZZLE5D_GEOMETRY_SCHEMA.into(),
                    value: semio_framework_value::DslValue::String(json),
                },
                Err("encoded-budget-exceeded") => MediaPayload::Intrinsic {
                    schema: PUZZLE5D_BUNDLE_SCHEMA.into(),
                    value: semio_framework_value::DslValue::Bytes(puzzle5d_geometry_bundle(doc.snapshot).map_err(invalid)?),
                },
                Err(error) => return Err(invalid(error)),
            };
            return Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload });
        }
        if port != "catalog:out" {
            if port != "artifact:out" {
                return Err(MediaError::NotImplemented);
            }
            let media_type = Self::io().map_or(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, |io| io.artifact_media_type);
            let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
            return Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } });
        }
        let json = semio_s_artifact_block_5d_io_write::puzzle_catalog::puzzle5d_catalog_summary_json(doc.snapshot)
            .map_err(|error| MediaError::Payload(port.into(), error.into()))?;
        Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: MediaPayload::Structured { schema: ARTIFACT_ID.into(), json } })
    }
}
//#endregion 🔖️Block5dPlayApp

//#region 🔖️Manifest
/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.4: `Editor::builder`
/// takes only `BLOCK5D_DIALECT` (the surface id/label are derived, never hand-written) and the
/// chain ends with `.build_definition()` returning `AppDefinition` directly — no more
/// `App::from_builder(...)` wrapper. `EditorBuilder` has neither `.example(...)` nor `.workflow(...)`
/// (contract §2.4's `App { definition, examples }` split — `.editor::<E>(def)` only ever takes the
/// bare definition), so the two `.example(BLOCK5D_EXAMPLE_*, …)` calls and the no-op
/// `.workflow("block5d", …)` call this app used to end with are DROPPED here, not silently ported —
/// the subset's own `📚️examples/🎬️{hexagonal-cut-concrete-forest-left,nakagin-capsule}` facet
/// (untouched, already wired in `🦀️.rs`'s Examples region) is the modern, role-agnostic
/// replacement surface for app-level example registration.
pub fn create_block5d_app() -> semio_plugin::AppDefinition {
    Editor::builder(semio_s_artifact_block_5d_model::BLOCK5D_DIALECT)
            .document(["semio", "block", "5d"])
            .artifact_kind(artifact_kind())
            .artifact_kind(semio_s_plugin_block_catalog::artifact_kind())
            .icon_id("layers")
            .mode_def(edit_mode::definition())
            .default_mode_id(edit_mode::BLOCK5D_PLAY_MODE_EDIT)
            .window_kind_def(board::definition())
            .window_kind_def(world::definition())
            .interaction(InteractionDefinition {
                id: BLOCK5D_INTERACTION_GRIP.into(),
                label: LocalizedLabel::native("Grips", "Griffe"),
                granularities: vec![
                    GranularityDefinition { id: BLOCK5D_GRANULARITY_GRIP.into(), label: LocalizedLabel::native("Grip", "Griff"), icon_id: "circle-dot".into() },
                    GranularityDefinition { id: BLOCK5D_GRANULARITY_GRIP_KIND.into(), label: LocalizedLabel::native("Grip Kind", "Griffart"), icon_id: "circle".into() },
                ],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive], transitive: false, broadcast: true },
            })
            .window_kind_interactions(board::BLOCK5D_WINDOW_BOARD, vec![InteractionRef::new(BLOCK5D_INTERACTION_GRIP)])
            .window_kind_interactions(world::BLOCK5D_WINDOW_WORLD, vec![InteractionRef::new(BLOCK5D_INTERACTION_GRIP)])
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .app_command("patchPartKind", LocalizedLabel::native("Patch Part Kind", "Teilart bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addGripKind", LocalizedLabel::native("Add Grip Kind", "Griffart hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("removeGripKind", LocalizedLabel::native("Remove Grip Kind", "Griffart entfernen"), "document", semio_plugin::ActionKind::Mutation)
            .action_destructive("removeGripKind")
            .app_command("addGrip", LocalizedLabel::native("Add Grip", "Griff hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("removeGrip", LocalizedLabel::native("Remove Grip", "Griff entfernen"), "document", semio_plugin::ActionKind::Mutation)
            .action_destructive("removeGrip")
            .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", semio_plugin::ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .app_command("edit", LocalizedLabel::native("Edit", "Bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
            .action_interactive_job("patchPartKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addGripKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeGripKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addGrip", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeGrip", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("edit", InteractiveJobClassification::Migrated)
            .default_layout(edit_mode::layout())
            .io(block5d_io())
            .action_describe("patchPartKind", LocalizedLabel::native("Sets one field of the 5D block's part kind: its name, label, variant, description or icon.", "Setzt ein Feld der Teilart des 5D-Blocks: Name, Bezeichnung, Variante, Beschreibung oder Symbol."))
            .action_describe("addGripKind", LocalizedLabel::native("Adds a new grip kind (a named, coloured connector type with a default rope kind) to the 5D block.", "Fügt dem 5D-Block eine neue Griffart hinzu (einen benannten, farbigen Verbindertyp mit Standard-Seilart)."))
            .action_describe("removeGripKind", LocalizedLabel::native("Removes one grip kind by id from the 5D block.", "Entfernt eine Griffart anhand ihrer Id aus dem 5D-Block."))
            .action_describe("addGrip", LocalizedLabel::native("Adds a new grip of the first grip kind with default 2D and 3D placement; without any grip kind nothing happens.", "Fügt einen neuen Griff der ersten Griffart mit Standard-2D- und -3D-Platzierung hinzu; ohne Griffart geschieht nichts."))
            .action_describe("removeGrip", LocalizedLabel::native("Removes one grip by id from the 5D block.", "Entfernt einen Griff anhand seiner Id aus dem 5D-Block."))
            .action_describe("setActiveExample", LocalizedLabel::native("Loads one of the plugin's bundled 5D block examples into the document, replacing what differs, by example id.", "Lädt eines der mitgelieferten 5D-Block-Beispiele in das Dokument und ersetzt Abweichendes, anhand der Beispiel-Id."))
            .action_describe("edit", LocalizedLabel::native("Replaces the whole 5D block document with one parsed from the given JSON text; invalid or identical JSON changes nothing.", "Ersetzt das gesamte 5D-Block-Dokument durch eines aus dem angegebenen JSON-Text; ungültiges oder identisches JSON ändert nichts."))
            .app_command("exportSnapshot", LocalizedLabel::native("Export", "Exportieren"), "transfer", semio_plugin::ActionKind::Shell)
            .command_args("exportSnapshot", vec![semio_s_plugin_block_exchange::puzzle_format_arg()])
            .app_command("openImportSnapshot", LocalizedLabel::native("Import", "Importieren"), "transfer", semio_plugin::ActionKind::Shell)
            .app_command("importSnapshot", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", semio_plugin::ActionKind::Mutation)
            .command_args("importSnapshot", semio_plugin::ActionArgDef::file_drop(&semio_s_plugin_block_exchange::IMPORT_EXTENSIONS, semio_s_plugin_block_exchange::IMPORT_FILE_BYTES as u32))
            .action_interactive_job("exportSnapshot", InteractiveJobClassification::Migrated)
            .app_command("exportPuzzleCatalog", LocalizedLabel::native("Export Puzzle Catalog", "Puzzle-Katalog exportieren"), "transfer", semio_plugin::ActionKind::Shell)
            .action_interactive_job("exportPuzzleCatalog", InteractiveJobClassification::Migrated)
            .command_args("exportPuzzleCatalog", vec![semio_plugin::ActionArgDef::text("retainedZipTransport", LocalizedLabel::native("Retained ZIP transport", "Retained-ZIP-Transport")).hidden()])
            .action_describe("exportPuzzleCatalog", LocalizedLabel::native("Downloads a part catalog for importing into Puzzle 5D.", "Lädt einen Teilekatalog zum Import in Puzzle 5D herunter."))
            .action_interactive_job("openImportSnapshot", InteractiveJobClassification::Migrated)
            .action_interactive_job("importSnapshot", InteractiveJobClassification::Migrated)
            .action_describe("exportSnapshot", LocalizedLabel::native("Downloads the whole block, a Puzzle geometry catalog, or its first representation.", "Lädt den gesamten Block, einen Puzzle-Geometriekatalog oder seine erste Darstellung herunter."))
            .action_describe("openImportSnapshot", LocalizedLabel::native("Opens the file picker: a JSON, text or ZIP file replaces the block; a GLB, glTF, OBJ, STL or PLY file adds one representation.", "Öffnet die Dateiauswahl: eine JSON-, Text- oder ZIP-Datei ersetzt den Block; eine GLB-, glTF-, OBJ-, STL- oder PLY-Datei fügt eine Darstellung hinzu."))
            .action_describe("importSnapshot", LocalizedLabel::native("Reads an opened or dropped file: JSON, text or ZIP replaces the block; GLB, glTF, OBJ, STL or PLY adds one representation that can be undone.", "Liest eine geöffnete oder abgelegte Datei: JSON, Text oder ZIP ersetzt den Block; GLB, glTF, OBJ, STL oder PLY fügt eine Darstellung hinzu, die sich rückgängig machen lässt."))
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
    #[path = "🎮️commands/🌱️add-grip/🦀️.rs"]
    pub mod add_grip;
    #[path = "🎮️commands/🔘️add-grip-kind/🦀️.rs"]
    pub mod add_grip_kind;
    #[path = "🎮️commands/🎨️edit/🦀️.rs"]
    pub mod edit;
    #[path = "🎮️commands/🏷️patch-part-kind/🦀️.rs"]
    pub mod patch_part_kind;
    #[path = "🎮️commands/📤️export-snapshot/🦀️.rs"]
    pub mod export_snapshot;
    #[path = "🎮️commands/📥️import-snapshot/🦀️.rs"]
    pub mod import_snapshot;
    #[path = "🎮️commands/🧊️import-mesh/🦀️.rs"]
    pub mod import_mesh;
    #[path = "🎮️commands/🗂️open-import-snapshot/🦀️.rs"]
    pub mod open_import_snapshot;
    #[path = "🎮️commands/➖️remove-grip/🦀️.rs"]
    pub mod remove_grip;
    #[path = "🎮️commands/🗑️remove-grip-kind/🦀️.rs"]
    pub mod remove_grip_kind;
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

#[cfg(test)]
mod byte_reference_query_tests {
    use super::*;

    #[test]
    fn snapshot_references_are_closed_and_admitted() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️byte-references.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut snapshot = Block5dSnapshot::default();
            for (index, url) in row["urls"].as_array().unwrap().iter().enumerate() {
                snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: index.to_string(), name: String::new(), mesh_url: Some(url.as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
            }
            let mut output = [0u8; 4096];
            let len = <Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| true).unwrap();
            let actual: serde_json::Value = serde_json::from_slice(&output[..len]).unwrap();
            let expected = if row["expected"].is_null() { serde_json::json!({"version":1,"error":"invalid-reference"}) } else { serde_json::json!({"version":1,"references":row["expected"]}) };
            assert_eq!(actual, expected);
            assert!(<Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| false).is_none());
            assert!(<Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", b"x", &mut output, &mut |_| true).is_none());
        }
    }
    #[test]
    fn typed_history_keeps_forward_and_inverse_mesh_roots() {
        let root = format!("semio-blob:{}:3b", "a".repeat(64));
        let representation = semio_s_plugin_block::BlockRepresentation { id: "one".into(), name: String::new(), mesh_url: Some(root.clone()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
        let create = Block5dMutation::CreateRepresentation(semio_s_artifact_block_5d_mut_representations::create_representation::CreateRepresentation { representation, index: None });
        let change = Block5dMutation::ChangeRepresentationMeshUrl(semio_s_artifact_block_5d_mut_representations::change_representation_mesh_url::ChangeRepresentationMeshUrl { id: "one".into(), new_mesh_url: Some(root) });
        let mut output = [semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 }];
        for mutation in [create, change] {
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| true), Some(1));
            assert_eq!(output[0].root, [0xaa; 32]); assert_eq!(output[0].byte_size, 3);
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut [], &mut |_| true), None);
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| false), None);
        }
    }

}
