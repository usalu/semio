//! 🪟️ Process3d play app body rendering and the `ArtifactEditor` implementation.

use super::*;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_process_process3d_kit::Process3dDispatchCtx;
use semio_s_artifact_process_process3d_kit::Process3dInteractionSnapshot;
use semio_s_artifact_process_process3d_kit::PROCESS3D_GRANULARITY_OBJECT;
use semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID;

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
    maximum_output_bytes: PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES,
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
    mutation: semio_plugin::OriginalHostConfigurationMutation::Text(|json| Process3dConfigMutation::SetContributions(Process3dConfigSetContributions { json })),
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
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let field = |key: &str| args.and_then(|value| value.get(key));
        let string_field = |key: &str| field(key).and_then(DslValue::as_str).map(str::to_string);
        let number_field = |key: &str| field(key).and_then(DslValue::as_f64);
        let unsigned_field = |key: &str| field(key).and_then(|value| value.as_f64()).filter(|number| number.is_finite() && *number >= 0.0).map(|number| number as u64);
        let signed_field = |key: &str| field(key).and_then(|value| value.as_f64()).filter(|number| number.is_finite()).map(|number| number as i64);
        let vec3_field = |key: &str| -> Option<[f64; 3]> {
            let values = field(key)?.as_array()?;
            if values.len() != 3 {
                return None;
            }
            Some([values[0].as_f64()?, values[1].as_f64()?, values[2].as_f64()?])
        };
        let required_text = |keys: &[&str]| keys.iter().find_map(|key| string_field(key)).filter(|value| !value.is_empty()).ok_or_else(|| process3d_action_fault(action, format!("requires the non-empty '{}'", keys[0])));
        let required_number = |key: &str| number_field(key).filter(|value| value.is_finite()).ok_or_else(|| process3d_action_fault(action, format!("requires the finite number '{key}'")));
        let position = || vec3_field("position").filter(|value| value.iter().all(|coordinate| coordinate.is_finite())).ok_or_else(|| process3d_action_fault(action, "requires three finite position coordinates"));
        match action {
            "setSnapshot" => {
                let json = string_field("json").or_else(|| field("document").map(semio_framework_pack_json::to_json_string)).filter(|json| !json.is_empty()).ok_or_else(|| process3d_action_fault(action, "requires 'json' or 'document'"))?;
                Ok(Process3dCommand::SetDocument(set_snapshot::SetDocument { json }))
            }
            "setActiveExample" => Ok(Process3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: string_field("exampleId").or_else(|| string_field("example_id")).or_else(|| string_field("id")).unwrap_or_else(|| PROCESS3D_EXAMPLE_DEMO.into()) })),
            "moveMember" => {
                let offset = vec3_field("offset")
                    .filter(|value| value.iter().all(|v| v.is_finite()) && value.iter().any(|v| *v != 0.0))
                    .ok_or_else(|| process3d_action_fault(action, "requires a finite nonzero world-axis offset"))?;
                Ok(Process3dCommand::MoveMember(move_member::MoveMember { offset }))
            }
            "placeMember" => {
                let dimensions = vec3_field("dimensions")
                    .filter(|value| value.iter().all(|dimension| dimension.is_finite() && *dimension > 0.0))
                    .ok_or_else(|| process3d_action_fault(action, "requires three positive finite dimensions"))?;
                let material_name = required_text(&["material"])?;
                let material = semio_s_artifact_process_process3d_model::snapshot::StockMaterial::from_key(&material_name)
                    .ok_or_else(|| process3d_action_fault(action, "requires a valid member material"))?;
                Ok(Process3dCommand::PlaceMember(place_member::PlaceMember { dimensions, position: position()?, material }))
            }
            "addDiamondWireCrosscut" => Ok(Process3dCommand::AddDiamondWireCrosscut(add_diamond_wire_crosscut::AddDiamondWireCrosscut {
                machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,
            })),
            "addSlidingMiter" => Ok(Process3dCommand::AddSlidingMiter(add_sliding_miter::AddSlidingMiter {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,angle:required_number("angle")?})),
            "addOrbitalSand" => {
                let point=|key:&str| field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite coordinates in '{key}'")));
                let hold=semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold {centers:[point("cup0")?,point("cup1")?],cup_radius:required_number("cupRadius")?,pressure_delta:required_number("pressureDelta")?,friction:required_number("friction")?,lateral_load:required_number("lateralLoad")?,upward_load:required_number("upwardLoad")?,safety_factor:required_number("safetyFactor")?};
                Ok(Process3dCommand::AddOrbitalSand(add_orbital_sand::AddOrbitalSand {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,hold}))
            }
            "armOrbitalSand" => {
                let point=|key:&str| field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite coordinates in '{key}'")));
                let hold=semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold {centers:[point("cup0")?,point("cup1")?],cup_radius:required_number("cupRadius")?,pressure_delta:required_number("pressureDelta")?,friction:required_number("friction")?,lateral_load:required_number("lateralLoad")?,upward_load:required_number("upwardLoad")?,safety_factor:required_number("safetyFactor")?};
                Ok(Process3dCommand::ArmOrbitalSand(arm_orbital_sand::ArmOrbitalSand {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,hold}))
            }
            "addPalletizeLayer" => {
                let origin=field("workcellOrigin").and_then(DslValue::as_array).and_then(|v|{let [x,y,z]=v else{return None};Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,"requires three finite workcell origin coordinates"))?;
                let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer {workcell_width:1.0,workcell_depth:1.0,workcell_height:1.0,minimum_lift:1.0,maximum_opening:1.0,jaw_thickness:1.0,jaw_length:1.0,jaw_elevation:1.0,jaw_height:1.0,release_gap:1.0,head_half_width:1.0,head_half_depth:1.0,head_height:1.0,head_clearance:1.0,maximum_mass:1.0,maximum_stack:1.0,clearance:1.0,payload_mass:required_number("payloadMass")?,lift_z:required_number("liftZ")?,station:[0.0;2],workcell_origin:origin,pickup_bed:required_text(&["pickupBed"])?,destination_pallet:required_text(&["destinationPallet"])?};
                Ok(Process3dCommand::AddPalletizeLayer(add_palletize_layer::AddPalletizeLayer {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,measure}))
            }
            "armPalletizeLayer" => {
                let origin=field("workcellOrigin").and_then(DslValue::as_array).and_then(|v|{let [x,y,z]=v else{return None};Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,"requires three finite workcell origin coordinates"))?;
                let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer {workcell_width:1.0,workcell_depth:1.0,workcell_height:1.0,minimum_lift:1.0,maximum_opening:1.0,jaw_thickness:1.0,jaw_length:1.0,jaw_elevation:1.0,jaw_height:1.0,release_gap:1.0,head_half_width:1.0,head_half_depth:1.0,head_height:1.0,head_clearance:1.0,maximum_mass:1.0,maximum_stack:1.0,clearance:1.0,payload_mass:required_number("payloadMass")?,lift_z:required_number("liftZ")?,station:[0.0;2],workcell_origin:origin,pickup_bed:required_text(&["pickupBed"])?,destination_pallet:required_text(&["destinationPallet"])?};
                Ok(Process3dCommand::ArmPalletizeLayer(arm_palletize_layer::ArmPalletizeLayer {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,measure}))
            }
            "addWallSawPanel" => {
                let point=|key:&str,n:usize| field(key).and_then(DslValue::as_array).filter(|v|v.len()==n).and_then(|v|v.iter().map(DslValue::as_f64).collect::<Option<Vec<_>>>()).filter(|v|v.iter().all(|x|x.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires {n} finite coordinates in {key}")));
                let feed=point("feed",2)?;
                let rail=point("rail",2)?;
                let anchors=point("anchors",2)?;
                let left_support_min=point("leftSupportMin",3)?;
                let left_support_max=point("leftSupportMax",3)?;
                let right_support_min=point("rightSupportMin",3)?;
                let right_support_max=point("rightSupportMax",3)?;
                let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {blade_radius:1.0,kerf:1.0,max_cut_depth:1.0,exposure:1.0,rail_length:1.0,rail_offset:1.0,rail_width:1.0,rail_stand_off:1.0,carriage_width:1.0,carriage_depth:1.0,carriage_height:1.0,guard_width:1.0,guard_clearance:1.0,guard_thickness:1.0,spindle_radius:1.0,minimum_side:1.0,bracket_offset:1.0,bracket_width:1.0,bracket_height:1.0,minimum_support_width:1.0,minimum_support_height:1.0,front:0.0,station:0.0,feed:[feed[0],feed[1]],rail:[rail[0],rail[1]],anchors:[anchors[0],anchors[1]],left_support_min:[left_support_min[0],left_support_min[1],left_support_min[2]],left_support_max:[left_support_max[0],left_support_max[1],left_support_max[2]],right_support_min:[right_support_min[0],right_support_min[1],right_support_min[2]],right_support_max:[right_support_max[0],right_support_max[1],right_support_max[2]]};
                Ok(Process3dCommand::AddWallSawPanel(add_wall_saw_panel::AddWallSawPanel {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,measure}))
            }
            "armWallSawPanel" => {
                let point=|key:&str,n:usize| field(key).and_then(DslValue::as_array).filter(|v|v.len()==n).and_then(|v|v.iter().map(DslValue::as_f64).collect::<Option<Vec<_>>>()).filter(|v|v.iter().all(|x|x.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires {n} finite coordinates in {key}")));
                let feed=point("feed",2)?;
                let rail=point("rail",2)?;
                let anchors=point("anchors",2)?;
                let left_support_min=point("leftSupportMin",3)?;
                let left_support_max=point("leftSupportMax",3)?;
                let right_support_min=point("rightSupportMin",3)?;
                let right_support_max=point("rightSupportMax",3)?;
                let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {blade_radius:1.0,kerf:1.0,max_cut_depth:1.0,exposure:1.0,rail_length:1.0,rail_offset:1.0,rail_width:1.0,rail_stand_off:1.0,carriage_width:1.0,carriage_depth:1.0,carriage_height:1.0,guard_width:1.0,guard_clearance:1.0,guard_thickness:1.0,spindle_radius:1.0,minimum_side:1.0,bracket_offset:1.0,bracket_width:1.0,bracket_height:1.0,minimum_support_width:1.0,minimum_support_height:1.0,front:0.0,station:0.0,feed:[feed[0],feed[1]],rail:[rail[0],rail[1]],anchors:[anchors[0],anchors[1]],left_support_min:[left_support_min[0],left_support_min[1],left_support_min[2]],left_support_max:[left_support_max[0],left_support_max[1],left_support_max[2]],right_support_min:[right_support_min[0],right_support_min[1],right_support_min[2]],right_support_max:[right_support_max[0],right_support_max[1],right_support_max[2]]};
                Ok(Process3dCommand::ArmWallSawPanel(arm_wall_saw_panel::ArmWallSawPanel {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,measure}))
            }
            "addAngleGrinderParting" => Ok(Process3dCommand::AddAngleGrinderParting(add_angle_grinder_parting::AddAngleGrinderParting {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,clamp_confirmed:field("clampConfirmed").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires clamp confirmation"))?})),
            "addCuringCompoundSpray" => Ok(Process3dCommand::AddCuringCompoundSpray(add_curing_compound_spray::AddCuringCompoundSpray {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,surface_ready:field("surfaceReady").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires a ready surface observation"))?})),
            "armAngleGrinderParting" => Ok(Process3dCommand::ArmAngleGrinderParting(arm_angle_grinder_parting::ArmAngleGrinderParting {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,clamp_confirmed:field("clampConfirmed").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires clamp confirmation"))?})),
            "armCuringCompoundSpray" => Ok(Process3dCommand::ArmCuringCompoundSpray(arm_curing_compound_spray::ArmCuringCompoundSpray {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,surface_ready:field("surfaceReady").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires a ready surface observation"))?})),
            "addPillarCounterbore" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
                Ok(Process3dCommand::AddPillarCounterbore(add_pillar_counterbore::AddPillarCounterbore {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
            }
            "armPillarCounterbore" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
                Ok(Process3dCommand::ArmPillarCounterbore(arm_pillar_counterbore::ArmPillarCounterbore {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("clampMin")?,point("clampMax")?]]}))
            }
            "addHollowChiselMortise" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
                Ok(Process3dCommand::AddHollowChiselMortise(add_hollow_chisel_mortise::AddHollowChiselMortise {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,fence_min:point("fenceMin")?,fence_max:point("fenceMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
            }
            "armHollowChiselMortise" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
                Ok(Process3dCommand::ArmHollowChiselMortise(arm_hollow_chisel_mortise::ArmHollowChiselMortise {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("fenceMin")?,point("fenceMax")?],[point("clampMin")?,point("clampMax")?]]}))
            }
            "addFloorSawCrosscut" | "armFloorSawCrosscut" => {
                let point=|key|field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite numbers in '{key}'")));
                let machine_id=required_text(&["machineId"])?;let capability_id=required_text(&["capabilityId"])?;let supports=[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]];
                if action=="addFloorSawCrosscut"{Ok(Process3dCommand::AddFloorSawCrosscut(add_floor_saw_crosscut::AddFloorSawCrosscut{machine_id,capability_id,position:position()?,supports}))}else{Ok(Process3dCommand::ArmFloorSawCrosscut(arm_floor_saw_crosscut::ArmFloorSawCrosscut{machine_id,capability_id,supports}))}
            }

            "addNailGunContact" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
                let witness=|key:&str|field(key).and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,format!("requires '{key}' witness")));
                Ok(Process3dCommand::AddNailGunContact(add_nail_gun_contact::AddNailGunContact {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,backing_input:required_text(&["backingInput"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?,contact_depressed:witness("contactDepressed")?,trigger_intent:witness("triggerIntent")?}))
            }
            "armNailGunContact" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).unwrap_or([0.0;3]);
                let witness=|key:&str|field(key).and_then(DslValue::as_bool).unwrap_or(false);
                let valid=["tableMin","tableMax","clampMin","clampMax"].into_iter().all(|key|vec3_field(key).is_some_and(|p|p.into_iter().all(f64::is_finite)));
                Ok(Process3dCommand::ArmNailGunContact(arm_nail_gun_contact::ArmNailGunContact {machine_id:string_field("machineId").unwrap_or_default(),capability_id:string_field("capabilityId").unwrap_or_default(),backing_input:string_field("backingInput").unwrap_or_default(),fixture:[[point("tableMin"),point("tableMax")],[point("clampMin"),point("clampMax")]],contact_depressed:valid&&witness("contactDepressed"),trigger_intent:witness("triggerIntent")}))
            }
            "addScrewGunDrive" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
                Ok(Process3dCommand::AddScrewGunDrive(add_screw_gun_drive::AddScrewGunDrive {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
            }
            "armScrewGunDrive" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
                Ok(Process3dCommand::ArmScrewGunDrive(arm_screw_gun_drive::ArmScrewGunDrive {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("clampMin")?,point("clampMax")?]]}))
            }
            "addCncRouterSlotRoute" | "armCncRouterSlotRoute" => {
                let arm=action=="armCncRouterSlotRoute";let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));let point2=|key:&str|field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))});
                let machine_id=required_text(&["machineId"])?;let capability_id=required_text(&["capabilityId"])?;
                let values=(point3("bedMin"),point3("bedMax"),point2("cupOne"),point2("cupTwo"),point2("cupThree"));let confirmed=matches!(field("vacuumConfirmed"),Some(DslValue::Bool(true)));
                if arm {let (bed_min,bed_max,cup_one,cup_two,cup_three)=(values.0.unwrap_or([0.;3]),values.1.unwrap_or([0.;3]),values.2.unwrap_or([0.;2]),values.3.unwrap_or([0.;2]),values.4.unwrap_or([0.;2]));Ok(Process3dCommand::ArmCncRouterSlotRoute(arm_cnc_router_slot_route::ArmCncRouterSlotRoute{machine_id,capability_id,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed:confirmed&&values.0.is_some()&&values.1.is_some()&&values.2.is_some()&&values.3.is_some()&&values.4.is_some()}))}else{let (Some(bed_min),Some(bed_max),Some(cup_one),Some(cup_two),Some(cup_three))=values else{return Err(process3d_action_fault(action,"requires finite bed bounds and three cups"))};if !confirmed{return Err(process3d_action_fault(action,"requires confirmed vacuum"))}Ok(Process3dCommand::AddCncRouterSlotRoute(add_cnc_router_slot_route::AddCncRouterSlotRoute{machine_id,capability_id,position:position()?,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed:true}))}
            }
            "addRotaryHammerAnchorBore" | "armRotaryHammerAnchorBore" => {
                let arm=action=="armRotaryHammerAnchorBore";let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let machine_id=if arm {string_field("machineId").unwrap_or_default()} else {required_text(&["machineId"])?};let capability_id=if arm {string_field("capabilityId").unwrap_or_default()} else {required_text(&["capabilityId"])?};
                let values=(point3("tableMin"),point3("tableMax"),point3("clampMin"),point3("clampMax"));let confirmed=matches!(field("dustExtractionConfirmed"),Some(DslValue::Bool(true)));
                if arm {let (table_min,table_max,clamp_min,clamp_max)=(values.0.unwrap_or([0.;3]),values.1.unwrap_or([0.;3]),values.2.unwrap_or([0.;3]),values.3.unwrap_or([0.;3]));Ok(Process3dCommand::ArmRotaryHammerAnchorBore(arm_rotary_hammer_anchor_bore::ArmRotaryHammerAnchorBore{machine_id,capability_id,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed:confirmed&&values.0.is_some()&&values.1.is_some()&&values.2.is_some()&&values.3.is_some()}))}else{let (Some(table_min),Some(table_max),Some(clamp_min),Some(clamp_max))=values else{return Err(process3d_action_fault(action,"requires finite table and clamp bounds"))};if !confirmed{return Err(process3d_action_fault(action,"requires confirmed dust extraction"))}Ok(Process3dCommand::AddRotaryHammerAnchorBore(add_rotary_hammer_anchor_bore::AddRotaryHammerAnchorBore{machine_id,capability_id,position:position()?,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed:true}))}
            }
            "addDiamondPowerCrosscut" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite support corner '{key}'")));
                Ok(Process3dCommand::AddDiamondPowerCrosscut(add_diamond_power_crosscut::AddDiamondPowerCrosscut {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,supports:[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]]}))
            }
            "armDiamondPowerCrosscut" => {
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite support corner '{key}'")));
                Ok(Process3dCommand::ArmDiamondPowerCrosscut(arm_diamond_power_crosscut::ArmDiamondPowerCrosscut {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,supports:[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]]}))
            }
            "addTableRip" => Ok(Process3dCommand::AddTableRip(add_table_rip::AddTableRip {
                machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,
            })),
            "addPlungeGroove" => {
                let point = |key| field(key).and_then(DslValue::as_array).and_then(|values| {
                    let [x,y,z]=values else{return None;};
                    Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|coords|coords.iter().all(|value|value.is_finite()))
                }).ok_or_else(||process3d_action_fault(action,format!("requires three finite numbers in '{key}'")));
                Ok(Process3dCommand::AddPlungeGroove(add_plunge_groove::AddPlungeGroove {
                    machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,start:point("start")?,end:point("end")?,
                }))
            }
            "addRoutedPass" => {
                let offset = |key| {
                    field(key).and_then(DslValue::as_array).and_then(|values| {
                        let [x, y] = values else { return None; };
                        Some([x.as_f64()?, y.as_f64()?]).filter(|coords| coords.iter().all(|value| value.is_finite()))
                    }).ok_or_else(|| process3d_action_fault(action, format!("requires two finite numbers in '{key}'")))
                };
                Ok(Process3dCommand::AddRoutedPass(add_routed_pass::AddRoutedPass {
                    machine_id: required_text(&["machineId"])?,
                    capability_id: required_text(&["capabilityId"])?,
                    position: position()?,
                    path: [offset("start")?, offset("end")?],
                }))
            }
            "addStep" => Ok(Process3dCommand::AddStep(add_step::AddStep {
                machine_id: required_text(&["machineId"])?,
                capability_id: required_text(&["capabilityId"])?,
                position: match field("position") {
                    None | Some(DslValue::Null) => None,
                    Some(_) => Some(position()?),
                },
            })),
            "addWorkshopMachine" => Ok(Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine {
                catalog_id: required_text(&["catalogId", "catalog_id"])?,
                machine_id: required_text(&["machineId", "machine_id"])?,
            })),
            "removeWorkshopMachine" => Ok(Process3dCommand::RemoveWorkshopMachine(remove_workshop_machine::RemoveWorkshopMachine { id: required_text(&["id"])? })),
            "updateWorkshopMachine" => Ok(Process3dCommand::UpdateWorkshopMachine(update_workshop_machine::UpdateWorkshopMachine {
                machine: field("machine")
                    .cloned()
                    .ok_or_else(|| process3d_action_fault(action, "requires 'machine'"))
                    .and_then(|machine| <WorkshopMachine as semio_framework_value::FromValue>::from_value(machine).map_err(|error| process3d_action_fault(action, format!("invalid 'machine': {error}"))))?,
            })),
            "removeStep" => Ok(Process3dCommand::RemoveStep(remove_step::RemoveStep { id: required_text(&["id"])? })),
            "removeSelectedStep" => Ok(Process3dCommand::RemoveSelectedStep(remove_selected_step::RemoveSelectedStep {})),
            "moveStep" => Ok(Process3dCommand::MoveStep(move_step::MoveStep { id: required_text(&["id"])?, index: unsigned_field("index").ok_or_else(|| process3d_action_fault(action, "requires the non-negative number 'index'"))? as usize })),
            "dropStep" => Ok(Process3dCommand::DropStep(drop_step::DropStep {
                document_id: string_field("documentId").unwrap_or_default(),
                step_id: required_text(&["stepId"])?,
                target_id: required_text(&["targetId"])?,
                drop_position: required_text(&["dropPosition"])?,
            })),
            "updateStep" => {
                let step_json = string_field("stepJson").or_else(|| string_field("step_json")).or_else(|| field("step").map(semio_framework_pack_json::to_json_string)).filter(|json| !json.is_empty()).ok_or_else(|| process3d_action_fault(action, "requires 'stepJson' or 'step'"))?;
                Ok(Process3dCommand::UpdateStep(update_step::UpdateStep { step_json }))
            }
            "setStepEnabled" => Ok(Process3dCommand::SetStepEnabled(set_step_enabled::SetStepEnabled {
                id: required_text(&["id"])?,
                enabled: field("enabled").and_then(DslValue::as_bool).ok_or_else(|| process3d_action_fault(action, "requires the boolean 'enabled' it sets"))?,
            })),
            "setStock" => {
                let material = match field("material") {
                    None | Some(DslValue::Null) => None,
                    Some(value) => match value.as_str() {
                        Some("unspecified") => None,
                        Some(key) => Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::from_key(key)
                            .ok_or_else(|| process3d_action_fault(action, "unknown stock material"))?),
                        None => return Err(process3d_action_fault(action, "requires a stock material name")),
                    },
                };
                Ok(Process3dCommand::SetStock(set_stock::SetStock { kind: string_field("kind").or_else(|| string_field("value")).unwrap_or_else(|| "box".into()), material }))
            },
            "patchInspector" => Ok(Process3dCommand::PatchInspector(patch_inspector::PatchInspector {
                target: required_text(&["target"])?,
                field: required_text(&["field"])?,
                number: number_field("number").or_else(|| number_field("value")),
                text: string_field("text").or_else(|| string_field("value")),
            })).and_then(|command| match &command {
                Process3dCommand::PatchInspector(patch) if patch.number.is_none() && patch.text.is_none() => Err(process3d_action_fault(action, "requires a 'number', 'text' or 'value'")),
                _ => Ok(command),
            }),
            "setCursor" => Ok(Process3dCommand::SetCursor(set_cursor::SetCursor { value: unsigned_field("value") })),
            "stepCursor" => Ok(Process3dCommand::StepCursor(step_cursor::StepCursor { delta: signed_field("delta").ok_or_else(|| process3d_action_fault(action, "requires the finite number 'delta'"))? })),
            "stepCursorBack" => Ok(Process3dCommand::StepCursorBack(step_cursor_back::StepCursorBack {})),
            "stepCursorForward" => Ok(Process3dCommand::StepCursorForward(step_cursor_forward::StepCursorForward {})),
            "engagementSubmit" => Ok(Process3dCommand::EngagementSubmit(engagement_submit::EngagementSubmit {})),
            "selectPiece" => Ok(Process3dCommand::SelectPiece(select_piece::SelectPiece { id: required_text(&["id"])? })),
            "isolatePiece" => Ok(Process3dCommand::IsolatePiece(isolate_piece::IsolatePiece { id: required_text(&["id"])? })),
            "showAllPieces" => Ok(Process3dCommand::ShowAllPieces(show_all_pieces::ShowAllPieces {})),
            "renameStep" => Ok(Process3dCommand::RenameStepLabel(rename_step_label::RenameStepLabel { id: required_text(&["id"])? , label: required_text(&["label"])? })),
            "showStateAfterStep" => Ok(Process3dCommand::ShowStateAfterStep(show_state_after_step::ShowStateAfterStep { id: required_text(&["id"])? })),
            "deleteBranch" => Ok(Process3dCommand::DeleteBranch(delete_branch::DeleteBranch { id: required_text(&["id"])? })),
            "placeCapability" => {
                let required = |field| string_field(field).filter(|value| !value.is_empty()).ok_or_else(|| process3d_action_fault(action, format!("requires {field}")));
                Ok(Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: required("machineId")?, capability_id: required("capabilityId")?, piece_id: string_field("pieceId") }))
            }
            "worldPointerDown" => Ok(Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: position()? })),
            "worldPointerMove" => Ok(Process3dCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { position: position()? })),
            "importModelFile" => {
                use semio_s_artifact_process_process3d_io::{PROCESS3D_MODEL_DATA_URL_BYTES, Process3dImportError};
                let name = required_text(&["name"])?;
                let payload = required_text(&["payload"])?;
                if payload.len() > PROCESS3D_MODEL_DATA_URL_BYTES {
                    return Err(process3d_action_fault(action, Process3dImportError::InputTooLarge.to_string()));
                }
                Ok(Process3dCommand::ImportModelFile(import_model_file::ImportModelFile { name, payload }))
            },
            "engagementInput" => Ok(Process3dCommand::EngagementInput(engagement_input::EngagementInput { value: string_field("value").ok_or_else(|| process3d_action_fault(action, "requires the text 'value'"))? })),
            "engagementAbort" => Ok(Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {})),
            "setCamera" => field("camera").and_then(set_camera::SetCamera::from_viewport).map(Process3dCommand::SetCamera).ok_or_else(|| process3d_action_fault(action, "requires a camera with finite three-dimensional position and target")),
            "toggleSun" => Ok(Process3dCommand::ToggleSun(toggle_sun::ToggleSun {})),
            "setSunAzimuth" => Ok(Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: required_number("value")? })),
            "setSunElevation" => Ok(Process3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: required_number("value")? })),
            "setSunIntensity" => Ok(Process3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: required_number("value")? })),
            "setContributions" => Ok(Process3dCommand::SetContributions(set_contributions::SetContributions { json: required_text(&["json"])?, unit: unsigned_field("unit").unwrap_or(0), unit_count: unsigned_field("unitCount").unwrap_or(1) })),
            "exportModel" => {
                let format = string_field("format").unwrap_or_else(|| "step".into());
                if !semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().any(|choice| choice.format == format) {
                    return Err(process3d_action_fault(action, format!("unknown export format '{format}', expected one of {}", semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().map(|choice| choice.format).collect::<Vec<_>>().join(", "))));
                }
                Ok(Process3dCommand::ExportModel(export_model::ExportModel { format }))
            }
            "loadModelRequest" => Ok(Process3dCommand::LoadModelRequest(load_model_request::LoadModelRequest {})),
            other => Err(process3d_action_fault(other, "not declared by the process app's typed command vocabulary")),
        }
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

    /// 🕹️ The `"geometry"` domain stays `Flat` (no parent/child structure) but enumerates its entities for `selectAll`: the stock, every step and every workshop machine at the object granularity, in the order the document tree lists them. Faces are canvas picks, never document entities.
    fn interaction_topology(doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let snapshot = doc.snapshot;
        let ids = std::iter::once(snapshot.stock_id.clone()).chain(snapshot.step_payloads.iter().map(|step| step.id.clone())).chain(snapshot.workshop.machines.iter().map(|machine| format!("machine:{}", machine.id))).chain(snapshot.workshop.machines.iter().flat_map(|machine| machine.capabilities.iter().map(move |capability| semio_s_artifact_process_process3d_kit::process3d_capability_row_id(&machine.id, &capability.id))));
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
        let selected_ids = process3d_selected_ids(interaction);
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
