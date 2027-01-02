//! 🕹️ Rewriting play app: the `TrinityRewritingPlayApp` editor and its `ArtifactEditor` implementation.

use super::*;
use semio_framework_2d_compute::EngineHandles;
use crate::editor::rewriting::window_config;
use crate::editor::rewriting::modes::edit;
use crate::editor::rewriting::canvases::{PreviewCanvas, RuleCanvas};
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::preview::owner::RewritingInstanceOwner;
use crate::editor::rewriting::preview::run;
use crate::editor::rewriting::preview::PreviewStore;
use crate::standards::v1::subsets::any::content::{composed, read};
use semio_s_artifact_trinity_rewriting_inferences::rule_media::{encode_invocation_value, RewriteInvocation};
use super::retained_document_commands::reduce;

const RULE_OUTPUT: &str = "rule:out";

//#region 🔖️TrinityRewritingPlayApp
/// ♻️ Trinity Rewriting play app — a parametric-rewriting editor over a {@link RewritingSnapshot} projection.
#[derive(Default)]
pub struct TrinityRewritingPlayApp;

/// 🧾️ The registration row of one verb that edits the working graph child.
fn resumable_proof<F: semio_plugin::ArtifactOwnedToolJobFactory<Owner = EditorApp<TrinityRewritingPlayApp>>>(factory: &'static str, tool: &'static str, raw_bytes: usize) -> semio_plugin::ArtifactBoundedFirstStepProof {
    semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<TrinityRewritingPlayApp>>(
        "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        "s.trinity.rewriting@1/*#editor",
        factory,
        tool,
        REWRITE_RULE_SCHEMA,
        rewriting_child_edit_contract(raw_bytes),
    )
    .with_factory_type::<EditorApp<TrinityRewritingPlayApp>, F>()
}

impl ArtifactEditor for TrinityRewritingPlayApp {
    /// 🧩️ The roster the composed `s.stdio.semio` `workingGraph` child opens through (design §20.15).
    type Members = semio_s_artifact_stdio_semio_graph_member::SemioGraphMember;
    type Snapshot = RewritingSnapshot;
    type Mutation = RewriteRuleMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = TrinityRewritingCommand;

    const DIALECT: Dialect = TRINITY_REWRITING_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::standards::v1::subsets::any::schema::snapshot::rewriting_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::standards::v1::subsets::any::schema::snapshot::rewriting_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;

    fn owned_mutation_batch_birth_bytes() -> Option<usize> {
        Some(store::MemberStoreOwnedBatch::scaffold_byte_demand::<RewriteRuleMutation>())
    }

    fn admit_owned_mutation_batch(values: &mut Option<Vec<Self::Mutation>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(store::MemberStoreOwnedBatch, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        store::MemberStoreOwnedBatch::admit(values, grant)
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::binary::mutations::build_document_store_owners(grant))
    }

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
    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }
    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let documents = REWRITING_DOCUMENT_TOOL_IDS.iter().map(|tool| {
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(
                "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                "s.trinity.rewriting@1/*#editor",
                "RewritingDocumentJobFactory",
                tool,
                REWRITE_RULE_SCHEMA,
                semio_framework::ToolExecutionContract::bounded_first_step(32_768, 64, 1, 262_144, 7_500),
            )
            .with_factory_type::<EditorApp<Self>, RewritingDocumentJobFactory>()
        });
        crate::editor::rewriting::window_job::TOOL_IDS
            .iter()
            .map(|tool| {
                semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(
                    "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🎚️config/🧵️job/🦀️.rs",
                    "s.trinity.rewriting@1/*#editor",
                    "RewritingWindowConfigJobFactory",
                    tool,
                    REWRITE_RULE_SCHEMA,
                    crate::editor::rewriting::window_job::contract(),
                )
                .with_factory_type::<EditorApp<Self>, crate::editor::rewriting::window_job::RewritingWindowConfigJobFactory>()
            })
            .chain(documents)
            .chain(REWRITING_CHILD_EDIT_TOOL_IDS.iter().map(|tool| resumable_proof::<RewritingChildEditJobFactory>("RewritingChildEditJobFactory", tool, REWRITING_DOCUMENT_RAW_BYTES)))
            .chain(REWRITING_IMPORT_TOOL_IDS.iter().map(|tool| resumable_proof::<RewritingImportJobFactory>("RewritingImportJobFactory", tool, REWRITING_IMPORT_RAW_BYTES)))
            .chain(REWRITING_ORDINAL_SELECTION_TOOL_IDS.iter().map(|tool| resumable_proof::<RewritingOrdinalSelectionJobFactory>("RewritingOrdinalSelectionJobFactory", tool, REWRITING_ORDINAL_SELECTION_RAW_BYTES)))
            .chain(REWRITING_BOARD_SELECTION_TOOL_IDS.iter().map(|tool| resumable_proof::<RewritingBoardSelectionJobFactory>("RewritingBoardSelectionJobFactory", tool, REWRITING_BOARD_SELECTION_RAW_BYTES)))
            .collect()
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(crate::editor::rewriting::window_job::RewritingWindowConfigJobFactory::new(&controller))?;
        registry.register(RewritingDocumentJobFactory::new(&controller))?;
        registry.register(RewritingChildEditJobFactory::new(&controller))?;
        registry.register(RewritingOrdinalSelectionJobFactory::new(&controller))?;
        registry.register(RewritingBoardSelectionJobFactory::new(&controller))?;
        registry.register(RewritingImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::app::ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if [REWRITING_DOCUMENT_TOOL_IDS, REWRITING_CHILD_EDIT_TOOL_IDS, REWRITING_IMPORT_TOOL_IDS, REWRITING_ORDINAL_SELECTION_TOOL_IDS, REWRITING_BOARD_SELECTION_TOOL_IDS].iter().any(|ids| ids.contains(&original.tool_id.as_str())) {
            return rewriting_build_document_tool_job(request, output, cx);
        }
        crate::editor::rewriting::window_job::build_job(request, output, cx)
    }

    /// 🧾️ Store publication authority for the `Artifact` lane — without it the host refuses every document
    /// verb at dispatch (`declares the unsupported artifact publication lane`).
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    /// 🎯️ Host-action bridge into the closed `TrinityRewritingCommand` enum — see `args_bridge`.
    fn command_from_action(action: &str, args: &mut Option<semio_plugin::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        args_bridge::command_from_action(action, args.as_ref())
    }

    /// 📥️ A graph file arrives as one base64 payload.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importGraph" { crate::editor::rewriting::commands::graph_files::REWRITING_GRAPH_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<TrinityRewritingCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, rewriting_command_maximum_raw_bytes))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        window_config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        crate::editor::rewriting::window_selection::register(registry)
    }

    fn retained_window_transient_target<'a>(command: &'a TrinityRewritingCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let Some((surface_id, Some(window_id))) = command.board_selection_window() else {
            return crate::editor::rewriting::window_selection::toolbar_selection_target(command, view);
        };
        let view = view.ok_or_else(|| Fault::from("Board selection requires a window roster"))?;
        let kind = view.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
        let (kind, surface) = match kind {
            Some(TRINITY_REWRITING_PLAY_WINDOW_LHS) => (TRINITY_REWRITING_PLAY_WINDOW_LHS, TRINITY_REWRITING_PLAY_SURFACE_LHS),
            Some(TRINITY_REWRITING_PLAY_WINDOW_RHS) => (TRINITY_REWRITING_PLAY_WINDOW_RHS, TRINITY_REWRITING_PLAY_SURFACE_RHS),
            Some(TRINITY_REWRITING_PLAY_WINDOW_BEFORE) => (TRINITY_REWRITING_PLAY_WINDOW_BEFORE, TRINITY_REWRITING_PLAY_SURFACE_BEFORE),
            Some(TRINITY_REWRITING_PLAY_WINDOW_AFTER) => (TRINITY_REWRITING_PLAY_WINDOW_AFTER, TRINITY_REWRITING_PLAY_SURFACE_AFTER),
            _ => return Err(Fault::from("Board selection requires a graph window")),
        };
        if canvas_surface(surface_id) != surface { return Err(Fault::from("Board selection window does not match its surface")); }
        Ok((kind != TRINITY_REWRITING_PLAY_WINDOW_AFTER).then_some((window_id, kind)))
    }

    fn reference_birth()->Option<fn()->Result<RewritingSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::editor::rewriting::document::default_rule_state())
    })}

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        crate::standards::v1::subsets::any::content::genesis_working_child_pack(snapshot, slot, child_id)
    }

    /// 📢️ The localized notices of the editor's own refusal codes (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let refusals = crate::editor::rewriting::messages::REFUSALS.iter().map(|(message, code)| (*code, message.label()));
            crate::standards::v1::subsets::any::content::rewriting_fault_notices().iter().cloned().chain(refusals).collect()
        });
        NOTICES.as_slice()
    }

    fn io() -> Option<semio_plugin::AppIo> {
        Some(rewriting_io())
    }

    /// 🔌️ `"graph:in"` loads an incoming `trinity.graph` pack as this rule's `working_graph`
    /// working graph — a single targeted field edit, not a whole-document replace.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, RewritingSnapshot>) -> Result<Emit<RewriteRuleMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "graph:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "graph:in importer only accepts a Structured (base64 pack) payload".into()));
                };
                let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let snapshot = <JackSnapshot as ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let _ = doc;
                Ok(Emit::mutations(vec![crate::standards::v1::subsets::any::schema::mutations::edit_working_graph(snapshot)]))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🔌️ `"graph:out"` re-emits the rule-applied result graph, alongside the implicit `"artifact:out"`.
    fn export_media(port: &str, doc: &ArtifactView<'_, RewritingSnapshot>) -> Result<Media, MediaError> {
        match port {
            RULE_OUTPUT => {
                let invocation = RewriteInvocation { rule: doc.snapshot.rule.clone(), bindings: doc.snapshot.parameter_bindings.clone() };
                let value = encode_invocation_value(&invocation).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
                Ok(Media { media_type: REWRITE_MEDIA_TYPE, payload: MediaPayload::Intrinsic { schema: REWRITE_MEDIA_SCHEMA.into(), value } })
            }
            "graph:out" => {
                let state = composed(doc.snapshot, &doc.children).map_err(|fault| MediaError::Payload(port.to_string(), fault.message))?;
                let graph = read(doc.snapshot, &doc.children).map_err(|fault| MediaError::Payload(port.to_string(), fault.message))?;
                let snapshot = crate::editor::rewriting::commands::preview_controls::bounded_result(&state, &graph).map_err(|reason| MediaError::Payload(port.to_string(), reason))?;
                let bytes = ArtifactPack::encode_pack(&snapshot);
                Ok(Media { media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Trinity }, payload: MediaPayload::Structured { schema: semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::TRINITY_GRAPH_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🏷️ The action id of a command.
    fn command_id(command: &TrinityRewritingCommand) -> &'static str {
        command.action_id()
    }

    fn handle(
        command: &TrinityRewritingCommand,
        doc: &ArtifactView<'_, RewritingSnapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<RewriteRuleMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            TrinityRewritingCommand::SetViewport { surface_id, viewport } => crate::editor::rewriting::commands::set_viewport::set_viewport(surface_id, viewport, view_state),
            TrinityRewritingCommand::SetLodMode { value } => crate::editor::rewriting::commands::set_lod_mode::set_lod_mode(value, view_state),
            _ => {
                let state = protocol::InteractionState {
                    selection: [RULE_DOMAIN, GRAPH_DOMAIN].into_iter().map(|domain| (domain.to_owned(), interaction.selection(domain).clone())).collect(),
                    ..Default::default()
                };
                reduce(command, doc.snapshot, &state, Some(&doc.children), None, "", view_state)
            }
        }
    }

    /// 🧠️ The preview state of one editor instance.
    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(RewritingInstanceOwner::default())
    }

    /// 🔄️ Keeps the preview run in step with the document, which also covers undo, redo and remote edits.
    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, RewritingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::Effect> {
        if view.is_none() {
            return Vec::new();
        }
        run::pending_effects(owner, doc)
    }

    /// 🏃️ The preview run job.
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != run::PREVIEW_TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run {
            return Ok(None);
        }
        Ok(Some(Box::new(crate::editor::rewriting::preview::job::PreviewRunJob::new(request.instance_owner, request.port, request.identity)?)))
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, RewritingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc, cfg, view_state, &Selected::default(), None, &PreviewStore::default())
    }

    /// 💚️ Renders with the live selection and the instance's preview.
    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, RewritingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let selected = Selected::of(interaction);
        let rendered = owner
            .inspect_original::<RewritingInstanceOwner, _>(|held| render_body(body_key, doc, cfg, view_state, &selected, crate::editor::rewriting::window_selection::read(transient.window).map(|state| state.ids.as_slice()), &held.preview))
            .map_err(|error| semio_plugin::PluginAssemblyError::new("trinity.rewriting.preview-owner", error.message))?
            .unwrap_or_else(|| Err(semio_plugin::PluginAssemblyError::new("trinity.rewriting.preview-owner", "instance preview owner is busy")));
        rendered.map(Some).map_err(Into::into)
    }

    fn window_measures(_doc: &ArtifactView<'_, RewritingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Some(config) = window_config::current(cfg) else { return HashMap::new() };
        HashMap::from([(window_id.to_string(), vec![trinity_rewriting_lod_measure(window_id, &config.lod_mode, view_state.locale)])])
    }

    fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, RewritingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        context_menu_body(request, doc, view_state, &Selected::default(), registry)
    }

    fn context_menu_with_request_context(request: &ContextMenuRequest, doc: &ArtifactView<'_, RewritingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        let selected = Selected::of(interaction);
        context_menu_body(request, doc, view_state, &selected, registry)
    }

    /// 🎯️ A pick redraws every canvas and the inspection; hovering stays with the declared windows.
    fn interaction_scope(verb: semio_plugin::InteractionVerb, _domains: &[&str]) -> Option<semio_plugin::kernel::UiDirtyScope> {
        use semio_plugin::InteractionVerb;
        matches!(verb, InteractionVerb::Select | InteractionVerb::ClearSelection | InteractionVerb::SelectAll).then(|| semio_plugin::kernel::UiDirtyScope::Partial {
            window_bodies: [TRINITY_REWRITING_PLAY_BODY_LHS, TRINITY_REWRITING_PLAY_BODY_RHS, TRINITY_REWRITING_PLAY_BODY_BEFORE, TRINITY_REWRITING_PLAY_BODY_AFTER].map(str::to_owned).into(),
            panel_bodies: vec![TRINITY_REWRITING_PLAY_BODY_INSPECTION.to_owned()],
            utilities: false,
            tools: false,
            engagements: false,
            measures: false,
            labels: false,
        })
    }

    /// 🕹️ Two domains: the elements of the rule, and those of the working graph.
    fn interaction_topology(doc: &ArtifactView<'_, RewritingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
        let graph = read(doc.snapshot, &doc.children).map_err(|fault| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, fault.message))?;
        let rule = &doc.snapshot.rule;
        let target = |id: String, granularity: &str, parent: Option<String>| TopologyNode { id, granularity: granularity.into(), parent };
        let edge = |id: &str| target(id.into(), "edge", None);
        let with_ports = |id: &str, ports: Vec<(&str, bool)>| {
            let node = target(id.into(), "node", None);
            use crate::viewer::rewriting::rule_canvas::{board_handle_id, board_wildcard_handle_id};
            let handles = ports.into_iter().flat_map(|(port, split)| std::iter::once(board_handle_id(id, port)).chain(split.then(|| format!("s{}:{id}{port}", id.len()))))
                .chain([board_wildcard_handle_id(id, false), board_wildcard_handle_id(id, true)])
                .map(|handle| target(handle, "handle", Some(id.into())));
            std::iter::once(node).chain(handles).collect::<Vec<_>>()
        };
        let rule_nodes = rule.nodes.iter().flat_map(|item| with_ports(&item.var, item.ports.iter().map(|port| (port.id.as_str(), matches!(port.direction, None | Some(crate::standards::v1::subsets::any::schema::rule::RulePortDirection::Undirected)))).collect()));
        let graph_nodes = graph.nodes.iter().flat_map(|item| with_ports(&item.id.value, item.ports.iter().map(|port| (port.name.as_str(), matches!(port.kind, semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphPortKind::InOut))).collect()));
        let domains = std::collections::BTreeMap::from([
            (RULE_DOMAIN.to_owned(), DomainTopology { ordered: rule_nodes.chain(rule.edges.iter().map(|item| edge(&item.var))).collect() }),
            (GRAPH_DOMAIN.to_owned(), DomainTopology { ordered: graph_nodes.chain(graph.edges.iter().map(|item| edge(&item.id.value))).collect() }),
        ]);
        Ok(InteractionTopology { domains })
    }
}

/// 🕹️ The two selections a body or menu is built against.
#[derive(Default)]
pub struct Selected {
    pub rule: Vec<String>,
    pub graph: Vec<String>,
}

impl Selected {
    fn of(interaction: &InteractionView<'_>) -> Self {
        let elements = |domain: &str| elements_of_targets(&interaction.selection(domain).ids);
        Self { rule: elements(RULE_DOMAIN), graph: elements(GRAPH_DOMAIN) }
    }
}

fn inspection_selection(ids: &[String], is_element: impl Fn(&str) -> bool) -> Vec<String> {
    elements_of_targets(&ids.iter().map(|id| if is_element(id) { id.clone() } else { crate::viewer::rewriting::rule_canvas::board_handle_parts(id).map_or_else(|| id.clone(), |(node, _)| node.to_owned()) }).collect::<Vec<_>>())
}

/// 🖼️ One window or panel body.
pub fn render_body(body_key: &str, doc: &ArtifactView<'_, RewritingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, selected: &Selected, window_selection: Option<&[String]>, preview: &PreviewStore) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let state = doc.snapshot;
    let locale = view_state.locale;
    let window = window_config::current(cfg).cloned().unwrap_or_default();
    let labels = semio_plugin::resolve_labels::<crate::editor::rewriting::terminology::TrinityRewritingLabels>(view_state);
    let child_fault = |fault: Fault| semio_plugin::PluginAssemblyError::new("trinity.rewriting.working-graph", fault.message);
    let graph = || read(state, &doc.children).map_err(child_fault);
    let explanation = preview.shown().filter(|_| !preview.outdated()).and_then(|shown| shown.explanation.as_ref());
    let local_rule_selection = window_selection.filter(|_| matches!(body_key, TRINITY_REWRITING_PLAY_BODY_LHS | TRINITY_REWRITING_PLAY_BODY_RHS)).map(|ids| crate::editor::rewriting::commands::apply_board_events::visible_rule_selection(state, if body_key == TRINITY_REWRITING_PLAY_BODY_RHS { crate::editor::rewriting::rule_views::RuleSide::Right } else { crate::editor::rewriting::rule_views::RuleSide::Left }, ids));
    let rule_canvas = RuleCanvas { state, config: &window, selection: local_rule_selection.as_deref().unwrap_or(&selected.rule), explanation, locale, view: view_state, body_key };
    let root = match body_key {
        TRINITY_REWRITING_PLAY_BODY_BEFORE => edit::windows::before::render(&PreviewCanvas { graph: &*graph()?, state, preview, config: &window, selection: window_selection.unwrap_or(&selected.graph), locale, view: view_state, body_key }),
        TRINITY_REWRITING_PLAY_BODY_AFTER => edit::windows::after::render(&PreviewCanvas { graph: &*graph()?, state, preview, config: &window, selection: &selected.graph, locale, view: view_state, body_key }),
        TRINITY_REWRITING_PLAY_BODY_LHS => edit::windows::lhs::render(&rule_canvas),
        TRINITY_REWRITING_PLAY_BODY_RHS => edit::windows::rhs::render(&rule_canvas),
        TRINITY_REWRITING_PLAY_BODY_EXPRESSION => edit::windows::expression::render(state, &*graph()?, &preview.draft, locale),
        TRINITY_REWRITING_PLAY_BODY_JACK => edit::windows::jack::render(state, locale),
        TRINITY_REWRITING_PLAY_BODY_PARAMETERS => edit::windows::parameters::render(state, &preview.overrides, locale),
        TRINITY_REWRITING_PLAY_BODY_ARTIFACT => crate::editor::rewriting::panels::document::render(&composed(state, &doc.children).map_err(child_fault)?, cfg.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, TRINITY_REWRITING_PLAY_BODY_ARTIFACT)),
        TRINITY_REWRITING_PLAY_BODY_CATALOGUE => {
            let kinds = crate::editor::rewriting::document::resolved_working_manifest(state).map_or_else(Default::default, |manifest| crate::editor::rewriting::panels::catalogue::Kinds { nodes: manifest.node_kinds.iter().map(|kind| kind.name.clone()).collect(), edges: manifest.edge_kinds.iter().map(|kind| kind.name.clone()).collect() });
            crate::editor::rewriting::panels::catalogue::render(&kinds, &semio_plugin::TreeWindows::for_body(view_state, TRINITY_REWRITING_PLAY_BODY_CATALOGUE), locale)
        }
        TRINITY_REWRITING_PLAY_BODY_INSPECTION => {
            let graph = graph()?;
            let rule_selection = inspection_selection(&selected.rule, |id| state.rule.node(id).is_some() || state.rule.edge(id).is_some());
            let graph_selection = inspection_selection(&selected.graph, |id| graph.nodes.iter().any(|node| node.id.value == id) || graph.edges.iter().any(|edge| edge.id.value == id));
            crate::editor::rewriting::panels::inspection::render(&crate::editor::rewriting::panels::inspection::Inspected { rule: &state.rule, rule_selection: &rule_selection, graph: &*graph, graph_selection: &graph_selection, selected_match: preview.selected_match(), warnings: preview.shown().map_or(&[][..], |shown| shown.warnings.as_slice()) }, locale)
        },
        _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("trinity.body.label", "the fixed Trinity body label exceeds its UI bound")),
    }?;
    Ok(semio_plugin::built_to_component_tree(root))
}

/// 🍔️ Role changes and deletion on the rule canvases, deletion and rule building on the working graph.
fn context_menu_body(request: &ContextMenuRequest, doc: &ArtifactView<'_, RewritingSnapshot>, view_state: &semio_plugin::ViewModel, selected: &Selected, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{selection_domains_from_surface, Menu};
    let locale = view_state.locale;
    let surface = request.surface.as_ref().map(|surface| canvas_surface(&surface.surface_id)).unwrap_or_default();
    let menu = Menu::of(registry, view_state);
    match surface {
        TRINITY_REWRITING_PLAY_SURFACE_LHS | TRINITY_REWRITING_PLAY_SURFACE_RHS => {
            let (side, words) = if surface == TRINITY_REWRITING_PLAY_SURFACE_LHS { ("left", Message::DeleteOnLeft) } else { ("right", Message::DeleteOnRight) };
            let (nodes, edges) = selection_domains_from_surface(request.surface.as_ref(), &selected.rule, &[]);
            let target_count = nodes.len().saturating_add(edges.len());
            let legacy = TrinityRewritingCommand::DeleteElements { side: side.into(), ids: nodes.iter().chain(&edges).cloned().collect() };
            let old_fits = <TrinityRewritingCommand as protocol::OpText>::print_op(&legacy).len() <= REWRITING_DOCUMENT_RAW_BYTES;
            let compact = if target_count >= 256 || !old_fits { Some(rule_delete_receipt(request, doc, view_state, &nodes, &edges)) } else { None };
            let mut items = rule_menu_items(nodes, edges, side, words, locale);
            if let Some(result) = compact {
                if let Some(index) = items.iter().position(|item| item.id == "trinity-rewriting.delete") {
                    match result {
                        Ok(TrinityRewritingCommand::DeleteRuleSelection { surface_id, window_id, revision, window_generation, document_generation, nodes, edges }) => {
                            let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "surfaceId": surface_id, "windowId": window_id, "revision": revision, "windowGeneration": window_generation, "documentGeneration": document_generation, "nodes": nodes, "edges": edges }));
                            items[index].action = Some("deleteRuleSelection".into());
                            items[index].args = Some(args);
                        }
                        _ if !old_fits => {
                            let reason = semio_ui_locale::LocalizedLabel::native("Selection is unavailable. Refresh the graph or select fewer items, then retry.", "Auswahl nicht verfügbar. Aktualisiere den Graphen oder wähle weniger Elemente und versuche es erneut.").resolve(view_state.terminology, locale).to_owned();
                            items[index].action = None;
                            items[index].args = None;
                            items[index] = items[index].clone().disabled_because(reason);
                        }
                        _ => {}
                    }
                }
            }
            items
        }
        TRINITY_REWRITING_PLAY_SURFACE_BEFORE => {
            let (nodes, edges) = selection_domains_from_surface(request.surface.as_ref(), &selected.graph, &[]);
            let menu = if nodes.is_empty() { menu } else {
                let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "ids": &nodes }));
                menu.action_args("ruleFromSelection", args)
            };
            let mut items = menu.action("applyRewrite").build();
            if let Some((x, y)) = request.menu.args.as_ref().and_then(|args| Some((args.get("x")?.as_f64()?, args.get("y")?.as_f64()?))) {
                let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "x": x, "y": y }));
                items.insert(0, ContextMenuItemSpec { id: "trinity-rewriting.add-working".into(), label: Some(Message::AddNode.text(locale).into()), action: Some("addWorkingNode".into()), args: Some(args), ..Default::default() });
            }
            if !nodes.is_empty() || !edges.is_empty() {
                use crate::editor::rewriting::commands::apply_board_events::working_selection_delete_command;
                if let Some(item) = working_delete_menu_item(working_selection_delete_command(doc.snapshot, &doc.children, &nodes, &edges), view_state) {
                    items.push(item);
                }
            }
            items
        }
        _ => Vec::new(),
    }
}

fn rule_delete_receipt(
    request: &ContextMenuRequest, doc: &ArtifactView<'_, RewritingSnapshot>, view: &semio_plugin::ViewModel, nodes: &[String], edges: &[String],
) -> Result<TrinityRewritingCommand, Fault> {
    use crate::editor::rewriting::commands::apply_board_events::{admit_rule_selection_source, require_retained_rule_targets, rule_delete_ordinals, BOARD_SELECTION_MAX_ITEMS};
    let stale = || Fault::from("rule Delete requires its exact committed Board selection");
    let surface = request.surface.as_ref().ok_or_else(stale)?.surface_id.as_str();
    let window = request.window_instance_id.as_deref().ok_or_else(stale)?;
    let transient = doc.linked_window_transient().ok_or_else(stale)?;
    let kind = match canvas_surface(surface) {
        TRINITY_REWRITING_PLAY_SURFACE_LHS => TRINITY_REWRITING_PLAY_WINDOW_LHS,
        TRINITY_REWRITING_PLAY_SURFACE_RHS => TRINITY_REWRITING_PLAY_WINDOW_RHS,
        _ => return Err(stale()),
    };
    if view.window_id.as_deref() != Some(window) || transient.window_id() != window || transient.window_kind_id() != kind { return Err(stale()); }
    let revision = doc.committed_render_operation().ok_or_else(stale)?.canonical_base_revision;
    let retained = crate::editor::rewriting::window_selection::read(Some(transient)).ok_or_else(stale)?;
    admit_rule_selection_source(&doc.snapshot.rule, &retained.ids)?;
    if nodes.len().saturating_add(edges.len()) > BOARD_SELECTION_MAX_ITEMS || nodes.iter().chain(edges).map(String::len).sum::<usize>() > 384 * 1024 { return Err(stale()); }
    require_retained_rule_targets(nodes.iter().chain(edges).map(String::as_str), &retained.ids)?;
    let (nodes, edges) = rule_delete_ordinals(&doc.snapshot.rule, surface, nodes, edges)?;
    Ok(TrinityRewritingCommand::DeleteRuleSelection {
        surface_id: surface.into(), window_id: window.into(), revision: base64_codec::base64_url_encode(revision),
        window_generation: transient.generation().to_string(), document_generation: transient.document_generation().to_string(), nodes, edges,
    })
}

fn rule_menu_items(nodes: Vec<String>, edges: Vec<String>, side: &str, words: Message, locale: semio_ui_locale::Locale) -> Vec<ContextMenuItemSpec> {
    let mut items = vec![menu_item("trinity-rewriting.add", Message::AddNode.text(locale), "addRuleNode", [("side", side)])];
    if let Some(first) = nodes.first() {
        items.push(menu_item("trinity-rewriting.connected", Message::AddConnected.text(locale), "addConnectedNode", [("side", side), ("ids", first)]));
    }
    if nodes.len() == 2 {
        items.push(menu_item("trinity-rewriting.connect", Message::ConnectSelected.text(locale), "connectSelected", [("side", side), ("ids", &nodes.join(" "))]));
    }
    let targets: Vec<String> = nodes.into_iter().chain(edges).collect();
    if !targets.is_empty() {
        let ids = targets.join(" ");
        for (role, message) in [("preserve", Message::Preserve), ("delete", Message::Delete), ("create", Message::Create), ("forbid", Message::Forbid)] {
            items.push(menu_item(&format!("trinity-rewriting.role.{role}"), message.text(locale), "setRole", [("role", role), ("ids", &ids)]));
        }
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "side": side, "ids": targets }));
        items.push(ContextMenuItemSpec { id: "trinity-rewriting.delete".into(), label: Some(words.text(locale).into()), action: Some("deleteRuleElements".into()), args: Some(args), ..Default::default() }.with_delete_intent());
    }
    items
}

fn working_delete_menu_item(result: Result<Option<TrinityRewritingCommand>, Fault>, view: &semio_plugin::ViewModel) -> Option<ContextMenuItemSpec> {
    let label = semio_plugin::delete_selection().resolve(view.terminology, view.locale).to_owned();
    let row = ContextMenuItemSpec { id: "delete-selection".into(), label: Some(label), ..Default::default() }.with_delete_intent();
    match result {
        Ok(None) => None,
        Ok(Some(TrinityRewritingCommand::DeleteWorkingSelection { revision, nodes, edges })) => {
            let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "revision": revision, "nodes": nodes, "edges": edges }));
            Some(ContextMenuItemSpec { action: Some("deleteWorkingSelection".into()), args: Some(args), ..row })
        }
        _ => {
            let reason = semio_ui_locale::LocalizedLabel::native(
                "Selection is unavailable. Refresh the graph or select fewer items, then retry.",
                "Auswahl nicht verfügbar. Aktualisiere den Graphen oder wähle weniger Elemente und versuche es erneut.",
            ).resolve(view.terminology, view.locale).to_owned();
            Some(row.disabled_because(reason))
        }
    }
}

fn menu_item<const N: usize>(id: &str, label: &str, action: &str, args: [(&str, &str); N]) -> ContextMenuItemSpec {
    let args = args.into_iter().map(|(key, value)| (key.to_owned(), semio_framework_value::DslValue::String(value.to_owned()))).collect::<Vec<_>>();
    ContextMenuItemSpec { id: id.into(), label: Some(label.into()), action: Some(action.into()), args: Some(semio_framework_value::DslValue::object(args)), ..Default::default() }
}
//#endregion 🔖️TrinityRewritingPlayApp

#[cfg(test)]
mod board_menu_tests {
    use super::*;

    #[test]
    fn rule_building_menu_carries_only_its_node_targets() {
        let fixture = semio_framework_pack_json::parse(include_str!("rule-menu-node-targets.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let nodes = fixture.get("nodes").unwrap().as_array().unwrap().iter().map(|node| node.as_str().unwrap().to_owned()).collect();
        let edges = (0..fixture.get("edgeCount").unwrap().as_u64().unwrap()).map(|index| format!("long-parallel-edge-identity-from-source-to-target-{index}")).collect();
        let items = rule_menu_items(nodes, edges, "left", Message::DeleteOnLeft, semio_ui_locale::Locale::En);
        for (item, expected) in items.iter().zip(fixture.get("buildActions").unwrap().as_array().unwrap()) {
            assert_eq!(item.action.as_deref(), expected.get("action").unwrap().as_str());
            assert_eq!(item.args.as_ref().and_then(|args| args.get("ids")).and_then(|ids| ids.as_str()), expected.get("ids").and_then(|ids| ids.as_str()));
        }
        assert_eq!(items.len(), 8);
    }

    #[test]
    fn refused_preparation_exposes_a_localized_disabled_delete_row() {
        let fixture = semio_framework_pack_json::parse(include_str!("working-delete-refusal.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for (locale, row) in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De].into_iter().zip(fixture.get("cases").unwrap().as_array().unwrap()) {
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let item = working_delete_menu_item(Err(Fault::from("selection changed")), &view).unwrap();
            assert_eq!(item.disabled, Some(true));
            assert_eq!(item.reason.as_deref(), row.get("reason").unwrap().as_str());
            assert!(item.label.is_some() && item.action.is_none() && item.args.is_none());
        }
        let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let command = TrinityRewritingCommand::DeleteWorkingSelection { revision: "revision".into(), nodes: vec!["AQ".into()], edges: Vec::new() };
        let item = working_delete_menu_item(Ok(Some(command)), &view).unwrap();
        assert_eq!(item.action.as_deref(), fixture.get("success").unwrap().get("action").unwrap().as_str());
        assert!(item.intent.is_some() && item.disabled != Some(true));
        assert!(working_delete_menu_item(Ok(None), &view).is_none());
    }
}

#[cfg(test)]
mod physical_inspection_tests {
    use super::*;

    #[test]
    fn port_owner_is_projected_only_for_inspection() {
        let ids = vec!["r1:asocket".into(), "s1:a".into(), "a".into()];
        assert_eq!(inspection_selection(&ids, |id| id == "a"), vec!["a".to_owned()]);
        assert_eq!(inspection_selection(&["r1:asocket".into()], |id| id == "r1:asocket"), vec!["r1:asocket".to_owned()]);
    }
}
