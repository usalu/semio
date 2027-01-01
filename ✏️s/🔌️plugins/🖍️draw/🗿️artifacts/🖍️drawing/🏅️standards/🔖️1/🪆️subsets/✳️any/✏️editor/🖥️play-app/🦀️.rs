//! 🖥️ Drawing play app: the `DrawingPlayApp` editor, its body render and its `ArtifactEditor` implementation.

use super::*;
use semio_framework_2d_compute::EngineHandles;

#[path = "🔍️raster-quality/🦀️.rs"]
mod raster_quality;

//#region 🔖️DrawingPlayApp
/// 🧪️ Drawing editor owner; durable content stays in the document while concrete Canvas windows own
/// persisted navigation and ephemeral engagement/trace progress.
pub struct DrawingPlayApp {
    arena_boot_fault: Option<&'static str>,
}

impl DrawingPlayApp {
    pub fn arena_boot_fault(&self) -> Option<&'static str> {
        self.arena_boot_fault.or_else(semio_s_artifact_draw_drawing_host_arena::drawing_mutation_arena_pool_fault)
    }
}

/// 🔤️ The prepared text rectangles the inspector needs to derive the artboard of a drawing that authors none.
fn panel_texts(document: &DrawingSnapshot, operation: Option<semio_plugin::AppRenderOperationContext>) -> std::collections::BTreeMap<String, [f64; 4]> {
    operation.filter(|_| document.artboard.is_none()).map(|operation| semio_s_artifact_draw_drawing_scene_mounted::text_rectangles(operation.app_instance_id, operation.canonical_base_revision)).unwrap_or_default()
}

/// 🧭️ The names of the entered group and the groups around it, outermost first.
fn group_breadcrumb(document: &DrawingSnapshot, selection: &[String], view_state: &semio_plugin::ViewModel) -> Option<String> {
    let group = semio_s_artifact_draw_drawing_editor_tool::entered_group(document, selection)?;
    let names: Vec<String> = semio_s_artifact_draw_drawing_editor_tool::layer_chain(document, &group).iter().filter_map(|id| semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id)).map(|layer| semio_s_artifact_draw_drawing_editor_interaction::terminology::layer_display_name(layer, semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state))).collect();
    Some(format!("{}: {}", semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state).kind_group.as_str(), names.join(" › ")))
}

/// 👥️ The most other authors one canvas paints, and the most selected layers of each.
const DRAWING_PEERS: usize = 16;
const DRAWING_PEER_SELECTION: usize = 32;

/// 👥️ What the other authors have selected and are doing, in roster order. A departed author is not in the roster.
fn peer_gestures(interaction: &InteractionView<'_>, peers: &semio_plugin::PresencePeersView<'_, DrawingPresence>, labels: &DrawingPlayLabels) -> Vec<DrawingPeerGesture> {
    interaction.peers.iter().take(DRAWING_PEERS).enumerate().map(|(index, (actor, peer))| {
        let selected = peer.interaction.iter().flat_map(|interaction| &interaction.domains).filter(|domain| domain.domain == DRAWING_INTERACTION_DOMAIN).flat_map(|domain| &domain.selected).take(DRAWING_PEER_SELECTION).cloned().collect();
        let shared = peers.iter().find(|(other, _)| *other == actor).map(|(_, presence)| presence);
        DrawingPeerGesture { color: peer.color.unwrap_or(0), name: peer.label.clone().filter(|label| !label.trim().is_empty()).unwrap_or_else(|| format!("{} {}", labels.peer_anonymous.as_str(), index + 1)), selected, outline: shared.map(|presence| presence.outline.clone()).unwrap_or_default(), breaks: shared.map(|presence| presence.breaks.clone()).unwrap_or_default(), transform: shared.and_then(|presence| <[f64; 6]>::try_from(presence.transform.as_slice()).ok()) }
    }).collect()
}

/// 🎨️ The canvas body with the running gesture, the open text draft and the other authors.
fn render_canvas_body(
    owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
    body_key: &str,
    doc: &ArtifactView<'_, DrawingSnapshot>,
    cfg: &ConfigView<'_, NoConfig>,
    view_state: &semio_plugin::ViewModel,
    transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
    interaction: &InteractionView<'_>,
    peers: Vec<DrawingPeerGesture>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let mut preview=match doc.render_operation() {
            Some(operation)=>owner.with_mut::<DrawingInstanceOperationOwner,_>(|owner|Ok(owner.preview_projection(semio_s_artifact_draw_drawing_scene_mounted::identity(operation),view_state.window_id.as_deref(),drawing_active_utility(view_state),view_state.window_input().is_none())))
                .map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.gesture.preview-owner",error.message))?.unwrap_or_default(),
            None=>DrawingGesturePreview::default(),
        };
        preview.text_edit=semio_s_artifact_draw_drawing_editor_tool::DrawingTextEdit::read(&canvas_window::transient::current(transient).text_edit);
        if let Some((held,turn))=doc.render_operation().and_then(|operation|semio_s_artifact_draw_drawing_editor_tool::held_nudge(operation.app_instance_id, view_state.window_id.as_deref(), &doc.snapshot.id.to_string_owner())) {preview.transformation=held.transformation;preview.node_translation=held.node_translation;preview.sequence=turn;}
        if let Some(operation)=doc.render_operation() {preview.outlines=semio_s_artifact_draw_drawing_editor_tool::region_preview::outlines(operation.app_instance_id,operation.canonical_base_revision,&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids);}
        preview.peers=peers;
        preview.instance=doc.render_operation().map_or(0,|operation|operation.app_instance_id);
        render_drawing_body(body_key,doc,&canvas_window::config::current(cfg),&preview,&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids,&interaction.selection(DRAWING_POINT_DOMAIN).ids,&interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids,view_state)
}

fn render_drawing_body(
    body_key: &str,
    doc: &ArtifactView<'_ ,DrawingSnapshot>,
    config: &DrawingCanvasWindowConfig,
    preview: &DrawingGesturePreview,
    selection: &[String],
    point_selection: &[String],
    options: &[String],
    view_state: &semio_plugin::ViewModel,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let document=doc.snapshot;
    let labels = semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state);
    let active_utility = drawing_active_utility(view_state);
    let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
    let root = match body_key {
        DRAWING_PLAY_BODY_COMPOSITE => {
            use semio_s_artifact_draw_drawing_scene_mounted::{excess::visible_excess, preparation_excess, with_visual_raster};
            let render = doc.render_operation();
            let notice = preparation_excess(render);
            with_visual_raster(render, |plan, revision, fresh, raster, frame| {
                if let Some(limit) = visible_excess(document, fresh && plan.is_some(), notice) {
                    return canvas_window::render_excess(limit, config, view_state);
                }
                let idle = DrawingGesturePreview {
                    instance: preview.instance,
                    peers: preview.peers.clone(),
                    text_edit: preview.text_edit.clone(),
                    ..Default::default()
                };
                canvas_window::render(
                    plan, revision, document, config, if fresh { preview } else { &idle },
                    active_utility, if fresh { selection } else { &[] },
                    if fresh { point_selection } else { &[] }, options,
                    raster.map(|lane| (lane.lane, lane.digest, lane.segments)),
                    frame.map(|frame| (frame.dimensions, frame.bounds)), view_state,
                    render.map(|operation| (semio_s_artifact_draw_drawing_scene_mounted::identity(operation), fresh)),
                )
            })
        },
        DRAWING_PLAY_BODY_LAYERS => layers_panel::render(document, labels, &windows, ""),
        DRAWING_PLAY_BODY_CATALOGUE => catalogue_panel::render(document, labels, &windows),
        DRAWING_PLAY_BODY_PROPERTIES => properties_panel::render_with_preview(document, &[], &[], &[], None, &panel_texts(document, doc.render_operation()), None, labels, &windows),
        _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("drawing.body.label", "the fixed Drawing unknown-body label exceeds its UI bound")),
    }?;
    Ok(semio_plugin::built_to_component_tree(root))
}

impl Default for DrawingPlayApp {
    fn default() -> Self {
        let arena_boot_fault = match semio_s_artifact_draw_drawing_host_arena::request_drawing_mutation_arena_pool() {
            semio_s_artifact_draw_drawing_host_arena::DrawingMutationArenaPoolAvailability::Fault(error) => Some(error),
            semio_s_artifact_draw_drawing_host_arena::DrawingMutationArenaPoolAvailability::Ready | semio_s_artifact_draw_drawing_host_arena::DrawingMutationArenaPoolAvailability::NotReady | semio_s_artifact_draw_drawing_host_arena::DrawingMutationArenaPoolAvailability::Contended => None,
        };
        Self { arena_boot_fault }
    }
}

impl ArtifactEditor for DrawingPlayApp {
    fn completion_retirement_demand(value:&semio_plugin::ArtifactToolCompletionValue<semio_plugin::EditorApp<Self>>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{completion::demand(value)}
    fn admit_completion_retirement(value:&mut Option<semio_plugin::ArtifactToolCompletionValue<semio_plugin::EditorApp<Self>>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(Box<dyn semio_framework_value::ErasedSnapshotRetirement>,semio_framework_value::retained_clone::RetainedCloneProgress)>>{completion::admit(value,effect)}
    /// 🎯️ What a selection or hover of the canvas domains repaints; the framework default never refreshes engagements, and the status line counts the selection.
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        use semio_plugin::InteractionVerb;
        if domains.is_empty() || domains.iter().any(|domain| ![DRAWING_INTERACTION_DOMAIN, DRAWING_POINT_DOMAIN, semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN].contains(domain)) {
            return None;
        }
        let moved = matches!(verb, InteractionVerb::Select | InteractionVerb::ClearSelection | InteractionVerb::SelectAll);
        Some(semio_framework::kernel::UiDirtyScope::Partial {
            window_bodies: vec![DRAWING_PLAY_BODY_COMPOSITE.to_string()],
            panel_bodies: if moved { vec![DRAWING_PLAY_BODY_LAYERS.to_string(), DRAWING_PLAY_BODY_PROPERTIES.to_string()] } else { Vec::new() },
            utilities: false,
            tools: false,
            engagements: moved,
            measures: verb != InteractionVerb::Hover,
            labels: false,
        })
    }

    /// 📢️ The localized notices of the retained gesture owner's refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        drawing_fault_notices()
    }

    type Snapshot = DrawingSnapshot;
    type Mutation = DrawingMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = DrawingPresence;
    type PresenceMutation = DrawingPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = DrawingCommand;

    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_draw_drawing_model::DRAWING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = DRAWING_DOCUMENT_SCHEMA;

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        protocol::InteractionTopology { domains: [(DRAWING_INTERACTION_DOMAIN.into(), semio_s_artifact_draw_drawing_editor_interaction::drawing_interaction_topology(doc.snapshot)),(DRAWING_POINT_DOMAIN.into(),semio_s_artifact_draw_drawing_editor_interaction::drawing_point_topology(doc.snapshot))].into() }

})())
}

    /// ✅️ Select all reaches the visible, unlocked top-level layers, and while path points are selected every point of their paths.
    fn interaction_select_all(doc: &ArtifactView<'_, Self::Snapshot>, _view: Option<&semio_framework::ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        let snapshot = doc.snapshot;
        match domain_id {
            DRAWING_INTERACTION_DOMAIN => Some(semio_s_artifact_draw_drawing_editor_commands::edit_selection::reach::select_all(snapshot)),
            DRAWING_POINT_DOMAIN => Some(semio_s_artifact_draw_drawing_editor_interaction::drawing_point_select_all(snapshot, selected)),
            semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN => Some(selected.to_vec()),
            _ => None,
        }
    }

    /// 🧬️ The loaded-parent child projection, read off the snapshot's own derived composition fields;
    /// without it every live envelope load faults `editor did not declare a loaded-parent child
    /// projection` before the decoded document can replace the store.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("drawing.document.child-projection"), error.to_string()))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_draw_drawing_host_arena::drawing_envelope_decode_owner_bundle())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    /// 👥️ Returned local reads retain the actual Draw presence fields and original Arc backing.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(std::sync::Arc::new(semio_framework_value::SharedValueRetirementFactory::<Self::Presence>::default()))
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(std::sync::Arc::new(semio_framework_value::SharedValueRetirementFactory::<Self::Presence>::default()))
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |value| value == &Self::Presence::default()).expect("default Drawing presence is the exact empty terminal")))
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        drawing_document_store_owners_source_demands()
    }

    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(drawing_document_store_owners(grant))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(DrawingArtifactStorePreparationFactory::default()))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        canvas_window::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        canvas_window::transient::register(registry)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        drawing_bounded_proofs()
    }

    fn mounted_job_prepare_snapshot_read(operation: semio_plugin::AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &semio_plugin::WindowConfigOwnerRegistry, window_transients: &semio_plugin::WindowTransientOwnerRegistry, view: Option<&semio_plugin::ViewModel>, _grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
        use semio_s_artifact_draw_drawing_scene_mounted as mounted;
        let panes = view.into_iter().flat_map(|view| &view.window_instances)
            .filter(|window| window.window_kind_id == DRAWING_PLAY_WINDOW_CANVAS)
            .filter_map(|window| {
                let owner = windows.borrow(DRAWING_PLAY_WINDOW_CANVAS, &window.id)?;
                let config = owner.get::<canvas_window::config::DrawingCanvasWindowConfigOwner>()?;
                let (_, state) = window_transients
                    .borrow_committed::<canvas_window::transient::DrawingCanvasWindowTransientOwner>(&window.id, window_transients.document_generation())?;
                let measurement = state.viewport_measurement?;
                let center = config.framed.then_some([config.viewport.x, config.viewport.y]);
                raster_quality::RasterPane::measured(center, [measurement.css_width, measurement.css_height], config.viewport.zoom, measurement.dpr)
            });
        let selection = mounted::with_visual(Some(operation), |scene, _, fresh| {
            if fresh { scene.map(|scene| raster_quality::raster_details(scene, panes)) } else { None }
        });
        let ready = match selection {
            Some(selection) => mounted::prepare_asset_quality(operation, snapshot, selection),
            None => mounted::prepare(operation, snapshot),
        };
        semio_plugin::MountedSnapshotReadPreparation { ready, progress: Default::default() }
    }
    fn mounted_ui_refresh_panel(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, instance: u32) -> Option<&'static str> {
        semio_s_artifact_draw_drawing_scene_mounted::properties_refresh_pending(instance).then_some(DRAWING_PLAY_BODY_PROPERTIES)
    }
    fn take_mounted_ui_refresh_panel(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, instance: u32, panel: &'static str) -> bool {
        panel == DRAWING_PLAY_BODY_PROPERTIES && semio_s_artifact_draw_drawing_scene_mounted::take_properties_refresh(instance)
    }
    fn mounted_deferred_retirement_pending(instance: u32) -> bool { canvas_window::picture_cache_maintenance_pending(instance) || semio_s_artifact_draw_drawing_scene_mounted::raster_preparation_retry_ready(instance) }
    fn take_mounted_pending_effects_retry(instance: u32) -> bool {
        let raster = semio_s_artifact_draw_drawing_scene_mounted::take_raster_preparation_retry(instance);
        let picker = semio_s_artifact_draw_drawing_scene_mounted::take_picker_retry(instance);
        raster || picker
    }
    fn mounted_job_maintenance_phase(instance: u32) -> Option<semio_plugin::MountedOwnerPhaseV1> { (canvas_window::picture_cache_maintenance_pending(instance)||semio_s_artifact_draw_drawing_scene_mounted::maintenance_pending(instance)).then_some(semio_plugin::MountedOwnerPhaseV1::Maintenance) }
    fn mounted_job_maintenance_demands(instance:u32,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(demand)=canvas_window::picture_cache_maintenance_demand(instance,body)? { return Ok(demand); }
        semio_s_artifact_draw_drawing_scene_mounted::maintenance_demands(instance,body)
    }
    fn mounted_job_maintenance_step(instance:u32,cx:&mut semio_framework_job::StepContext<'_>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure>{
        if let Some(step)=canvas_window::maintain_picture_cache(instance,cx,grant)? { return Ok(step); }
        semio_s_artifact_draw_drawing_scene_mounted::maintenance(instance,cx,grant)
    }
    fn mounted_job_close_demands(instance:u32,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(demand)=canvas_window::picture_cache_close_demand(instance,body)? { return Ok(demand); }
        semio_s_artifact_draw_drawing_scene_mounted::close_demands(instance,body)
    }
    fn mounted_job_close_step(instance:u32,cx:&mut semio_framework_job::StepContext<'_>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure>{
        if let Some(step)=canvas_window::close_picture_cache(instance,cx,grant,||semio_s_artifact_draw_drawing_scene_mounted::GeometryOwner::new(instance).begin_close())? { return Ok(step); }
        semio_s_artifact_draw_drawing_scene_mounted::close(instance,cx,grant)
    }
    fn mounted_jobs_terminal_is_empty(instance:u32)->bool{
        canvas_window::picture_cache_is_empty(instance)&&semio_s_artifact_draw_drawing_scene_mounted::terminal_is_empty(instance)
    }
    fn pending_effects(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view: Option<&semio_plugin::ViewModel>) -> Vec<semio_framework::kernel::Effect> {
        semio_s_artifact_draw_drawing_scene_mounted::reconcile(Some(doc.render_operation()), || doc.take_snapshot_read())
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(DrawingInstanceOperationOwner::new())
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(DrawingGestureOperationJobFactory::new(&controller))?;
        registry.register(DrawingBoundedCommandJobFactory::new(&controller))?;
        registry.register(DrawingAddLayerCommandJobFactory::new(&controller))?;
        registry.register(DrawingRegionCommandJobFactory::new(&controller))?;
        registry.register(DrawingImageCommandJobFactory::new(&controller))?;
        registry.register(DrawingImportCommandJobFactory::new(&controller))?;
        registry.register(DrawingExportCommandJobFactory::new(&controller))
    }

    /// 📎️ `importImage` and `importDocument` read picked, dropped and pasted files through the paged natural source.
    const FILE_ACTIONS: &'static [semio_plugin::FileActionSpec] = &[semio_s_artifact_draw_drawing_editor_io_commands::image_stream::FILE_ACTION, semio_s_artifact_draw_drawing_editor_io_commands::document_stream::FILE_ACTION];

    /// 🫴️ The reader of one paged file.
    fn file_action_stream(action: &str, args: Option<&semio_plugin::DslValue>, snapshot: &Self::Snapshot) -> Result<Box<dyn semio_plugin::NaturalFileStream<Vec<Self::Mutation>>>, semio_framework::MediaError> {
        use semio_s_artifact_draw_drawing_editor_io_commands::{document_stream, image_stream};
        match action {
            image_stream::ACTION => image_stream::stream(args, snapshot),
            document_stream::ACTION => document_stream::stream(args, snapshot),
            _ => Err(semio_framework::MediaError::NotImplemented),
        }
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let tool_id = original.tool_id.as_str();
        if DRAWING_EXPORT_TOOL_IDS.contains(&tool_id) {return export_job::build(request, output, cx);}
        if DRAWING_IMAGE_TOOL_IDS.contains(&tool_id) {return image_job::build(request, output, cx);}
        if DRAWING_IMPORT_TOOL_IDS.contains(&tool_id) {return import_job::build(request, output, cx);}
        if DRAWING_REGION_TOOL_IDS.contains(&tool_id) {return region_job::build(request, output, cx);}
        if DRAWING_BOUNDED_TOOL_IDS.contains(&tool_id) || DRAWING_ADD_LAYER_TOOL_IDS.contains(&tool_id) {return drawing_bounded_tool_job(request, output, cx);}
        if DRAWING_GESTURE_TOOL_IDS.contains(&tool_id) {return drawing_gesture_tool_job(request, output, cx);}
        Ok(false)
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_draw_drawing_editor_interaction::config::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<DrawingSnapshot,semio_plugin::Fault>>{Some(||{
        let mut born = semio_s_artifact_draw_drawing_model::default_drawing_document("empty", None);
        born.layers = Default::default();
        Ok(born)
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(drawing_io())
    }

    /// 🎞️ `vector:out` (see `drawing_vector_media`) plus the inherited `document:out` default (the pack
    /// of `doc.snapshot`, replicated inline — overriding `export_media` shadows the trait's provided
    /// body for every port on this app, not just the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, DrawingSnapshot>) -> Result<Media, MediaError> {
        match port {
            "vector:out" => semio_s_artifact_draw_drawing_scene_mounted::with_visual(doc.render_operation(), |prepared, _, fresh| drawing_vector_media(prepared.filter(|_| fresh).map(|scene| &scene.plan), doc.snapshot)),
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🖱️ Canvas and layer-row context menu, see [`context_menu::rows`].
    fn context_menu_with_request_context(request: &semio_plugin::ContextMenuRequest, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        context_menu::rows(request, doc.snapshot, &interaction.selection(DRAWING_INTERACTION_DOMAIN).ids, semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state), view_state, registry)
    }

    fn clipboard_media_type()->Option<MediaType>{Some(semio_s_artifact_draw_drawing_editor_interaction::clipboard::media_type())}

    fn copy_fragment(doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,interaction:&InteractionView<'_>)->Result<semio_plugin::kernel::ClipboardFragment,semio_plugin::kernel::ClipboardError>{
        semio_s_artifact_draw_drawing_editor_interaction::clipboard::copy(doc.snapshot,&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids)
    }

    fn cut_operations(doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,interaction:&InteractionView<'_>)->Vec<DrawingMutation>{
        semio_s_artifact_draw_drawing_editor_interaction::clipboard::cut(doc.snapshot,&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids).unwrap_or_default()
    }

    fn build_reserved_tool_job(request:&mut Option<semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if body.is_none()&&!request.as_ref().is_some_and(|request|DRAWING_CLIPBOARD_RESERVED_IDS.contains(&request.tool_id.as_str())){return Ok(false);}
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<semio_plugin::EditorApp<Self>,crate::clipboard_job::DrawingClipboardJob>(request,body,construction,cx)
    }

    /// 🏷️ `app_commands!`'s generated `command_id()`.
    fn command_id(command: &DrawingCommand) -> &'static str {
        command.command_id()
    }

    /// 🌉️ Shell `{action, args}` → `DrawingCommand` (see `args_bridge`); the trait default refuses
    /// every app action, which left the whole ribbon/palette dead in the React shell.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &DrawingCommand,
        doc: &ArtifactView<'_, DrawingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<DrawingMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        if DRAWING_GESTURE_TOOL_IDS.contains(&command.command_id()) {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.retained-route"), "Drawing gesture commands are reachable only through their exact retained factory owner"));
        }
        let mut session = DrawingSession::new(view_state.map_or(DRAWING_DEFAULT_UTILITY, drawing_active_utility), doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()));
        if let Some(view) = view_state { session.labels = semio_plugin::resolve_labels::<DrawingPlayLabels>(view); }
        session.interaction.ids = interaction.selection(DRAWING_INTERACTION_DOMAIN).ids.clone();
        session.interaction.points = interaction.selection(DRAWING_POINT_DOMAIN).ids.clone();
        session.interaction.options = interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids.clone();
        session.window_config = canvas_window::config::current(cfg);
        let emit = command.dispatch(doc, cfg, &mut session)?;
        semio_s_artifact_draw_drawing_mutations::admit_growth(doc.snapshot, &emit.artifact_mutations)?;
        Ok(emit)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, DrawingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_drawing_body(body_key, doc, &canvas_window::config::current(cfg), &DrawingSession::default().preview(), &[], &[], &[], view_state)
    }

    fn render_with_instance_operation_owner(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, DrawingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
    ) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let preview = match doc.render_operation() {
            Some(operation) => owner
                .with_mut::<DrawingInstanceOperationOwner, _>(|owner| Ok(owner.preview_projection(semio_s_artifact_draw_drawing_scene_mounted::identity(operation), view_state.window_id.as_deref(), drawing_active_utility(view_state), view_state.window_input().is_none())))
                .map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.gesture.preview-owner", error.message))?
                .unwrap_or_default(),
            None => DrawingGesturePreview::default(),
        };
        render_drawing_body(body_key, doc, &canvas_window::config::current(cfg), &preview, &[], &[], &[], view_state)
    }

    fn render_with_peers(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, DrawingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        peers: &semio_plugin::PresencePeersView<'_, DrawingPresence>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if body_key != DRAWING_PLAY_BODY_COMPOSITE {
            return Self::render_with_request_context(owner, body_key, doc, cfg, view_state, transient, interaction, cx);
        }
        render_canvas_body(owner, body_key, doc, cfg, view_state, transient, interaction, peer_gestures(interaction, peers, semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state))).map(Some).map_err(Into::into)
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, DrawingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        if body_key == DRAWING_PLAY_BODY_LAYERS {
            let options = &interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids;
            let query = options.iter().find_map(|id| id.strip_prefix(layers_panel::FIND)).unwrap_or_default();
            let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
            return layers_panel::render(doc.snapshot, semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state), &windows, query).map(semio_plugin::built_to_component_tree);
        }
        if body_key == DRAWING_PLAY_BODY_PROPERTIES {
            let previewed=doc.render_operation().and_then(|operation|semio_s_artifact_draw_drawing_editor_tool::region_preview::request(operation.app_instance_id,operation.canonical_base_revision)).filter(|preview|preview.ids.iter().collect::<std::collections::BTreeSet<_>>()==interaction.selection(DRAWING_INTERACTION_DOMAIN).ids.iter().collect());
            let preview=previewed.as_ref().map(|preview|properties_panel::PathPreview {operation:&preview.operation,distance:preview.distance,join:&preview.join});
            let texts = panel_texts(doc.snapshot, doc.render_operation());
            let render = doc.render_operation();
            use semio_s_artifact_draw_drawing_scene_mounted::{PickerInterest, PickerPreview, set_picker_interest, with_picker_preview};
            let interest = PickerInterest::default();
            let pattern_preview = |index: usize, asset: &semio_framework_value::paged::PagedUtf8<{ usize::MAX }>, id: &str, alt| {
                use properties_panel::PatternPreviewPresentation as Presentation;
                interest.see(index);
                with_picker_preview(render.filter(|_| !cx.is_cancelled()), index, |id| asset.eq_str(id), |preview| match preview {
                    PickerPreview::Pending => { interest.insert(index); Ok(Presentation::Pending) }
                    PickerPreview::Unavailable => Ok(Presentation::Unavailable),
                    PickerPreview::Ready { build, source } => {
                        let source_key = format!("framework.ui.image.source.draw.{build}.{index}");
                        semio_plugin::image_with_paged_source(id, &source_key, source, alt).map(Presentation::Ready)
                    }
                })
            };
            let projection = properties_panel::render_with_preview(doc.snapshot, &interaction.selection(DRAWING_INTERACTION_DOMAIN).ids, &interaction.selection(DRAWING_POINT_DOMAIN).ids, &interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids, preview.as_ref(), &texts, Some(&pattern_preview), semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state), &semio_plugin::TreeWindows::for_body(view_state, body_key))?;
            if let Some(render) = render.filter(|_| !cx.is_cancelled()) { set_picker_interest(render, interest); }
            return Ok(semio_plugin::built_to_component_tree(projection));
        }
        render_canvas_body(owner, body_key, doc, cfg, view_state, transient, interaction, Vec::new())

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn window_measures(_doc: &ArtifactView<'_, DrawingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let Some(window_id) = view_state.window_id.clone() else { return HashMap::new() };
        let (config, labels) = (canvas_window::config::current(cfg), semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state));
        let measures = vec![canvas_window::snapping_options::measure(&config, labels), canvas_window::guide_options::measure(&config, labels)];
        HashMap::from([(window_id, measures)])
    }

    fn tool_measures(_doc: &ArtifactView<'_, DrawingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let (config, labels) = (canvas_window::config::current(cfg), semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state));
        semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.iter().filter_map(|tool| canvas_window::shape_options::measure(&config, labels, tool).map(|measure| ((*tool).into(), vec![measure]))).collect()
    }

    fn window_engagements(doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        semio_s_artifact_draw_drawing_editor_interaction::status::engagements(doc.snapshot.layers.len(),0,String::new(),view_state)
    }

    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, DrawingSnapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        let selection=&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids;
        let mut engagements=semio_s_artifact_draw_drawing_editor_interaction::status::engagements(doc.snapshot.layers.len(),selection.len(),canvas_window::transient::current(transient).engagement_input,view_state);
        if let Some(path)=group_breadcrumb(doc.snapshot,selection,view_state) {
            for engagement in engagements.values_mut() {engagement.status.get_or_insert_default().push(semio_plugin::WindowEngagementStatus {id:"drawing-entered-group".into(),text:path.clone()});}
        }
        engagements
    }
}
//#endregion 🔖️DrawingPlayApp
