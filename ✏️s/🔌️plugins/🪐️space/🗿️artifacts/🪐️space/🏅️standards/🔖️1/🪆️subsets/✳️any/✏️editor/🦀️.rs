//! ✏️ S Space index editor — the `ArtifactEditor` impl (dispatch-only) for the space's artifact index.
//! Ticket 26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-STUDIOS §C4. Lane 2-B: the real table
//! (name · kind · subset · updated · updated-by · presence), create/open/delete/rename commands, the
//! members panel, and the folded-directory/presence `Config` state that feeds them both.

use crate::standards::v1::subsets::any::schema::mutations::SSpaceMutation;
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use crate::SPACE_INDEX_DIALECT;
use crate::editor::space_index::commands::{
    copy_invite_link, create_artifact, delete_artifact, export_document, fold_directory_events, invite_member, open_artifact, open_artifact_with, presence_heartbeat, remove_member, rename_artifact, request_delete_artifact, request_invite_member, set_visibility,
    touch_artifact,
};
use crate::editor::space_index::config::{SpaceIndexConfig, SpaceIndexConfigMutation};
use crate::editor::space_index::modes::edit;
use crate::editor::space_index::modes::edit::windows::main;
use crate::editor::space_index::panels::artifact as artifact_panel;
use crate::editor::space_index::panels::members as members_panel;
use semio_framework::InteractiveJobClassification;
use semio_plugin::app::Dialect;
use semio_plugin::app::InteractionView;
use semio_plugin::built_to_component_tree;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionFactory;
use semio_plugin::ActionRef;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ComponentTree;
use semio_plugin::ConfigView;
use semio_plugin::DialogDefinition;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::UiAssemblyResult;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Actions
/// 🎯️ Every panel/dialog-adjacent action this app declares addresses itself through this factory —
/// mirrors `draw_play_action`'s precedent (`🖍️draw`'s editor root).
pub const SPACE_INDEX_CONTROLLER_ID: &str = "s.space.space@1/*#editor";

/// 🕹️ The interaction domain whose targets are the space's indexed artifacts, keyed by their raw artifact ids.
pub const SPACE_INDEX_INTERACTION_ARTIFACTS: &str = "artifacts";

/// 🕹️ A domain pick row: [`semio_plugin::tree_item_desc`] plus the granularity that marks the row a pick target of the panel
/// tree's `.interaction_domain(..)`, so no per-row `interactionSelect` argument map is ever built.
pub fn pick_item<I: AsRef<str>, L: TryInto<semio_ui_contract::Label>>(id: I, label: L, description: Option<String>, granularity: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, label, description)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.granularity = Some(semio_plugin::UiText::try_from_str(granularity).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "interaction granularity admission failed"))?);
    }
    Ok(node)
}

/// 🌳️ The `artifacts` domain topology of a space: every indexed artifact is a parentless root of one flat level.
pub fn space_index_interaction_topology(config: &SpaceIndexConfig) -> semio_plugin::InteractionTopology {
    let ordered = config.indexed_artifacts.iter().map(|row| semio_plugin::TopologyNode { id: row.id.clone(), granularity: "artifact".into(), parent: None }).collect();
    let mut domains = std::collections::BTreeMap::new();
    domains.insert(SPACE_INDEX_INTERACTION_ARTIFACTS.to_string(), semio_plugin::DomainTopology { ordered });
    semio_plugin::InteractionTopology { domains }
}

pub fn space_index_action(action: &str, args: Option<semio_plugin::UiValue>) -> UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    ActionFactory::new(SPACE_INDEX_CONTROLLER_ID).action(action, args)
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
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
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

//#endregion 🔖️Actions

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `SpaceIndexEditor::Command` — the SOLE dispatch surface for the index editor's own behavior:
    /// the four frozen document mutations, plus the opening/deletion-confirm/directory-relay/presence
    /// commands lane 2-B adds on top (worker-brief tasks 2–3). Row order is the binary variant
    /// ordinal — appending is safe, reordering is a wire-format break.
    pub enum SpaceIndexCommand for SSpaceSnapshot, SSpaceMutation, SpaceIndexConfig, SpaceIndexConfigMutation {
        "createArtifact" as "create-artifact" => create_artifact::CreateArtifact,
        "deleteArtifact" as "delete-artifact" => delete_artifact::DeleteArtifact,
        "renameArtifact" as "rename-artifact" => rename_artifact::RenameArtifact,
        "touchArtifact" as "touch-artifact" => touch_artifact::TouchArtifact,
        "requestDeleteArtifact" as "request-delete-artifact" => request_delete_artifact::RequestDeleteArtifact,
        "openArtifact" as "open-artifact" => open_artifact::OpenArtifact,
        "openArtifactWith" as "open-artifact-with" => open_artifact_with::OpenArtifactWith,
        "foldDirectoryEvents" as "fold-directory-events" => fold_directory_events::FoldDirectoryEvents,
        "presenceHeartbeat" as "presence-heartbeat" => presence_heartbeat::PresenceHeartbeat,
        "inviteMember" as "invite-member" => invite_member::InviteMember,
        "removeMember" as "remove-member" => remove_member::RemoveMember,
        "setVisibility" as "set-visibility" => set_visibility::SetVisibility,
        "copyInviteLink" as "copy-invite-link" => copy_invite_link::CopyInviteLink,
        "requestInviteMember" as "request-invite-member" => request_invite_member::RequestInviteMember,
        "exportDocument" as "export-document" => export_document::ExportDocument,
    }
}
//#endregion 🔖️Commands

//#region 🧵️RetainedCommands
/// 🧵️ Every id this app declares is `Migrated`, so every id needs exactly one proof row joined to a
/// live owned factory — `validate_tool_job_rows` rejects the whole app otherwise
/// (`interactive-job.catalog-incomplete`), which is why an app with migrated ids and no factory is
/// not "slow", it is unconstructable.
const SPACE_INDEX_RETAINED_TOOL_IDS: &[&str] = &[
    "createArtifact",
    "deleteArtifact",
    "renameArtifact",
    "touchArtifact",
    "requestDeleteArtifact",
    "openArtifact",
    "openArtifactWith",
    "foldDirectoryEvents",
    "presenceHeartbeat",
    "inviteMember",
    "removeMember",
    "setVisibility",
    "copyInviteLink",
    "requestInviteMember",
    "exportDocument",
];
const SPACE_INDEX_RETAINED_PAYLOAD_SCHEMA: &str = "s.space.index.tool-command.v1";
const SPACE_INDEX_RETAINED_RAW_BYTES: usize = 128 * 1024;
const SPACE_INDEX_RETAINED_WORK_ITEMS: usize = 1;
const SPACE_INDEX_RETAINED_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
/// 🛣️ Read off each handler's own `Emit`: the four document commands publish `artifact_mutations`,
/// the two directory/presence folds publish `config_mutations`, and every `Effect`-only relay
/// publishes nothing at all.
const SPACE_INDEX_RETAINED_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "createArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "deleteArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "renameArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "touchArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "requestDeleteArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "openArtifact", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "openArtifactWith", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "foldDirectoryEvents", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "presenceHeartbeat", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "inviteMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "removeMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setVisibility", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "copyInviteLink", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "requestInviteMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "exportDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

fn space_index_retained_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(SPACE_INDEX_RETAINED_RAW_BYTES, 64, SPACE_INDEX_RETAINED_WORK_ITEMS as u64, SPACE_INDEX_RETAINED_OUTPUT_BYTES, 7_500)
}

fn space_index_retained_extent(command: &SpaceIndexCommand, _snapshot: &SSpaceSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    SPACE_INDEX_RETAINED_TOOL_IDS.contains(&command.command_id()).then_some(SPACE_INDEX_RETAINED_WORK_ITEMS)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
fn space_index_retained_reduce(
    command: &SpaceIndexCommand,
    snapshot: &SSpaceSnapshot,
    config: &SpaceIndexConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<SpaceIndexEditor>>>,
    operation: &semio_plugin::AppOperationContext,
) -> Result<Emit<SSpaceMutation, SpaceIndexConfigMutation, NoDraftMutation>, Fault> {
    if space_index_retained_extent(command, snapshot, interaction).is_none() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("s.space.index.retained.route"), "the bounded space index reducer rejects an unregistered tool"));
    }
    let mut emit = command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })?;
    if let (SpaceIndexCommand::ExportDocument(_), Some(view)) = (command, context.and_then(|context| context.view_state.as_deref())) {
        emit.effects.push(export_document::notice(view));
    }
    Ok(emit)
}

pub struct SpaceIndexRetainedCommandJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl SpaceIndexRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: SPACE_INDEX_RETAINED_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for SpaceIndexRetainedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<SpaceIndexEditor>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<SpaceIndexEditor>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        SPACE_INDEX_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        space_index_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: SPACE_INDEX_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for SpaceIndexRetainedCommandJobFactory {
    type Owner = semio_plugin::EditorApp<SpaceIndexEditor>;
    const TOOL_IDS: &'static [&'static str] = SPACE_INDEX_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = crate::S_SPACE_INDEX_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = SPACE_INDEX_RETAINED_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 🔖️SpaceIndexEditor
#[derive(Default)]
pub struct SpaceIndexEditor;

impl ArtifactEditor for SpaceIndexEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = SSpaceSnapshot;
    type Mutation = SSpaceMutation;
    type Config = SpaceIndexConfig;
    type ConfigMutation = SpaceIndexConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;

    type Command = SpaceIndexCommand;

    const DIALECT: Dialect = SPACE_INDEX_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = crate::S_SPACE_INDEX_DOCUMENT_SCHEMA;

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SpaceIndexEditor>,
        owner_file: "✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.space.space@1/*#editor",
        artifact_schema: "s.space",
        factory: "SpaceIndexRetainedCommandJobFactory",
        factory_type: SpaceIndexRetainedCommandJobFactory,
        contract: space_index_retained_contract(),
        tools: ["createArtifact", "deleteArtifact", "renameArtifact", "touchArtifact", "requestDeleteArtifact", "openArtifact", "openArtifactWith",
            "foldDirectoryEvents", "presenceHeartbeat", "inviteMember", "removeMember", "setVisibility", "copyInviteLink", "requestInviteMember", "exportDocument"]
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🕰️ History edits replay the document's own mutations through the shared cold issuer, and every Space mutation addresses the whole index as its conflict target.
    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(
        store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>,
        semio_framework_value::RetainedCloneProgress,
    ), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_ordinal_binary_receiving().with_original_target(store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        semio_s_space_core::space_retained_store_preparation::<Self::Snapshot, Self::Mutation>("space-index-artifact-retained", SPACE_INDEX_RETAINED_OUTPUT_BYTES)
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        semio_s_space_core::space_retained_store_preparation::<Self::Config, Self::ConfigMutation>("space-index-config-retained", SPACE_INDEX_RETAINED_OUTPUT_BYTES)
    }

    /// 🧍 Every durable space-index gesture reads local presence on its ephemeral leg, and
    /// `PresenceStore::local_read` fails closed with `presence local read requires a live exact local
    /// retirement owner` while `local_retirement_factory` is `None` — measured inside `s` on
    /// 2026-09-22 as `createArtifact`, `renameArtifact` AND `touchArtifact` all refused with that one
    /// sentence, the refusal that replaced 🪐️space's store-footprint one. A disposer is not a
    /// retirement owner. `Presence = NoPresence` here, so the framework's own `NoPresence`-typed
    /// owners fit exactly, as the sibling 🏠️home editor's bounded `HomePresence` ones do for its real
    /// presence type.
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(SpaceIndexRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !SPACE_INDEX_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "space index command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, SpaceIndexCommand::command_id, SPACE_INDEX_RETAINED_RAW_BYTES, SPACE_INDEX_RETAINED_WORK_ITEMS, false, |request| semio_plugin::retained_command::BoundedArtifactCommandWork::new(tool_id, space_index_retained_reduce, space_index_retained_extent))
    }

    fn reference_birth()->Option<fn()->Result<SSpaceSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(SSpaceSnapshot::default())
    })}

    fn command_id(command: &SpaceIndexCommand) -> &'static str {
        command.command_id()
    }

    /// 🕹️ `artifacts`'s flat `HierarchyProvider::Topology` — one parentless pick target per indexed artifact, so the framework prunes a deleted artifact id out of the selection.
    fn interaction_topology(_doc: &ArtifactView<'_, SSpaceSnapshot>, cfg: &ConfigView<'_, SpaceIndexConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(space_index_interaction_topology(cfg.snapshot))
    }

    fn handle(
        command: &SpaceIndexCommand,
        doc: &ArtifactView<'_, SSpaceSnapshot>,
        cfg: &ConfigView<'_, SpaceIndexConfig>,
        _interaction: &InteractionView<'_>, _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<SSpaceMutation, SpaceIndexConfigMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    /// 🐙️ Ticket 26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-STUDIOS lane 4-F: this bridge was
    /// missing entirely — `ArtifactEditor::command_from_action`'s default impl unconditionally errors
    /// (`app.command.unsupported`), and `dispatch_action`'s final `else` arm (the ONLY path a plain
    /// `onAction`/`handleAction` click — every row button, every toolbar button — reaches an app's own
    /// command through) calls exactly this. Every one of this app's own actions was therefore a dead
    /// click until now: `openArtifact`/`requestDeleteArtifact` (table row buttons), `createArtifact`
    /// (the new `#s-space-create-artifact` toolbar button), the members panel's invite/remove/visibility/
    /// copy-link buttons — all of it. Mirrors `HomeCommand::command_from_action`'s `str_field` idiom
    /// (`🏠️home/…/✏️editor/🦀️.rs`) field-for-field against each command payload struct.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<SpaceIndexCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let str_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let u64_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_f64).map(|value| value as u64);
        match action {
            "createArtifact" => Ok(SpaceIndexCommand::CreateArtifact(create_artifact::CreateArtifact { name: str_field("name").unwrap_or_default(), kind_choice: str_field("kindChoice").or_else(|| str_field("kind_choice")).unwrap_or_default() })),
            "deleteArtifact" => Ok(SpaceIndexCommand::DeleteArtifact(delete_artifact::DeleteArtifact { id: str_field("id").unwrap_or_default() })),
            "renameArtifact" => Ok(SpaceIndexCommand::RenameArtifact(rename_artifact::RenameArtifact { id: str_field("id").unwrap_or_default(), new_name: str_field("newName").or_else(|| str_field("new_name")).unwrap_or_default() })),
            "touchArtifact" => Ok(SpaceIndexCommand::TouchArtifact(touch_artifact::TouchArtifact {
                id: str_field("id").unwrap_or_default(),
                now_ms: u64_field("nowMs").or_else(|| u64_field("now_ms")).unwrap_or_default(),
                actor: str_field("actor").unwrap_or_default(),
            })),
            "requestDeleteArtifact" => Ok(SpaceIndexCommand::RequestDeleteArtifact(request_delete_artifact::RequestDeleteArtifact { id: str_field("id").unwrap_or_default() })),
            "openArtifact" => Ok(SpaceIndexCommand::OpenArtifact(open_artifact::OpenArtifact { id: str_field("id").unwrap_or_default() })),
            "openArtifactWith" => Ok(SpaceIndexCommand::OpenArtifactWith(open_artifact_with::OpenArtifactWith {
                id: str_field("id").unwrap_or_default(),
                role: str_field("role").unwrap_or_default(),
                plugin_id: str_field("pluginId").or_else(|| str_field("plugin_id")).unwrap_or_default(),
                app_id: str_field("appId").or_else(|| str_field("app_id")).unwrap_or_default(),
            })),
            "foldDirectoryEvents" => Ok(SpaceIndexCommand::FoldDirectoryEvents(fold_directory_events::FoldDirectoryEvents { events_json: str_field("eventsJson").or_else(|| str_field("events_json")).unwrap_or_else(|| "[]".into()) })),
            "presenceHeartbeat" => Ok(SpaceIndexCommand::PresenceHeartbeat(presence_heartbeat::PresenceHeartbeat {
                artifact_id: str_field("artifactId").or_else(|| str_field("artifact_id")).unwrap_or_default(),
                actors_csv: str_field("actorsCsv").or_else(|| str_field("actors_csv")).unwrap_or_default(),
            })),
            "inviteMember" => Ok(SpaceIndexCommand::InviteMember(invite_member::InviteMember { email: str_field("email").unwrap_or_default(), role: str_field("role").unwrap_or_default() })),
            "removeMember" => Ok(SpaceIndexCommand::RemoveMember(remove_member::RemoveMember { user_id: str_field("userId").or_else(|| str_field("user_id")).unwrap_or_default() })),
            "setVisibility" => Ok(SpaceIndexCommand::SetVisibility(set_visibility::SetVisibility { visibility: str_field("visibility").unwrap_or_default() })),
            "copyInviteLink" => Ok(SpaceIndexCommand::CopyInviteLink(copy_invite_link::CopyInviteLink { role: str_field("role").unwrap_or_default(), ttl_secs: u64_field("ttlSecs").or_else(|| u64_field("ttl_secs")).unwrap_or(0) })),
            "requestInviteMember" => Ok(SpaceIndexCommand::RequestInviteMember(request_invite_member::RequestInviteMember {})),
            "exportDocument" => Ok(SpaceIndexCommand::ExportDocument(export_document::ExportDocument { format: str_field("format").unwrap_or_else(|| "json".into()) })),
            other => Err(Fault::new(FaultOrigin::App, FaultCode::new("s.space.unhandled-action"), format!("space index: unhandled action id {other}"))),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, SSpaceSnapshot>, cfg: &ConfigView<'_, SpaceIndexConfig>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        match body_key {
            main::BODY_KEY => Ok(built_to_component_tree(main::render(doc.snapshot, cfg.snapshot, view_state)?)),
            artifact_panel::SPACE_INDEX_BODY_ARTIFACT => Ok(built_to_component_tree(artifact_panel::render(cfg.snapshot, semio_plugin::resolve_labels::<crate::standards::v1::subsets::any::schema::snapshot::SpaceIndexTableLabels>(view_state), &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::SPACE_INDEX_BODY_ARTIFACT))?)),
            members_panel::SPACE_INDEX_BODY_MEMBERS => Ok(built_to_component_tree(members_panel::render(cfg.snapshot, &semio_plugin::TreeWindows::for_body(view_state, members_panel::SPACE_INDEX_BODY_MEMBERS))?)),
            _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️SpaceIndexEditor

//#region 🔖️Manifest
pub fn create_space_index_editor() -> semio_plugin::AppDefinition {
    Editor::builder(SPACE_INDEX_DIALECT)
        .document(["semio", "s", "space", "index"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("layout-grid")
        .mode_def(edit::definition())
        .default_mode_id(edit::SPACE_INDEX_MODE_EDIT)
        .window_kind_def(main::definition())
        .panel_tab_def(artifact_panel::definition())
        .panel_tab_def(members_panel::definition())
        .default_layout(edit::layout())
        .app_command("createArtifact", LocalizedLabel::native("Create Artifact", "Artefakt erstellen"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("deleteArtifact", LocalizedLabel::native("Delete Artifact", "Artefakt löschen"), "document", semio_plugin::ActionKind::Mutation)
        .action_destructive("deleteArtifact")
        .app_command("renameArtifact", LocalizedLabel::native("Rename Artifact", "Artefakt umbenennen"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("touchArtifact", LocalizedLabel::native("Touch Artifact", "Artefakt aktualisieren"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("requestDeleteArtifact", LocalizedLabel::native("Delete Artifact…", "Artefakt löschen…"), "document", semio_plugin::ActionKind::Shell)
        .app_command("openArtifact", LocalizedLabel::native("Open Artifact", "Artefakt öffnen"), "document", semio_plugin::ActionKind::Shell)
        .app_command("openArtifactWith", LocalizedLabel::native("Open Artifact With…", "Artefakt öffnen mit…"), "document", semio_plugin::ActionKind::Shell)
        .app_command("inviteMember", LocalizedLabel::native("Invite Member (Submit)", "Mitglied einladen (Absenden)"), "users", semio_plugin::ActionKind::Shell)
        .app_command("requestInviteMember", LocalizedLabel::native("Invite Member…", "Mitglied einladen…"), "users", semio_plugin::ActionKind::Shell)
        .app_command("removeMember", LocalizedLabel::native("Remove Member", "Mitglied entfernen"), "users", semio_plugin::ActionKind::Shell)
        .app_command("setVisibility", LocalizedLabel::native("Set Visibility", "Sichtbarkeit festlegen"), "users", semio_plugin::ActionKind::Shell)
        .app_command("copyInviteLink", LocalizedLabel::native("Copy Invite Link", "Einladungslink kopieren"), "users", semio_plugin::ActionKind::Shell)
        .app_command("exportDocument", LocalizedLabel::native("Export Artifact Index…", "Artefaktindex exportieren…"), "document", semio_plugin::ActionKind::Shell)
        .command_args("exportDocument", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), export_document::export_options()).required().default_value(&"json")])
        .view_action("foldDirectoryEvents", LocalizedLabel::native("Fold Directory Events", "Verzeichnisereignisse übernehmen"))
        .view_action("presenceHeartbeat", LocalizedLabel::native("Presence Heartbeat", "Präsenz-Heartbeat"))
        .interaction(semio_plugin::InteractionDefinition {
            id: SPACE_INDEX_INTERACTION_ARTIFACTS.into(),
            label: LocalizedLabel::native("Artifacts", "Artefakte"),
            granularities: vec![semio_plugin::GranularityDefinition { id: "artifact".into(), label: LocalizedLabel::native("Artifact", "Artefakt"), icon_id: "file".into() }],
            hierarchy: semio_plugin::HierarchyProvider::Topology,
            hover: semio_plugin::HoverSpec::default(),
            selection: semio_plugin::SelectionSpec { modes: vec![semio_plugin::SelectionMode::Single, semio_plugin::SelectionMode::Multiple], methods: vec![semio_plugin::SelectionMethod::Pick], merges: vec![semio_plugin::MergeMode::Replace], transitive: false, broadcast: true },
        })
        .interactive_jobs(InteractiveJobClassification::Migrated)
        .action_interactive_job("exportDocument", InteractiveJobClassification::Migrated)
        .action_describe("exportDocument", LocalizedLabel::native("Writes the artifact index of this space (not the artifacts' contents) to a downloaded JSON, text or ZIP file.", "Schreibt den Artefaktindex dieses Space (nicht die Inhalte der Artefakte) in eine heruntergeladene JSON-, Text- oder ZIP-Datei."))
        .action_interactive_job("createArtifact", InteractiveJobClassification::Migrated)
        .action_interactive_job("deleteArtifact", InteractiveJobClassification::Migrated)
        .action_interactive_job("renameArtifact", InteractiveJobClassification::Migrated)
        .action_interactive_job("touchArtifact", InteractiveJobClassification::Migrated)
        .action_interactive_job("requestDeleteArtifact", InteractiveJobClassification::Migrated)
        .action_destructive("requestDeleteArtifact")
        .action_interactive_job("openArtifact", InteractiveJobClassification::Migrated)
        .action_interactive_job("openArtifactWith", InteractiveJobClassification::Migrated)
        .action_interactive_job("inviteMember", InteractiveJobClassification::Migrated)
        .action_interactive_job("requestInviteMember", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeMember", InteractiveJobClassification::Migrated)
        .action_destructive("removeMember")
        .action_interactive_job("setVisibility", InteractiveJobClassification::Migrated)
        .action_interactive_job("copyInviteLink", InteractiveJobClassification::Migrated)
        .action_interactive_job("foldDirectoryEvents", InteractiveJobClassification::Migrated)
        .action_interactive_job("presenceHeartbeat", InteractiveJobClassification::Migrated)
        .command_args(
            "createArtifact",
            vec![ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).required(), ActionArgDef::artifact_kind("kindChoice", LocalizedLabel::native("Kind", "Art"), vec![semio_plugin::AppRole::Editor]).required()],
        )
        .dialog(
            DialogDefinition::new("createArtifact", LocalizedLabel::native("Create Artifact", "Artefakt erstellen"), ActionRef::new("createArtifact"))
                .args(vec![ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).required(), ActionArgDef::artifact_kind("kindChoice", LocalizedLabel::native("Kind", "Art"), vec![semio_plugin::AppRole::Editor]).required()])
                .submit_label(LocalizedLabel::native("Create", "Erstellen")),
        )
        .dialog(
            DialogDefinition::new("deleteArtifact", LocalizedLabel::native("Delete Artifact?", "Artefakt löschen?"), ActionRef::new("deleteArtifact"))
                .body(LocalizedLabel::native("This removes the artifact from the space. This cannot be undone.", "Dies entfernt das Artefakt aus dem Space. Dies kann nicht rückgängig gemacht werden."))
                .submit_label(LocalizedLabel::native("Delete", "Löschen")),
        )
        .dialog(
            DialogDefinition::new("inviteMember", LocalizedLabel::native("Invite Member", "Mitglied einladen"), ActionRef::new("inviteMember"))
                .args(vec![
                    ActionArgDef::text("email", LocalizedLabel::native("Email", "E-Mail")).required(),
                    ActionArgDef::select("role", LocalizedLabel::native("Role", "Rolle"), vec![ActionArgOption::new("author", LocalizedLabel::native("Author", "Autor")), ActionArgOption::new("spectator", LocalizedLabel::native("Spectator", "Betrachter"))]).default_value(&"spectator").required(),
                ])
                .submit_label(LocalizedLabel::native("Invite", "Einladen")),
        )
        .action_describe("createArtifact", LocalizedLabel::native("Creates a new artifact of the chosen kind with the given name in this space; without a name or kind it opens the Create Artifact dialog.", "Erstellt in diesem Space ein neues Artefakt der gewählten Art mit dem angegebenen Namen; ohne Namen oder Art öffnet es den Dialog Artefakt erstellen."))
        .action_describe("deleteArtifact", LocalizedLabel::native("Removes one artifact by id from this space's index for every member.", "Entfernt ein Artefakt anhand seiner Id für alle Mitglieder aus dem Index dieses Space."))
        .action_describe("renameArtifact", LocalizedLabel::native("Renames one artifact of this space's index by id.", "Benennt ein Artefakt im Index dieses Space anhand seiner Id um."))
        .action_describe("touchArtifact", LocalizedLabel::native("Records that an actor opened or edited one artifact at the given time, updating its last-touched entry in the index.", "Hält fest, dass ein Akteur ein Artefakt zum angegebenen Zeitpunkt geöffnet oder bearbeitet hat, und aktualisiert dessen Zuletzt-berührt-Eintrag im Index."))
        .action_describe("requestDeleteArtifact", LocalizedLabel::native("Opens the confirmation dialog for deleting one artifact; confirming it deletes the artifact for every member.", "Öffnet den Bestätigungsdialog zum Löschen eines Artefakts; die Bestätigung löscht es für alle Mitglieder."))
        .action_describe("openArtifact", LocalizedLabel::native("Opens one artifact of this space with the user's preferred app for its kind.", "Öffnet ein Artefakt dieses Space mit der bevorzugten App des Nutzers für seine Art."))
        .action_describe("openArtifactWith", LocalizedLabel::native("Opens one artifact of this space with an explicitly chosen app and role (editor or viewer).", "Öffnet ein Artefakt dieses Space mit einer ausdrücklich gewählten App und Rolle (Editor oder Betrachter)."))
        .action_describe("inviteMember", LocalizedLabel::native("Invites a person to this space on the hub by email with the given role.", "Lädt eine Person per E-Mail mit der angegebenen Rolle auf dem Hub in diesen Space ein."))
        .action_describe("requestInviteMember", LocalizedLabel::native("Opens the Invite Member dialog (email and role) for this space.", "Öffnet für diesen Space den Dialog Mitglied einladen (E-Mail und Rolle)."))
        .action_describe("removeMember", LocalizedLabel::native("Removes one member from this space on the hub; they lose access to its artifacts.", "Entfernt ein Mitglied auf dem Hub aus diesem Space; es verliert den Zugriff auf dessen Artefakte."))
        .action_describe("setVisibility", LocalizedLabel::native("Sets who can find this space on the hub (such as private or public).", "Legt fest, wer diesen Space auf dem Hub finden kann (etwa privat oder öffentlich)."))
        .action_describe("copyInviteLink", LocalizedLabel::native("Asks the hub to mint an invite link with the given role for this space and copies it to the clipboard.", "Lässt den Hub einen Einladungslink mit der angegebenen Rolle für diesen Space erzeugen und kopiert ihn in die Zwischenablage."))
        .action_audience("foldDirectoryEvents", semio_plugin::CapabilityAudience::Chrome)
        .action_audience("presenceHeartbeat", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
//#endregion 🧪️UnitTests
