//! 🪟️ Process3d play app body rendering and the `ArtifactEditor` implementation.

use super::*;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_process_process3d_kit::Process3dDispatchCtx;
use semio_s_artifact_process_process3d_kit::Process3dInteractionSnapshot;
use semio_s_artifact_process_process3d_kit::PROCESS3D_GRANULARITY_OBJECT;
use semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID;

#[path = "🧭️action-bridge/🦀️.rs"]
mod action_bridge;

/// 🧱️ Every window/panel body of the process3d editor, rendered against one already-resolved
/// `"geometry"` selection — shared by `render` (empty selection) and `render_with_request_context`
/// (the live selection) so there is exactly one body-key match in the app.
pub(super) fn process3d_render_body(body_key: &str, document: &ArtifactView<'_, Process3dSnapshot>, config: &Process3dConfig, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_ids: &[String], granularity: &str, hover: &placement_hover::PlacementHover) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let doc = document.snapshot;
    let labels = process3d_labels(view_state);
    let active_utility = view_state.active_utility_id.as_deref().filter(|utility| !utility.is_empty()).unwrap_or(PROCESS3D_DEFAULT_UTILITY);
    let base_body_key = body_key.split_once(':').map_or(body_key, |(base, _)| base);
    let windows = semio_plugin::TreeWindows::for_body(view_state, base_body_key);
    match base_body_key {
        PROCESS_3D_PLAY_BODY_MAIN => {
            use semio_plugin::{Buildable, HasBase, HasChildren};
            let node = workpiece::render_with_route_placement(doc, config, active_utility, selected_ids, hovered_ids, granularity, hover.position(active_utility), hover.capability(), hover.anchor(), hover.curve_point(), hover.orbital_hold_for(selected_ids), hover.wall_saw_fixture_for(selected_ids,doc,config.resolved_up_to), hover.diamond_power_fixture_for(selected_ids,doc,config.resolved_up_to), hover.palletizer_for(selected_ids,doc,config.resolved_up_to), hover.grinder_confirmed_for(selected_ids,doc,config.resolved_up_to), hover.floor_saw_supports_for(selected_ids,doc,config.resolved_up_to), hover.cnc_fixture_for(selected_ids,doc,config.resolved_up_to), hover.spray_ready_for(selected_ids,doc,config.resolved_up_to), hover.counterbore_fixture_for(selected_ids,doc,config.resolved_up_to), hover.mortiser_fixture_for(selected_ids,doc,config.resolved_up_to), hover.screw_gun_fixture_for(selected_ids,doc,config.resolved_up_to), hover.nail_fixture_for(selected_ids,doc,config.resolved_up_to), hover.rotary_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale)?;
            let node = if document.operations().is_empty() { node } else {
                let progress = semio_plugin::app::operation_progress::operation_progress_controls(document.operations(), PROCESS_3D_PLAY_CONTROLLER_ID, view_state.locale)?;
                semio_plugin::plugin_app_close_prelude::column().try_id(format!("{body_key}.with-progress"))
                    .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process editor progress container"))?
                    .try_children([progress, node]).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process editor progress children"))?
                    .try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process editor progress build"))?
            };
            Ok(semio_plugin::built_to_component_tree(node))
        },
        PROCESS_3D_PLAY_BODY_ARTIFACT => document_panel::render(doc, config.resolved_up_to, config.isolated_piece.as_deref(), labels, &windows, document.parent_document_id()).map(semio_plugin::built_to_component_tree),
        PROCESS_3D_PLAY_BODY_CATALOGUE => catalogue::render(doc, &config.workshop_catalog, labels, &windows).map(semio_plugin::built_to_component_tree),
        PROCESS_3D_PLAY_BODY_WORKSHOP => workshop_panel::render(doc, &config.workshop_catalog, labels, &windows).map(semio_plugin::built_to_component_tree),
        PROCESS_3D_PLAY_BODY_INSPECTION => inspection::render(doc, selected_ids, config.resolved_up_to, labels, &windows).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
    }
}

/// 🏭️ Declares the owned machine contribution projection before payload production.
static PROCESS3D_ORIGINAL_HOST_CONTRIBUTIONS: semio_plugin::OriginalHostConfigurationDeclaration<Process3dConfigMutation> = semio_plugin::OriginalHostConfigurationDeclaration {
    maximum_input_bytes: semio_s_artifact_process_process3d_kit::PROCESS_CONTRIBUTION_MAX_BYTES,
    maximum_output_bytes: PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES,
    projection: semio_plugin::OriginalHostConfigurationProjection::Contributions(semio_plugin::OriginalContributionProjection {
        maximum_depth: semio_s_artifact_process_process3d_kit::PROCESS_CONTRIBUTION_MAX_DEPTH,
        maximum_items: semio_s_artifact_process_process3d_kit::PROCESS_CONTRIBUTION_MAX_ITEMS,
        maximum_string_bytes: semio_s_artifact_process_process3d_kit::PROCESS_CONTRIBUTION_MAX_STRING_BYTES,
        topic: "process.machines",
        app_id: semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_APP_ID,
        payload_fields: &["appId", "moduleId", "iconId", "machinesJson"],
        excluded_module_ids: &[],
        require_complete_output: true,
        deduplicate_modules: false,
        maximum_modules: usize::MAX,
    }),
    mutation: semio_plugin::OriginalHostConfigurationMutation::Text(|json| Process3dConfigMutation::SetContributions(semio_s_artifact_process_process3d_config::Process3dConfigSetContributions { json })),
};

/// 🕹️ The selected ids of the geometry domain, or of any domain when the geometry selection is empty (a tree row pick can land outside it).
fn process3d_selected_ids(interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<String> {
    let ids = &interaction.selection(PROCESS3D_INTERACTION_DOMAIN).ids;
    if ids.is_empty() { interaction.leftover_selected_ids() } else { ids.clone() }
}

impl ArtifactEditor for Process3dPlayApp {
    /// 📶️ Refresh only the workpiece when a retained operation advances or closes.
    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![PROCESS_3D_PLAY_BODY_MAIN.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    fn selection_reference_id(snapshot: &Self::Snapshot, kinds: &[String], row: &str, path: &str, draft: &semio_framework_value::DslValue) -> Option<(String, Option<(String, String)>)> {
        if kinds.iter().any(|kind| kind == "step") && snapshot.step_payloads.iter().any(|step| step.id == row) { return Some((row.to_owned(), None)); }
        let (parent, field) = path.rsplit_once('/')?;
        let mut origin = draft;
        for part in parent.split('/').filter(|part| !part.is_empty()) { origin = origin.get(&part.replace("~1", "/").replace("~0", "~"))?; }
        if kinds.iter().any(|kind| kind == "capability") && field == "capabilityId" {
            for machine in &snapshot.workshop.machines {
                for capability in &machine.capabilities {
                    if row == semio_s_artifact_process_process3d_kit::process3d_capability_row_id(&machine.id, &capability.id) && semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, &machine.id, &capability.id).is_some() {
                        let companion = (format!("{parent}/machineId"), machine.id.clone());
                        return Some((capability.id.clone(), Some(companion)));
                    }
                }
            }
            return None;
        }
        let machine = row.strip_prefix("machine:")?;
        if !kinds.iter().any(|kind| kind == "machine") || field != "machineId" { return None; }
        let capability = origin.get("capabilityId").and_then(|value| value.as_str()).unwrap_or_default();
        let installed = snapshot.workshop.machines.iter().any(|item| item.id == machine);
        (installed && (capability.is_empty() || semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).is_some())).then(|| (machine.to_owned(), None))
    }
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        semio_s_artifact_process_process3d_kit::process3d_fault_notices()
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_process_process3d_examples::source(), semio_plugin::ExampleSource::new(PROCESS3D_EXAMPLE_PLATE, LocalizedLabel::native("Drilled Plate", "Gebohrte Platte"), semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::PROCESS_3D_PLATE_EXAMPLE_TEXT, "file"), semio_s_artifact_process_process3d_examples::examples::concrete_forest::source()]
    }
    /// 🧩️ The roster the three composed `s.stdio.semio` members (`stockSolid`/`steps`/`toolSolids`)
    /// open through — a `NoMembers` editor cannot materialise the children `genesis_child_pack`
    /// derives, and every whole-document load then fails its archive closure as `Incomplete`.
    type Members = semio_s_artifact_process_process3d_host::Process3dMembers;
    type Snapshot = Process3dSnapshot;
    type Mutation = Process3dMutation;
    type Config = Process3dConfig;
    type ConfigMutation = Process3dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = Process3dPresence;
    type PresenceMutation = Process3dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Process3dCommand;

    const DIALECT: Dialect = semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_DIALECT;

    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA;

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(process3d_document_preparation_factory()))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(Process3dConfigStorePreparationFactory))
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        placement_hover::register(registry)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Process3dBoundedProofs::bounded_first_step_tool_proofs().into_iter().chain(Process3dModelImportProofs::bounded_first_step_tool_proofs()).chain(Process3dResumableProofs::bounded_first_step_tool_proofs()).collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Process3dBoundedCommandJobFactory::new(&controller_id))?;
        registry.register(Process3dModelImportJobFactory::new(&controller_id))?;
        registry.register(Process3dResumableCommandJobFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let Some(disposition) = process3d_command_disposition(&original.tool_id) else {
            return Ok(false);
        };
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Process 3D command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer_measured(request, output, cx, Process3dCommand::command_id, process3d_retained_raw_bytes(tool_id), process3d_retained_work_items(tool_id), false, Default::default(), |request, _identity| {
            let work: Box<dyn ArtifactCommandWork<EditorApp<Self>>> = match disposition {
                Process3dCommandDisposition::Bounded => {
                    let work = BoundedArtifactCommandWork::new(tool_id, process3d_retained_reduce, |_, _, _| Some(1));
                    if matches!(tool_id, "worldPointerMove" | "worldPointerDown" | "engagementAbort" | "placeCapability" | "armDiamondPowerCrosscut" | "armNailGunContact" | "armRotaryHammerAnchorBore" | "armScrewGunDrive" | "armHollowChiselMortise" | "armFloorSawCrosscut" | "armCuringCompoundSpray" | "armCncRouterSlotRoute" | "armAngleGrinderParting" | "armPillarCounterbore" | "armWallSawPanel" | "armOrbitalSand" | "armPalletizeLayer") {
                        Box::new(placement_hover::PlacementWork(work))
                    } else {
                        Box::new(work)
                    }
                }
                Process3dCommandDisposition::Config => {
                    let extent = process3d_resumable_extent(&request.command, &request.snapshot, &request.config, &request.interaction_state).ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvalidValue, "process3d-retained-work-extent-overflow"))?;
                    Box::new(Process3dResumableCommandWork::new(tool_id, extent))
                }
            };
            Ok((work, Default::default()))
        })
    }
    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest().with_original_pack_value_receiving().with_original_target(store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_process_process3d_host::process3d_envelope_decode_owner_bundle())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    /// 🧹️ Every owned store lane the close ladder drives needs its bounded disposer, the absent ones
    /// (`NoDraft`, `NoTransient`) included — `drive_artifact_owned_disposer` faults
    /// `interactive-job.close-owned-disposer-missing` on the first `None` and the app never reaches
    /// its terminal-empty shell (mirrors `📐️cad`/`🧩️puzzle`).
    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<NoDraft, NoDraftMutation>())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_s_artifact_process_process3d_presence::process3d_presence_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_s_artifact_process_process3d_presence::process3d_presence_retirement_factory())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_s_artifact_process_process3d_presence::process3d_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_process_process3d_config::schema::app_schema_descriptor())
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_process_process3d_model::snapshot::process3d_child_restore_projection(snapshot)
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        semio_s_artifact_process_process3d_model::snapshot::genesis_process3d_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<Process3dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(process3d_io())
    }

    /// 🎞️ `brep:out` (see the artifact engine's `export_process3d_model`, STEP text) plus the inherited
    /// `document:out` default (the pack of `doc.snapshot`, replicated inline — overriding `export_media`
    /// shadows the trait's provided body for every port on this app, not just the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, Process3dSnapshot>) -> Result<semio_plugin::Media, MediaError> {
        match port {
            "brep:out" => match semio_s_artifact_process_process3d_io::export_process3d_model(doc.snapshot, None, "step").map_err(|error| MediaError::Payload("brep:out".into(), error))? {
                Some(export) => {
                    let text = match export.data {
                        DslValue::String(text) => text,
                        other => semio_framework_pack_json::to_json_string(&other),
                    };
                    Ok(semio_plugin::Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep }, payload: MediaPayload::Structured { schema: "3d.process".into(), json: text } })
                }
                None => Err(MediaError::Payload("brep:out".into(), "kernel replay failed".into())),
            },
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(semio_plugin::Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 📥️ `geometry:in` (best-effort STEP-text import) replaces the whole document via a `Effect::LoadDocument`
    /// (`reset_process3d_document_effect`, outside undo history); there is no import mutation. Overriding `import_media`
    /// shadows the trait's provided body for every port, so `document:in` is simply unimplemented here.
    fn import_media(port: &str, media: &semio_plugin::Media, _doc: &ArtifactView<'_, Process3dSnapshot>) -> Result<Emit<Process3dMutation, Process3dConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "geometry:in" => {
                let MediaPayload::Structured { schema, json } = &media.payload else {
                    return Err(MediaError::Payload("geometry:in".into(), "expected a structured payload".into()));
                };
                if schema != semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA && schema != "3d.process" {
                    return Err(MediaError::Payload("geometry:in".into(), format!("unrecognized schema: {schema}")));
                }
                let data_url = format!("data:application/octet-stream;base64,{}", base64_codec::base64_standard_encode(json.as_bytes()));
                match semio_s_artifact_process_process3d_io::import_process3d_model("geometry-in.step", &data_url) {
                    Ok(import) => Ok(Emit { effects: vec![reset_process3d_document_effect(&import.snapshot)], ..Default::default() }),
                    Err(error) => Err(MediaError::Payload("geometry:in".into(), error.to_string())),
                }
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &Process3dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Exhaustive host-action bridge into the closed `Process3dCommand` enum. React and wgpu still
    /// emit manifest action ids plus JSON arguments; only this boundary interprets that transport shape.
    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        action_bridge::command_from_action(action, args, original_fault)
    }

    fn original_host_configuration(action: &str) -> Option<&'static semio_plugin::OriginalHostConfigurationDeclaration<Self::ConfigMutation>> {
        match action {
            "setContributions" => Some(&PROCESS3D_ORIGINAL_HOST_CONTRIBUTIONS),
            semio_s_artifact_process_process3d_kit::PROCESS3D_WORKSHOP_CATALOG_COMMAND =>
                Some(&semio_s_artifact_process_process3d_kit::PROCESS3D_ORIGINAL_WORKSHOP_CATALOG),
            _ => None,
        }
    }


    /// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): reads the framework-owned
    /// `"geometry"` domain selection once per dispatch and threads it through `Process3dDispatchCtx`
    /// — the one retained verb that operates ON the selection (`remove_selected_step`) reads it from
    /// there; every other command ignores it (mirrors `📐️cad`'s own `handle`).
    fn handle(
        command: &Process3dCommand,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation, Self::DraftMutation>, Fault> {
        let selection = interaction.selection(PROCESS3D_INTERACTION_DOMAIN);
        let mut ctx = Process3dDispatchCtx { interaction: Process3dInteractionSnapshot { ids: selection.ids.clone() }, view_state };
        command.dispatch(doc, cfg, &mut ctx)
    }

    /// 📋️ Process steps travel as `process.3d.clipboard.v1` fragments of the computation procedure media type.
    fn clipboard_media_type() -> Option<MediaType> {
        Some(step::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        step::clipboard::copy_fragment(doc.snapshot, &process3d_selected_ids(interaction))
    }

    /// 🕹️ Enumerates every tree row and machine for `selectAll`.
    fn interaction_topology(doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let snapshot = doc.snapshot;
        let ids = document_panel::row_ids(&document_panel::structural_tree(snapshot, snapshot.step_payloads.len())).into_iter().chain(snapshot.workshop.machines.iter().map(|machine| format!("machine:{}", machine.id))).chain(snapshot.workshop.machines.iter().flat_map(|machine| machine.capabilities.iter().map(move |capability| semio_s_artifact_process_process3d_kit::process3d_capability_row_id(&machine.id, &capability.id))));
        let ordered = ids.map(|id| semio_plugin::TopologyNode { id, granularity: PROCESS3D_GRANULARITY_OBJECT.into(), parent: None }).collect();
        Ok(semio_plugin::InteractionTopology { domains: std::iter::once((PROCESS3D_INTERACTION_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })).collect() })
    }

    fn cut_operations(doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Process3dMutation> {
        Self::cut_emit(doc, cfg, interaction).artifact_mutations
    }

    fn cut_emit(doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Emit<Process3dMutation, Process3dConfigMutation, Self::DraftMutation> {
        step::clipboard::cut_emit(doc.snapshot, cfg.snapshot, &process3d_selected_ids(interaction))
    }

    fn paste_emit(doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, fragment: &semio_framework::kernel::ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Emit<Process3dMutation, Process3dConfigMutation, Self::DraftMutation>, semio_framework::kernel::ClipboardError> {
        step::clipboard::paste_emit(doc.snapshot, cfg.snapshot, fragment, placement, doc.operation().map_err(semio_framework::kernel::ClipboardError::Refused)?)
    }

    /// 🧮️ process3d exposes no genuinely settings-like sticky defaults — every `Process3dConfig` field
    /// is session-only view state, so this stays at the trait default.
    fn config_spec() -> semio_plugin::ConfigSpec {
        semio_plugin::ConfigSpec::default()
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        process3d_render_body(body_key, doc, cfg.snapshot, view_state, &[], &[], PROCESS3D_GRANULARITY_OBJECT, &Default::default())
    }

    /// 👆️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): resolves the live `"geometry"`
    /// selection once per render and threads it into `process3d_render_body`, so the inspection
    /// panel finally sees a real selection instead of always rendering empty.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let selected_ids = interaction.selection(PROCESS3D_INTERACTION_DOMAIN).ids.clone();
        process3d_render_body(body_key, doc, cfg.snapshot, view_state, &selected_ids, &interaction.hover(PROCESS3D_INTERACTION_DOMAIN, "pointer").ids, interaction.active_granularity(PROCESS3D_INTERACTION_DOMAIN).unwrap_or(PROCESS3D_GRANULARITY_OBJECT), &placement_hover::current(transient))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn window_engagements(doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, semio_plugin::WindowEngagement> {
        use semio_plugin::WindowEngagement;
        let active_utility = view_state.active_utility_id.as_deref().filter(|utility| !utility.is_empty()).unwrap_or(PROCESS3D_DEFAULT_UTILITY);
        let main = workpiece::PROCESS_3D_PLAY_WINDOW_MAIN;
        std::iter::once(main).chain(view_state.window_instances.iter().filter(|window| window.window_kind_id == main).map(|window| window.id.as_str()))
            .map(|id| (id.to_owned(), WindowEngagement { requested_utility: workpiece::requested_utility(cfg.snapshot, id), ..workpiece::engagement(doc.snapshot, cfg.snapshot, active_utility, process3d_labels(view_state)) }))
            .collect()
    }

    fn window_measures(_doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        HashMap::from([(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.into(), workpiece::window_measures(cfg.snapshot, process3d_labels(view_state).is_de()))])
    }

    /// 🖱️ Interaction-less twin of [`Self::context_menu_with_request_context`] — an empty
    /// `"geometry"` domain, so the destructive row is withheld.
    fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        document_panel::context_menu_items(registry, view_state, doc.snapshot, cfg.snapshot.isolated_piece.as_deref(), &document_panel::context_menu_hits(request), &[])
    }

    /// 📱️ The menu resolves removal against the live framework-owned geometry selection.
    fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &semio_plugin::app::InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        document_panel::context_menu_items(registry, view_state, doc.snapshot, cfg.snapshot.isolated_piece.as_deref(), &document_panel::context_menu_hits(request), &process3d_selected_ids(interaction))
    }
}
