//! 🕹️ Jack play app: the `TrinityJackPlayApp` editor and its `ArtifactEditor` implementation.

use super::*;
use semio_framework_2d_compute::EngineHandles;
use crate::editor::jack::commands;
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneBirthDemand, RetainedCloneGrant, RetainedCloneProgress}};
use store::os_store::{ArtifactOperationWire, ColdMutationApplyFactory, document_store_owners::{
    DocumentStoreOwners, DocumentStoreOwnersAdmissionError, bounded_artifact_store_owners_shared_semantic_source_demands,
    bounded_artifact_store_owners_with_shared_semantic_preparation,
}};

type JackDocumentPreparation = ColdMutationApplyFactory<JackSnapshot, TrinityGraphMutation>;
const JACK_DOCUMENT_PREPARATION_CHILDREN: RetainedCloneBirthDemand = RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 };

//#region 🔖️TrinityJackPlayApp
/// 🔱️ Trinity Jack play app — a jack-query editor over a live {@link JackSnapshot} projection.
#[derive(Default)]
pub struct TrinityJackPlayApp<C:crate::standards::v1::subsets::any::schema::composition::JackComposition>(pub(super) std::marker::PhantomData<C>);

impl<C:crate::standards::v1::subsets::any::schema::composition::JackComposition> ArtifactEditor for TrinityJackPlayApp<C> {
    /// 🧩️ The authored composition supplies the actual roster for its selected content behavior.
    type Members = C::Members;
    type Snapshot = JackSnapshot;
    type Mutation = TrinityGraphMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;

    type Command = TrinityJackCommand;

    const DIALECT: Dialect = TRINITY_JACK_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::standards::v1::subsets::any::schema::snapshot::jack_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::standards::v1::subsets::any::schema::snapshot::jack_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = TRINITY_GRAPH_SCHEMA;

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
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

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<JackEditorWindowTransientOwner>()?;
        crate::editor::jack::transient::register_results_window(registry)
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        crate::editor::jack::window_config::register(registry)
    }

    fn retained_window_transient_target<'a>(command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let requested = match command {
            TrinityJackCommand::RunQuery { results_window_id, .. } | TrinityJackCommand::LoadExampleQuery { results_window_id, .. } => results_window_id,
            _ => return Ok(None),
        };
        let kind = TRINITY_JACK_PLAY_WINDOW_RESULTS;
        if !requested.is_empty() {
            return Ok(Some((requested, kind)));
        }
        let view = view.ok_or_else(|| Fault::from("Jack query execution requires an attached results window"))?;
        let results = || view.window_instances.iter().filter(|window| window.window_kind_id == kind);
        let addressed = view.window_id.as_ref().and_then(|id| results().find(|window| window.id == *id));
        let focused = view.focused_window_id.as_ref().and_then(|id| results().find(|window| window.id == *id));
        if let Some(window) = addressed.or(focused) {
            return Ok(Some((&window.id, kind)));
        }
        let mut attached = results();
        let refusal = |label: LocalizedLabel| Fault::from(label.resolve(view.terminology, view.locale).to_string());
        match (attached.next(), attached.next()) {
            (Some(window), None) => Ok(Some((&window.id, kind))),
            (None, _) => Err(refusal(LocalizedLabel::native("Open a results window to run the Jack query.", "Öffnen Sie ein Ergebnisfenster, um die Jack-Abfrage auszuführen."))),
            _ => Err(refusal(LocalizedLabel::native("Focus a results window or enter its ID to run the Jack query.", "Wählen Sie ein Ergebnisfenster aus oder geben Sie seine ID ein, um die Jack-Abfrage auszuführen."))),
        }
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        const OWNER_FILE: &str = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.trinity.jack@1/*#editor";
        let config_contract = ToolExecutionContract::bounded_first_step(8_192, 64, 64, 16_384, 7_500);
        let query_contract = commands::query::job::JACK_QUERY_EXECUTION_CONTRACT;
        let mut proofs = Vec::new();
        for tool in JACK_RETAINED_WINDOW_CONFIG_TOOL_IDS {
            proofs.push(
                semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackRetainedWindowConfigJobFactory", tool, TRINITY_GRAPH_SCHEMA, config_contract)
                    .with_factory_type::<EditorApp<Self>, JackRetainedWindowConfigJobFactory<C>>(),
            );
        }
        for tool in JACK_RETAINED_DOCUMENT_TOOL_IDS {
            proofs.push(
                semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackRetainedDocumentJobFactory", tool, TRINITY_GRAPH_SCHEMA, ToolExecutionContract::bounded_first_step(32_768, 64, 64, 262_144, 7_500))
                    .with_factory_type::<EditorApp<Self>, JackRetainedDocumentJobFactory<C>>(),
            );
        }
        proofs.push(
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackRetainedTransientJobFactory", "textSelect", TRINITY_GRAPH_SCHEMA, config_contract)
                .with_factory_type::<EditorApp<Self>, JackRetainedTransientJobFactory<C>>(),
        );
        for tool in commands::query::job::graph_edit::JACK_GRAPH_EDIT_TOOL_IDS {
            proofs.push(
                semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackGraphEditJobFactory", tool, TRINITY_GRAPH_SCHEMA, commands::query::job::graph_edit::JACK_GRAPH_EDIT_EXECUTION_CONTRACT)
                    .with_factory_type::<EditorApp<Self>, commands::query::job::graph_edit::JackGraphEditJobFactory<C>>(),
            );
        }
        for tool in commands::query::job::JACK_QUERY_TOOL_IDS {
            proofs.push(
                semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackQueryJobFactory", tool, TRINITY_GRAPH_SCHEMA, query_contract)
                    .with_factory_type::<EditorApp<Self>, commands::query::job::JackQueryJobFactory<C>>(),
            );
        }
        proofs.push(
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "JackGraphImportJobFactory", "importGraph", TRINITY_GRAPH_SCHEMA, commands::query::job::graph_edit::JACK_GRAPH_IMPORT_EXECUTION_CONTRACT)
                .with_factory_type::<EditorApp<Self>, commands::query::job::graph_edit::JackGraphImportJobFactory<C>>(),
        );
        proofs
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(JackRetainedWindowConfigJobFactory::<C>::new(&controller))?;
        registry.register(JackRetainedTransientJobFactory::<C>::new(&controller))?;
        registry.register(JackRetainedDocumentJobFactory::<C>::new(&controller))?;
        registry.register(commands::query::job::graph_edit::JackGraphEditJobFactory::<C>::new(&controller))?;
        registry.register(commands::query::job::graph_edit::JackGraphImportJobFactory::<C>::new(&controller))?;
        registry.register(commands::query::job::JackQueryJobFactory::<C>::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if commands::query::job::JACK_QUERY_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return commands::query::job::build_job::<C>(request, output, cx);
        }
        if commands::query::job::graph_edit::JACK_GRAPH_EDIT_TOOL_IDS.contains(&original.tool_id.as_str()) || commands::query::job::graph_edit::JACK_GRAPH_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return commands::query::job::graph_edit::build_job::<C>(request, output, cx);
        }
        if JACK_RETAINED_TRANSIENT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            if Self::command_id(&original.command) != original.tool_id {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Jack command does not match its exact registered tool").into());
            }
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, TrinityJackPlayApp::<C>::command_id, JACK_RETAINED_RAW_BYTES, JACK_RETAINED_WORK_ITEMS, false, |_request| JackEditorWindowTransientCommandWork { consumed: false });
        }
        let tool_id = Self::command_id(&original.command);
        if JACK_RETAINED_DOCUMENT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            if tool_id != original.tool_id {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Jack command does not match its exact registered tool").into());
            }
            if jack_retained_document_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the jack command exceeds the capacity of one bounded edit").into());
            }
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, TrinityJackPlayApp::<C>::command_id, JACK_RETAINED_DOCUMENT_RAW_BYTES, JACK_RETAINED_WORK_ITEMS, false, |_request| BoundedArtifactCommandWork::new(tool_id, jack_retained_document_reduce, jack_retained_document_extent));
        }
        if JACK_RETAINED_WINDOW_CONFIG_TOOL_IDS.contains(&original.tool_id.as_str()) {
            if tool_id != original.tool_id {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Jack command does not match its exact registered tool").into());
            }
            if jack_retained_window_config_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the jack command exceeds the capacity of one bounded edit").into());
            }
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, TrinityJackPlayApp::<C>::command_id, JACK_RETAINED_RAW_BYTES, JACK_RETAINED_WORK_ITEMS, false, |_request| BoundedArtifactCommandWork::new(tool_id, jack_retained_window_config_reduce, jack_retained_window_config_extent));
        }
        Ok(false)
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(crate::standards::v1::subsets::any::schema::host::jack_envelope_decode_owner_bundle())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn document_store_owners_source_demands() -> Result<RetirementDemand, ValueError> {
        bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, JackDocumentPreparation>(JACK_DOCUMENT_PREPARATION_CHILDREN, 0)
    }

    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(bounded_artifact_store_owners_with_shared_semantic_preparation(grant, JACK_DOCUMENT_PREPARATION_CHILDREN, 0, JackDocumentPreparation::default).map(|(mut owners, progress)| {
            owners.operation_wire = <Self::Mutation as store::os_store::ArtifactPersistedOperation>::install_persisted_receiving(ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest()).with_original_target(store::os_store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn owned_mutation_batch_birth_bytes() -> Option<usize> {
        Some(store::MemberStoreOwnedBatch::scaffold_byte_demand::<Self::Mutation>())
    }

    fn admit_owned_mutation_batch(
        values: &mut Option<Vec<Self::Mutation>>,
        grant: RetainedCloneGrant,
    ) -> Result<Option<(store::MemberStoreOwnedBatch, RetainedCloneProgress)>, ValueError> {
        store::MemberStoreOwnedBatch::admit(values, grant)
    }

    /// ⏯️ Builds the reorganize tool's layout run over the run's base (`ToolRunDefinition.runJob`); resumed from the
    /// ledger's checkpoint and provisional moves on a settings change.
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != edit::tools::reorganize::TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let content = C::bind(&request.snapshot, &request.children)?;
        edit::tools::reorganize::build_job(request.identity, &content, request.checkpoint, request.member_ops).map(Some)
    }

    /// 📢️ The localized notices of the editor's own refusal codes (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        crate::standards::v1::subsets::any::schema::content::jack_fault_notices()
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
        C::genesis_child_pack(snapshot, slot, child_id)
    }

    fn reference_birth()->Option<fn()->Result<JackSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(C::initial_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(jack_io())
    }

    /// 🔌️ `"graph:out"` fans the live query-graph projection out to other graph-consuming workflow
    /// nodes, in addition to the implicit `"artifact:out"` — both encode the same `JackSnapshot` pack.
    fn export_media(port: &str, doc: &ArtifactView<'_, JackSnapshot>) -> Result<Media, MediaError> {
        match port {
            "graph:out" | "artifact:out" => {
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Trinity }, payload: MediaPayload::Structured { schema: TRINITY_GRAPH_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🏷️ Maps each `TrinityJackCommand` variant back to the action id it was declared under in
    /// `create_trinity_jack_app`.
    /// 🎯️ Host-action bridge into the closed `TrinityJackCommand` enum — see `args_bridge`.
    fn command_from_action(action: &str, args: &mut Option<semio_plugin::DslValue>, original_fault:&mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault)=original_fault.take(){return Err(fault)}
        args_bridge::command_from_action(action, args.as_ref())
    }

    /// 📥️ A graph file arrives as one base64 payload.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importGraph" { commands::graph_files::JACK_GRAPH_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<TrinityJackCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, jack_command_maximum_raw_bytes))
    }

    fn command_id(command: &TrinityJackCommand) -> &'static str {
        match command {
            TrinityJackCommand::LoadDocumentJson { .. } => "loadDocumentJson",
            TrinityJackCommand::DeleteSelection => "deleteSelection",
            TrinityJackCommand::PatchNodes { .. } => "patchNodes",
            TrinityJackCommand::RunQuery { .. } => "runQuery",
            TrinityJackCommand::LoadExampleQuery { .. } => "loadExampleQuery",
            TrinityJackCommand::SetActiveExample { .. } => "setActiveExample",
            TrinityJackCommand::SetViewport { .. } => "nodeGraphViewport",
            TrinityJackCommand::TextEdit { .. } => "textEdit",
            TrinityJackCommand::TextSelect { .. } => "textSelect",
            TrinityJackCommand::FormatDocument => "formatDocument",
            TrinityJackCommand::SetLodMode { .. } => "setLodMode",
            TrinityJackCommand::ExportGraph { .. } => "exportGraph",
            TrinityJackCommand::ImportGraphRequest => "importGraphRequest",
            TrinityJackCommand::ImportGraph { .. } => "importGraph",
        }
    }

    fn handle(
        command: &TrinityJackCommand,
        doc: &ArtifactView<'_, JackSnapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<TrinityGraphMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        let snapshot = doc.snapshot;
        Ok(match command {
            TrinityJackCommand::LoadDocumentJson { json } => commands::load_document_json::load_document_json(json),
            TrinityJackCommand::DeleteSelection | TrinityJackCommand::PatchNodes { .. } => return Err(Fault::from("graph edits require their retained operation owner")),
            TrinityJackCommand::RunQuery { .. } | TrinityJackCommand::LoadExampleQuery { .. } => return Err(Fault::from("query execution requires its retained operation owner")),
            TrinityJackCommand::SetActiveExample { example_id } => commands::set_active_example::set_active_example::<C>(example_id),
            TrinityJackCommand::SetViewport { viewport, .. } => return commands::set_viewport::set_viewport(viewport, view_state),
            TrinityJackCommand::TextEdit { text } => commands::text_edit::text_edit(text)?,
            TrinityJackCommand::TextSelect { .. } => return Err(Fault::from("text selection requires its retained transient operation owner")),
            TrinityJackCommand::FormatDocument => commands::format_document::format_document(&snapshot.query),
            TrinityJackCommand::SetLodMode { value } => return commands::set_lod_mode::set_lod_mode(value, view_state),
            TrinityJackCommand::ExportGraph { format } => commands::graph_files::export_graph::<C>(format, snapshot, &doc.children, view_state)?,
            TrinityJackCommand::ImportGraphRequest => commands::graph_files::import_graph_request(),
            TrinityJackCommand::ImportGraph { .. } => return Err(Fault::from("graph edits require their retained operation owner")),
        })
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, JackSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let snapshot = doc.snapshot;
        let labels = semio_plugin::resolve_labels::<crate::editor::jack::terminology::TrinityJackLabels>(view_state);
        let content = || C::bind(snapshot, &doc.children).map_err(|fault| semio_plugin::PluginAssemblyError::new("trinity.jack.content", fault.message));
        let root = match body_key {
            TRINITY_JACK_PLAY_BODY_GRAPH => edit::windows::graph::render(TRINITY_JACK_PLAY_SURFACE_GRAPH, TRINITY_JACK_PLAY_CONTROLLER_ID, snapshot, &content()?, crate::editor::jack::window_config::current(cfg), view_state.locale),
            TRINITY_JACK_PLAY_BODY_EDITOR => edit::windows::editor::render(TRINITY_JACK_PLAY_SURFACE_EDITOR, TRINITY_JACK_PLAY_CONTROLLER_ID, snapshot, &graph_from_document::<C>(snapshot,&doc.children)?, None, view_state.locale),
            TRINITY_JACK_PLAY_BODY_RESULTS => edit::windows::results::render(TRINITY_JACK_PLAY_SURFACE_RESULTS, TRINITY_JACK_PLAY_CONTROLLER_ID, None, None, view_state.locale),
            TRINITY_JACK_PLAY_BODY_ARTIFACT => crate::editor::jack::panels::document::render(&content()?, cfg.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, TRINITY_JACK_PLAY_BODY_ARTIFACT)),
            TRINITY_JACK_PLAY_BODY_CATALOGUE => crate::editor::jack::panels::catalogue::render(labels, &semio_plugin::TreeWindows::for_body(view_state, TRINITY_JACK_PLAY_BODY_CATALOGUE)),
            TRINITY_JACK_PLAY_BODY_INSPECTION => crate::editor::jack::panels::inspection::render(),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("trinity.body.label", "the fixed Trinity body label exceeds its UI bound")),
        }?;
        Ok(semio_plugin::built_to_component_tree(root))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, JackSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        if body_key == TRINITY_JACK_PLAY_BODY_RESULTS {
            let result = transient.window::<JackResultsWindowTransientOwner>();
            let root = edit::windows::results::render(TRINITY_JACK_PLAY_SURFACE_RESULTS, TRINITY_JACK_PLAY_CONTROLLER_ID, result.and_then(|state| state.result.as_ref()), result.and_then(|state| state.query_error.as_deref()), view_state.locale)?;
            return Ok(semio_plugin::built_to_component_tree(root));
        }
        if body_key == TRINITY_JACK_PLAY_BODY_EDITOR {
            let selection = transient.window::<JackEditorWindowTransientOwner>().and_then(|window| window.selection.as_ref());
            let root = edit::windows::editor::render(TRINITY_JACK_PLAY_SURFACE_EDITOR, TRINITY_JACK_PLAY_CONTROLLER_ID, doc.snapshot, &graph_from_document::<C>(doc.snapshot,&doc.children)?, selection, view_state.locale)?;
            return Ok(semio_plugin::built_to_component_tree(root));
        }
        Self::render(body_key, doc, cfg, view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn window_measures(_doc: &ArtifactView<'_, JackSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Some(window) = crate::editor::jack::window_config::current(cfg) else { return HashMap::new() };
        HashMap::from([(window_id.to_string(), vec![edit::windows::graph::trinity_lod_measure(window_id, &window.lod_mode, jack_window_action)])])
    }

    fn context_menu(request: &ContextMenuRequest, _doc: &ArtifactView<'_, JackSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        use semio_plugin::{node_graph_delete_selection_spec, selection_domains_from_surface, Menu, NodeGraphDeleteDispatch};

        let (nodes, edges) = selection_domains_from_surface(request.surface.as_ref(), &[], &[]);
        let menu = Menu::of(registry, view_state).action("runQuery").command("formatDocument").group("mode", |m| m.command("setActiveExample")).group("open", |m| m.action("loadExampleQuery"));
        menu.item(node_graph_delete_selection_spec(semio_plugin::delete_selection().resolve(view_state.terminology, view_state.locale), view_state, &nodes, &edges, NodeGraphDeleteDispatch::Direct)).build()
    }

    /// 🕹️ Domain "ast" topology: every snapshot node is a `TopologyNode`, parented by the source node
    /// of its first incoming connection (roots — nodes with no incoming edge — get `parent: None`).
    /// `MergeMode::Range` is not declared for this domain, so `ordered`'s sequence need not be a strict
    /// pre-order — `descendant_closure`/`ancestors` only need the (id, parent) pairs, not list order.
    fn interaction_topology(doc: &ArtifactView<'_, JackSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 let raw=C::bind(doc.snapshot,&doc.children).map_err(|fault|semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,fault.message))?;
 let mut parent_of=std::collections::BTreeMap::new();
 for index in 0..semio_s_artifact_trinity_jack_graph_query::JackGraphQuery::edge_count(&raw){if let Some(edge)=semio_s_artifact_trinity_jack_graph_query::JackGraphQuery::edge(&raw,index){parent_of.entry(edge.target.to_string()).or_insert_with(||edge.source.to_string());}}
 let ordered=(0..semio_s_artifact_trinity_jack_graph_query::JackGraphQuery::node_count(&raw)).filter_map(|index|semio_s_artifact_trinity_jack_graph_query::JackGraphQuery::node_id(&raw,index)).map(|id|TopologyNode{id:id.to_string(),granularity:"node".into(),parent:parent_of.get(id).cloned()}).collect();
 let mut domains=std::collections::BTreeMap::new();domains.insert("ast".into(),DomainTopology{ordered});Ok(InteractionTopology{domains})
 }
}
//#endregion 🔖️TrinityJackPlayApp

/// 📏️ The wire ceiling of one command: the file payload for `importGraph`, one bounded edit for every other verb.
fn jack_command_maximum_raw_bytes(command: &TrinityJackCommand) -> usize {
    match command {
        TrinityJackCommand::ImportGraph { .. } => commands::query::job::graph_edit::JACK_GRAPH_IMPORT_EXECUTION_CONTRACT.max_raw_wire_bytes,
        TrinityJackCommand::RunQuery { .. } | TrinityJackCommand::LoadExampleQuery { .. } => commands::query::job::JACK_QUERY_EXECUTION_CONTRACT.max_raw_wire_bytes,
        TrinityJackCommand::SetViewport { .. } | TrinityJackCommand::SetLodMode { .. } | TrinityJackCommand::TextSelect { .. } => JACK_RETAINED_RAW_BYTES,
        _ => JACK_RETAINED_DOCUMENT_RAW_BYTES,
    }
}
