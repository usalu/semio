//! 🖥️ The `EnergyModelEditor` type with its `ArtifactEditor` implementation and the body renderer.

use super::*;
use semio_framework_2d_compute::EngineHandles;

pub(crate) use crate::file_transfer::natural_file;
#[path = "🌧️portable-capture/🦀️.rs"]
mod portable_capture;

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct EnergyModelEditor;

impl ArtifactEditor for EnergyModelEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<ExampleSource> {
        examples()
    }
    type Snapshot = EnergyModelSnapshot;
    type Mutation = EnergyModelMutation;
    type Config = EnergyModelConfig;
    type ConfigMutation = EnergyModelConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = EnergyModelEditorCommand;
    /// 🧩️ The hub's version-control app pairs this document with stdio's closed `SemioMembers` roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;

    const DIALECT: Dialect = MODEL_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = ENERGY_MODEL_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(format!("energy model child projection failed: {error}")))
    }

    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> {
        Some(semio_plugin::child_projection_paid_demand())
    }

    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)
    }


    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(natural_file::CODEC)
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        semio_s_artifact_energy_model_export::idf::serialize_bytes(snapshot).map_err(|detail| semio_plugin::MediaError::Payload("artifact:native".into(), detail))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        natural_file::decode(bytes).map(|(snapshot, _)| snapshot)
    }

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        Ok(semio_plugin::build_streamed_natural_decode(bytes, contract, natural_file::stream()))
    }

    fn admit_natural_file_decode_owner(bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_streamed_natural_decode(bytes, &mut None, contract, natural_file::stream, receiving, cx)
    }

    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = natural_file::PAGED_MAXIMUM_BYTES;
    const FILE_ACTIONS: &'static [semio_plugin::FileActionSpec] = &[portable_capture::SPEC];

    fn admit_paged_file_action(
        action: &str, args: &[u8], _snapshot: &Self::Snapshot,
        source: &mut Option<semio_plugin::NaturalFilePagedSource>,
        receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Vec<Self::Mutation>>>,
        cx: &mut semio_plugin::StepContext<'_>,
    ) -> Result<Option<bool>, semio_plugin::__job::OriginalTurnFailure> {
        if action != portable_capture::ACTION { return Ok(None); }
        portable_capture::admit(args, source, receiving, cx).map(Some)
    }

    fn admit_paged_natural_file_decode_owner(source: &mut Option<semio_plugin::NaturalFilePagedSource>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_streamed_natural_decode(&mut None, source, contract, natural_file::stream, receiving, cx)
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        natural_file::fault_notices()
    }

    /// 🌱️ A fresh editor is born on the canonical empty model, the real empty document.
    fn reference_birth() -> Option<semio_plugin::ReferenceArtifactAppBirth<Self::Snapshot>> { Some(|| EnergyModelSnapshot::empty().map_err(|error| error.to_string().into())) }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        ENERGY_MODEL_RETAINED_TOOL_IDS.iter().map(|tool| semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<EnergyModelEditor>>(
            "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
            "s.energy.model@1/*#editor", "EnergyModelCommandJobFactory", tool, "energy.model", energy_model_contract_for(tool),
        ).with_factory_type::<EditorApp<EnergyModelEditor>, EnergyModelCommandJobFactory>()).collect()
    }

    /// 🎥️ The 3d window's own retained orbit pose — one bounded window-config store, keyed by window
    /// INSTANCE, so two open 3d panes never share a camera.
    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<model_window::config::EnergyModelWindowConfigOwner>()?;
        registry.register::<results_window::config::EnergyResultsWindowConfigOwner>()
    }

    /// 💬️ The status line of the addressed 3d model window: what the armed tool waits for and why the last or the open
    /// gesture is refused.
    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
    ) -> std::collections::HashMap<String, semio_plugin::WindowEngagement> {
        use super::model_window::gestures::{building::Building, session};
        let Some(window) = view_state.window_id.clone().filter(|id| view_state.window_instances.iter().any(|instance| instance.id == *id && instance.window_kind_id == model_window::WINDOW_KIND_ID)) else { return Default::default() };
        let gesture = model_window::transient::current(transient);
        let tool = session::Tool::of(view_state.window_utility(None));
        let selection: Vec<u32> = interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids.iter().filter_map(|id| id.parse().ok()).collect();
        let model = doc.snapshot.model.read();
        let hidden = model_window::config::current(cfg).map_or(&[][..], |window| window.hidden_zones.as_slice());
        let building = Building { concealed: hidden.to_vec(), ..Building::of(&model) };
        let (hint, problem) = session::status(&gesture, &building, tool, &model_window::visibility::Visible::new(&model, hidden).selection(&selection), view_state.locale);
        let hint = model_window::view::plan_hint(model_window::config::current(cfg), tool, view_state.locale).unwrap_or(hint);
        let lines = std::iter::once(("engagement-step", hint)).chain(problem.map(|problem| ("engagement-result", problem))).map(|(id, text)| semio_plugin::WindowEngagementStatus { id: id.to_string(), text: text.to_string() }).collect();
        std::collections::HashMap::from([(window, semio_plugin::WindowEngagement { session_active: Some(gesture.held || !gesture.points.is_empty()), options: None, input: None, control: None, controls: None, status: Some(lines), possible_engagements: None, requested_utility: None })])
    }

    /// 🫧️ The 3d window's gesture transient — one bounded store per window instance.
    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        model_window::transient::register(registry)?;
        simulation::transient::register(registry)
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(EnergyModelCommandJobFactory::new(&controller))?;
        registry.register(media_export::Factory::new(&controller))?;
        registry.register(crate::file_transfer::weather::Factory::<EditorApp<Self>>::new(&controller))?;
        registry.register(semio_plugin::native_snapshot_export::NativeSnapshotPackExportFactory::<EditorApp<Self>>::new(&controller))
    }

    fn io() -> Option<semio_plugin::AppIo> { Some(media_export::io()) }

    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>, output: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        match request.as_ref().map(|request| request.port.as_str()) {
            Some("image:out") => media_export::Export::admit(request, output, construction, cx),
            Some(crate::file_transfer::weather::PORT) => crate::file_transfer::weather::Export::<EditorApp<Self>>::admit(request, output, construction, cx),
            Some(semio_plugin::native_snapshot_export::SNAPSHOT_PACK_PORT) | None => semio_plugin::native_snapshot_export::NativeSnapshotPackExportJob::<EditorApp<Self>>::admit_original(request, output, construction, cx),
            _ => Err(semio_framework_value::ValueError::invariant("energy media port has no producer").into()),
        }
    }

    fn original_action_command_producer()->Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>>{Some(&editor_commands::ENERGY_ORIGINAL_ACTION_FACTORY)}

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_framework::ErasedToolJob>, _construction:&mut semio_framework_job::OriginalConstructionAdmission,cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original tool producer request is absent"))?;
        if !ENERGY_MODEL_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.action_id() != original.tool_id {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "the energy model command does not match its exact registered tool").into());
        }
        if energy_model_extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "the energy model bounded route exceeded its declared work extent").into());
        }
        let tool_id = original.command.action_id();
                semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, EnergyModelEditorCommand::action_id, ENERGY_MODEL_RETAINED_RAW_BYTES, 1, false, |_request| EnergyModelCommandWork::new(tool_id))
    }


    /// 🧊️ The document's catalog carries the shared cold issuer, which both publishes an edit and replays the history.
    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }


    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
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

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    /// ⏯️ The `energySimulation` run job over the run's base snapshot and the config store's settings.
    /// The run is read-only and declares no `revalidateJob`, so only the `Run` purpose builds a job.
    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        if request.tool_id != tools::simulation::TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let host = request.host;
        let job = EnergySimulationRunJob::for_document(request.identity, request.snapshot, request.config.simulation_template(), request.port, |link, waker| {
            let host = host.as_ref().ok_or_else(|| refusal("energy.weather.unresolved", "Weather artifact resolution is unavailable.", "Das Wetterartefakt kann nicht aufgelöst werden."))?;
            host.resolve_link_retained(semio_framework_pack_json::to_json_string(link), waker)
        })?;
        Ok(Some(Box::new(job)))
    }



    fn command_id(command: &EnergyModelEditorCommand) -> &'static str {
        command.action_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        crate::editor_commands::args_bridge::command_from_action(action, args)
    }

    /// ✏️ Delegates to the same pure [`reduce`] the retained bounded work step runs, so the
    /// interactive and retained routes can never diverge.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        if let Some(visibility) = visibility_emit(command, doc.snapshot, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids, _view_state, model_window::config::current(_cfg)) {
            return visibility;
        }
        if let Some(camera) = camera_emit(command, _view_state) {
            return camera;
        }
        if arrange_reduce::handles(command) {
            return arrange_reduce::arrange_emit(command, doc, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids, _view_state);
        }
        if gesture_reduce::handles(command) {
            return gesture_reduce::gesture_emit(command, doc, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids, model_window::config::current(_cfg).map_or(&[][..], |window| window.hidden_zones.as_slice()), _view_state, &Default::default()).map(|(emit, _)| emit);
        }
        if let Some(results) = results_emit(command, doc.original_tool_run(), _view_state, _cfg.window::<results_window::config::EnergyResultsWindowConfigOwner>(), crate::editor_config::unit_system(_cfg.snapshot)) {
            return results;
        }
        if let Some(bundle) = bundle_emit(command, doc, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids) {
            return bundle;
        }
        ensure_results_export_current(command, doc.original_tool_run().as_ref(), _cfg.snapshot, doc.render_operation().map(|operation| operation.canonical_base_revision)).map_err(|fault| localized(fault, _view_state.map(|view| view.locale)))?;
        reduce_selected(command, doc, _view_state, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids)
    }

    /// 🎨️ The plain render path: no request context, so no live interaction domain to read. The 3d
    /// model window still renders — it simply paints nothing as selected or hovered.
    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        render_body(body_key, doc, cfg, view_state, &EnergyModelInteractionSnapshot::default(), &Default::default(), &Default::default())
    }

    /// 🕹️ The request-context render: resolves the framework-owned `energyModel` domain ONCE and
    /// threads its selection/hover into the whole body, so the 3d window's paint and (later) the
    /// inspector read one authority instead of either surface keeping selection of its own.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        render_body(body_key, doc, cfg, view_state, &EnergyModelInteractionSnapshot::from_interaction(interaction), &model_window::transient::current(transient), &simulation::transient::current(transient))

        })();
        rendered.map(Some).map_err(Into::into)
        }
}

/// 🧍️ The one body dispatch both render entry points share, so the plain and the request-context
/// routes can never diverge.
fn render_body(
    body_key: &str,
    doc: &ArtifactView<'_, EnergyModelSnapshot>,
    cfg: &ConfigView<'_, EnergyModelConfig>,
    view_state: &semio_plugin::ViewModel,
    interaction: &EnergyModelInteractionSnapshot,
    gesture: &model_window::transient::EnergyModelWindowTransient,
    station: &simulation::transient::EnergySimulationWindowTransient,
) -> UiAssemblyResult<ComponentTree> {
    let node = match body_key {
        structure::BODY_KEY => structure::render(doc.snapshot, view_state.locale)?,
        zones::BODY_KEY => zones::render(doc.snapshot, crate::editor_config::unit_system(cfg.snapshot), view_state.locale)?,
        simulation::BODY_KEY => simulation::render(doc.original_tool_run(), cfg.snapshot, doc.snapshot.model.read().run_period, doc.snapshot.weather_link.get().as_ref(), doc.snapshot.selected_portable_weather(), doc.render_operation().map(|operation| operation.canonical_base_revision), station, view_state.locale),
        model_window::BODY_KEY => {
            let energy=doc.original_tool_run().filter(|run|run.tool_id==crate::editor_edit::tools::simulation::TOOL_ID && results_current(run,cfg.snapshot,doc.render_operation().map(|operation| operation.canonical_base_revision))).and_then(|run|run.payload).and_then(crate::editor_results::indexed::IndexedEnergyResults::new);
            let months=energy.as_ref().and_then(crate::editor_results::monthly::published::PublishedMonths::new);
            model_window::period::render_period(&doc.snapshot.model.read(),interaction,energy.as_ref(),months.as_ref(),gesture.period,crate::editor_config::result_field(cfg.snapshot),view_state.locale,model_window::config::current(cfg),crate::editor_config::unit_system(cfg.snapshot),Some(model_window::Editing{state:gesture,tool:model_window::gestures::session::Tool::of(view_state.window_utility(None))}))?

        }
        results_window::BODY_KEY => results_window::render(doc.original_tool_run(), cfg.snapshot, &results_window::stored(cfg.window::<results_window::config::EnergyResultsWindowConfigOwner>()), doc.render_operation().map(|operation| operation.canonical_base_revision), doc.snapshot, crate::editor_interaction::catalogue::findings::cache::RevisionKey::of(doc).as_ref(), &semio_plugin::TreeWindows::for_body(view_state, results_window::BODY_KEY), view_state.locale)?,
        artifact_panel::BODY_KEY => artifact_panel::render(doc.snapshot, interaction, view_state.locale, crate::editor_config::unit_system(cfg.snapshot), &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::BODY_KEY))?,
        inspection_panel::BODY_KEY => inspection_panel::render(doc.snapshot, interaction, cfg.snapshot, crate::editor_interaction::catalogue::findings::cache::RevisionKey::of(doc).as_ref(), view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BODY_KEY))?,
        _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("energy.model.render", "the unknown-body label could not be assembled"))?,
    };
    Ok(semio_plugin::built_to_component_tree(node))
}
//#endregion 🔖️Editor

#[cfg(test)]
#[test]
fn native_child_restore_projection_is_empty() {
    let snapshot = EnergyModelSnapshot::empty().expect("native energy snapshot");
    let projection = <EnergyModelEditor as ArtifactEditor>::child_restore_projection(&snapshot).expect("native child projection");
    assert!(projection.is_empty());
}
