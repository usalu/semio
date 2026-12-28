//! 🪟️ Editor implementation of the CAD play app: the world body keys, the interaction scope and the artifact editor trait implementation. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN;
use semio_s_artifact_cad_cad_kit::cad_group_members;
use semio_s_artifact_cad_cad_kit::cad_live_ids;
use semio_s_artifact_cad_cad_kit::cad_select_all;
use semio_s_artifact_cad_cad_kit::cad_io;
use semio_s_artifact_cad_cad_kit::reset_document_effect;
use semio_s_artifact_cad_cad_kit::export_solid_modelspace;
use semio_s_artifact_cad_cad_modes::windows::config::runtime_of;
use semio_s_artifact_cad_cad_kit::clipboard::{cad_clipboard_cut_leaves, cad_clipboard_fragment, cad_clipboard_media_type, cad_clipboard_paste};
use semio_s_artifact_cad_cad_transform::{cad_child_leaves_emit, cad_pane_models, cad_tool_entries_emit};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PastePlacement};
use semio_s_artifact_cad_cad_commands::view::{CAD_DISPLAY_MODE_WORDS, CAD_PICK_FILTER_WORDS, CAD_SECTION_WORDS, CAD_STANDARD_VIEW_WORDS};

//#region 🔖️PlayApp
/// 🖱️ The context menu rows that need a selected object.
const CAD_SELECTION_MENU_ROWS: [&str; 13] = ["translateSelection", "rotateSelection", "scaleSelection", "duplicateObject", "groupSelection", "ungroupSelection", "deleteObject", "copy", "cut", "hideSelection", "hideOthers", "lockSelection", "unlockSelection"];
const CAD_WINDOW_SELECTION_ROWS: [&str; 2] = ["zoomSelection", "isolateSelection"];

fn window_selection_hint(view: &ViewModel) -> String {
    LocalizedLabel::native("Select a visible object in this window", "Ein sichtbares Objekt in diesem Fenster auswählen").resolve(view.terminology, view.locale).to_string()
}

/// 🚫️ Gates the two window commands in the Actions catalogue, retaining its document command state.
pub(super) fn gate_window_view_catalogue(engagement: &mut WindowEngagement, view: &ViewModel) {
    for control in engagement.controls.iter_mut().flatten() {
        if let semio_plugin::WindowEngagementControl::CatalogueState { disabled, reason, .. } = control {
            disabled.extend(CAD_WINDOW_SELECTION_ROWS.map(edit::catalogue::cad_catalogue_row_id));
            *reason = Some(window_selection_hint(view));
        }
    }
}

/// 🖱️ Applies each selection requirement to its own context menu row.
fn cad_selection_gated(mut item: ContextMenuItemSpec, document: Option<&str>, window: Option<&str>) -> ContextMenuItemSpec {
    if let Some(children) = item.children.take() {
        item.children = Some(children.into_iter().map(|child| cad_selection_gated(child, document, window)).collect());
    }
    let reason = if CAD_WINDOW_SELECTION_ROWS.contains(&item.id.as_str()) { window } else if CAD_SELECTION_MENU_ROWS.contains(&item.id.as_str()) { document } else { None };
    if let Some(reason) = reason { item.disabled_because(reason.to_string()) } else { item }
}

/// 🎛️ One row per value of a one-argument command, each named in the viewer's words.
fn cad_menu_choices<'a>(menu: Menu<'a>, action: &str, argument: &str, icon: &str, rows: &[(&str, &str, &str)], words: &dyn Fn(&str, &str) -> String) -> Menu<'a> {
    rows.iter().fold(menu, |menu, (value, english, german)| {
        menu.item(ContextMenuItemSpec {
            id: format!("{action}-{value}"),
            label: Some(words(english, german)),
            icon: Some(icon.to_string()),
            action: Some(action.to_string()),
            args: Some(semio_framework_value::DslValue::object([(argument.to_string(), semio_framework_value::DslValue::String((*value).to_string()))])),
            ..Default::default()
        })
    })
}

/// 🎯️ The four world bodies the `cad` interaction domain paints into.
pub const CAD_WORLD_BODY_KEYS: [&str; 4] = [shape::BODY_KEY, building::BODY_KEY, energy::BODY_KEY, structure_classic::BODY_KEY];

/// 🎯️ `CadPlayApp::interaction_scope`'s pure body — see the method's doc. `None` hands a verb that
/// touched a domain this app does not declare (or none) back to the framework's own answer.
pub fn cad_interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
    use semio_framework::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb;
    if domains.is_empty() || domains.iter().any(|domain| *domain != CAD_INTERACTION_DOMAIN) {
        return None;
    }
    let windows: Vec<String> = CAD_WORLD_BODY_KEYS.iter().map(|key| (*key).to_string()).collect();
    Some(match verb {
        InteractionVerb::Hover => UiDirtyScope::Partial { window_bodies: windows, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false },
        InteractionVerb::Select | InteractionVerb::ClearSelection | InteractionVerb::SelectAll => UiDirtyScope::Partial {
            window_bodies: windows,
            panel_bodies: vec![inspection::CAD_PLAY_BODY_PROPERTIES.to_string(), document::CAD_PLAY_BODY_ARTIFACT.to_string()],
            utilities: false,
            tools: false,
            engagements: true,
            measures: false,
            labels: false,
        },
        InteractionVerb::SetSelectionMode | InteractionVerb::SetGranularity => UiDirtyScope::None,
    })
}

/// 📐️ Declares the owned CAD contribution text projection before payload production.
static CAD_ORIGINAL_HOST_CONTRIBUTIONS: semio_plugin::OriginalHostConfigurationDeclaration<CadConfigMutation> = semio_plugin::OriginalHostConfigurationDeclaration {
    maximum_input_bytes: usize::MAX,
    maximum_output_bytes: usize::MAX,
    projection: semio_plugin::OriginalHostConfigurationProjection::RawText,
    mutation: semio_plugin::OriginalHostConfigurationMutation::Text(|json| CadConfigMutation::SetContributions(SetContributionsEdit { json })),
};

impl ArtifactEditor for CadPlayApp {
    /// 📥️ Declares the exact typed spatial archive input.
    fn original_archive_media_type(port: &str, format_kind: &str) -> Option<semio_framework::MediaType> {
        (port == "spatial:in" && format_kind == "spatial.modelspace").then_some(MediaType { class: MediaClass::ThreeD, form: MediaForm::Value })
    }
    /// 📦️ Admits the source-bound spatial archive producer under the original caller.
    fn begin_original_archive_media(target: semio_plugin::OriginalMediaArchiveTarget<'_>, media: &Media, receiver: &mut Option<Box<dyn semio_plugin::OriginalMediaArchiveProducer>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_s_artifact_cad_cad_io::spatial::producer::SpatialArchiveProducer::admit(target, media, receiver, cx)
    }
    fn owned_mutation_batch_birth_bytes()->Option<usize>{Some(store::MemberStoreOwnedBatch::scaffold_byte_demand::<CadMutation>())}
    fn admit_owned_mutation_batch(values:&mut Option<Vec<CadMutation>>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Result<Option<(store::MemberStoreOwnedBatch,semio_framework_value::retained_clone::RetainedCloneProgress)>,semio_framework_value::ValueError>{store::MemberStoreOwnedBatch::admit(values,grant)}
    /// 📣️ Bilingual notices of the import faults, matched by fault code.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        cad_fault_notices()
    }
    /// ⏳️ Live operation controls appear in every world window; each shows only the operations its own window started.
    fn operation_progress_scope() -> semio_framework::kernel::UiDirtyScope {
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies: CAD_WORLD_BODY_KEYS.iter().map(|key| (*key).to_string()).collect(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_cad_cad_examples::house::source(), semio_s_artifact_cad_cad_examples::source()]
    }
    type Snapshot = CadSnapshot;
    type Mutation = CadMutation;
    type Config = CadConfig;
    type ConfigMutation = CadConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_s_artifact_cad_cad_presence::CadPresence;
    type PresenceMutation = semio_s_artifact_cad_cad_presence::CadPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;
    type Command = CadCommand;
    /// 🧩️ Every pane's model (and the forward-declared drawing) child is an `s.stdio.semio` member.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_cad_cad_model::snapshot::cad_child_restore_projection(snapshot)
    }

    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { Some(semio_plugin::child_projection_paid_demand()) }
    fn child_restore_row_scoped<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_scoped_paid(snapshot, index, frame, effect, progress)
    }
    fn child_restore_row_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_paged_paid(snapshot, index, frame, effect, progress)
    }
    fn owned_child_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { Some(semio_plugin::owned_child_projection_paid_demand()) }
    fn child_restore_row_owned_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::OwnedPagedChildRestoreProjection, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_owned_paged_paid(snapshot, index, frame, effect, progress)
    }
    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)
    }

    /// 📦️ Prepares local pane Models through the same declared Semio member roster.
    fn local_member_genesis() -> Option<store::os_store::member_open::LocalMemberGenesisLauncher<Self::Snapshot, <Self::Members as store::MemberFactory>::Open>> {
        Some(store::os_store::member_open::LocalMemberGenesisLauncher {
            birth_demands: semio_s_artifact_cad_cad_play::local_model_genesis_birth_demands::<<Self::Members as store::MemberFactory>::Open>(),
            launch: |parent, parent_id, request, cx, output| semio_s_artifact_cad_cad_play::launch_local_model_genesis(
                parent, parent_id, request, cx, output,
                semio_s_artifact_stdio_semio::LOCAL_MODEL_MEMBER_SCHEMA,
                semio_s_artifact_stdio_semio::start_local_model_member,
                semio_s_artifact_stdio_semio::local_model_member_demands,
            ),
        })
    }

    /// 🌱️ See [`crate::cad_genesis_child_pack`].
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        semio_s_artifact_cad_cad_play::cad_genesis_child_pack(snapshot, slot, child_id)
    
})())
}

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_s_artifact_cad_cad_presence::retirement::store_disposer())
    }

    /// 🎯️ The framework interaction verbs on the `cad` domain, answered out of this app's own body
    /// table instead of the framework's fallback (every window kind that declares the domain — the
    /// same four bodies — but `Full` for a verb the fallback cannot place). A hover repaints the four
    /// world bodies alone (the four panes share the domain, and only their selection lanes read the
    /// hover); a selection change adds the two panels that render the selection (Inspection and the
    /// Artifact tree); a mode/granularity switch touches nothing this app renders differently.
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        cad_interaction_scope(verb, domains)
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<shape::config::CadShapeWindowConfigOwner>()?;
        registry.register::<building::config::CadBuildingWindowConfigOwner>()?;
        registry.register::<energy::config::CadEnergyWindowConfigOwner>()?;
        registry.register::<structure_classic::config::CadStructureClassicWindowConfigOwner>()
    }

    /// 🫧️ Every world window's engagement transient (design §17.4).
    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        window_transient::register(registry)
    }

    const DIALECT: Dialect = semio_s_artifact_cad_cad_model::snapshot::CAD_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = CAD_DOCUMENT_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(CadArtifactStorePreparationFactory))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(CadConfigStorePreparationFactory))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<CadPlayApp>,
        owner_file: "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.cad.cad@1/*#editor",
        artifact_schema: "cad.scene",
        factory: "CadRetainedCommandJobFactory",
        factory_type: CadRetainedCommandJobFactory,
        contract: cad_retained_contract(),
        tools: [
            "dragAnnotation",
            "patchAnnotation",
            "deleteAnnotation",
            "renameConstructionPlane",
            "deleteConstructionPlane",
            "setConstructionPlane",
            "addNode",
            "renameNode",
            "addLayer",
            "renameLayer",
            "setLayerColor",
            "setLayerMaterial",
            "setLayerHidden",
            "setLayerLocked",
            "moveLayer",
            "deleteLayer",
            "patchCadPlayReference",
            "setReferenceHidden",
            "setReferenceLocked",
            "addObject",
            "patchObject",
            "patchSelection",
            "deleteObject",
            "duplicateObject",
            "groupSelection",
            "ungroupSelection",
            "translateSelection",
            "rotateSelection",
            "scaleSelection",
            "engagementSubmit",
            "worldPointerDown",
            "worldPointerUp",
            "worldToolPick",
            "setCamera",
            "setProjection",
            "setProjectionParam",
            "setDislocateOption",
            "setNodeSelection",
            "setReferenceSelection",
            "referenceHover",
            "engagementInput",
            "engagementPossibleSelect",
            "engagementRepeatLast",
            "engagementAbort",
            "worldPointerMove",
            "previewResult",
            "toggleSun",
            "setSunAzimuth",
            "setSunElevation",
            "setSunIntensity",
            "setContributions",
            "setActiveExample",
            "loadRawRequest",
            "applyTransformation",
            "importCadFile",
            "saveSelected",
            "saveInPlay",
            "saveCurrent",
            "startTool",
            "setStandardView",
            "zoomExtents",
            "zoomSelection",
            "setDisplayMode",
            "setPickFilter",
            "setSectionPlane",
            "setSnap",
            "setGridStep",
            "isolateSelection",
            "endIsolation",
            "hideSelection",
            "hideOthers",
            "showAll",
            "lockSelection",
            "unlockSelection",
            "unlockAll"
        ]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(CadRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !CAD_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || cad_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "CAD command does not match its exact retained tool registration").into());
        }
        let tool_id = original.command.command_id();
        if tool_id == "addObject" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |_| CadAddObjectWork::new());
        }
        if tool_id == "importCadFile" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |_| CadImportFileWork::new());
        }
        if tool_id == "saveCurrent" || tool_id == "saveInPlay" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |_| CadExportWork::new(tool_id));
        }
        if tool_id == "loadRawRequest" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |_| CadImportPickerWork);
        }
        if CAD_RETAINED_CHILD_EDIT_TOOL_IDS.contains(&tool_id) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |_| CadChildEditWork::new(tool_id));
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, CadCommand::command_id, cad_retained_raw_bytes(tool_id), CAD_RETAINED_WORK_ITEMS, false, |request| CadRetainedCommandWork { tool_id, consumed: false })
    }

    fn build_reserved_tool_job(request:&mut Option<semio_plugin::ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let clipboard_resumed=body.as_ref().is_some_and(|job|(&**job as &dyn std::any::Any).is::<semio_plugin::plugin_app_close_prelude::ArtifactReservedRequestJob<EditorApp<CadPlayApp>,CadClipboardWork>>());
        if clipboard_resumed||(body.is_none()&&request.as_ref().is_some_and(|request|matches!(request.tool_id.as_str(),"cut"|"paste")&&matches!(request.input,Some(semio_plugin::ArtifactReservedToolInput::Action{..})))){return semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,CadClipboardWork>(request,body,construction,cx)}
        if let Some(admitted)=semio_plugin::app::admit_editor_clipboard::<Self>(request,body,construction,cx)?{return Ok(admitted)}
        if body.is_none()&&!request.as_ref().is_some_and(|request|request.tool_id=="import-media"){return Ok(false)}
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,CadMediaWork>(request,body,construction,cx)
    }

    fn build_original_picker_job(request: &mut Option<semio_plugin::ArtifactReservedToolJobRequest<EditorApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, CadPickedImportWork>(request, body, construction, cx)
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_cad_cad_config::schema::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<CadSnapshot,semio_plugin::Fault>>{Some(||{
        semio_s_artifact_cad_cad_inferences::house_play_scene()
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(cad_io())
    }

    /// 🎞️ The in-place media importer: `geometry:in` (WORKFLOWS-END-TO-END-TYPED-PORTS port recipe) accepts incoming mesh/brep
    /// geometry from any upstream 3D producer and inserts it as one `insert-element` on the Shape pane's composed model
    /// child, through the same brep kernel every other import path shares (design §20.15); `artifact:in` replaces the document
    /// from its pack. Every other port answers [`MediaError::NotImplemented`]. `spatial:in` is deliberately not served here: its
    /// typed modelspace archive is declared by [`ArtifactEditor::original_archive_media_type`] and produced by
    /// [`ArtifactEditor::begin_original_archive_media`], which the framework selects before this function is reached (the picked
    /// import job and the natural-file media route, both ending in the spatial archive producer), because the document's children must arrive as one archive.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, CadSnapshot>) -> Result<Emit<CadMutation, CadConfigMutation, Self::DraftMutation>, MediaError> {
        if port != "geometry:in" {
            if port != "artifact:in" {
                return Err(MediaError::NotImplemented);
            }
            let MediaPayload::Structured { json, .. } = &media.payload else {
                return Err(MediaError::Payload(port.to_string(), "the artifact:in importer only accepts a Structured (base64 pack) payload".into()));
            };
            let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
            let projection = <CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
            return Ok(Emit { effects: vec![reset_document_effect(&projection)], ..Default::default() });
        }
        cad_import_geometry_media(media, doc).map_err(|fault| MediaError::Payload(port.to_string(), fault.message))
    }

    /// 🎞️ `brep:out` (WORKFLOWS-END-TO-END-TYPED-PORTS port recipe): exports the cad document's current
    /// brep geometry (every pane's solids fused into one modelspace, same as `saveInPlay`'s STEP export)
    /// wrapped as `Media`. Falls through to the default whole-document `document:out` for any other port.
    fn export_media(port: &str, doc: &ArtifactView<'_, CadSnapshot>) -> Result<Media, MediaError> {
        if port != "brep:out" {
            if port != "artifact:out" {
                return Err(MediaError::NotImplemented);
            }
            let media_type = Self::io().map_or(MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep }, |io| io.artifact_media_type);
            let bytes = <CadSnapshot as pack::snapshot::ArtifactPack>::encode_pack(doc.snapshot);
            return Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } });
        }
        let view = CadPlayView::of(doc.snapshot, &doc.children, CadPlayRuntime::default(), CadInteractionSnapshot::default());
        let Some(export) = export_solid_modelspace(&view, "step") else {
            return Err(MediaError::Payload(port.to_string(), "no solids to export".into()));
        };
        let text = match export.data {
            semio_framework_value::DslValue::String(text) => text,
            other => semio_framework_pack_json::to_json_string(&other),
        };
        Ok(Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep }, payload: MediaPayload::Structured { schema: "3d.cad".into(), json: base64_codec::base64_standard_encode(text.as_bytes()) } })
    }

    fn command_id(command: &CadCommand) -> &'static str {
        command.command_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<CadCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        cad_command_from_action(action, args)
    }

    fn original_host_configuration(action: &str) -> Option<&'static semio_plugin::OriginalHostConfigurationDeclaration<Self::ConfigMutation>> {
        (action == "setContributions").then_some(&CAD_ORIGINAL_HOST_CONTRIBUTIONS)
    }


    /// 📏️ A dropped CAD file arrives as a data URL in chunks: the import ceiling in base64 plus the URL head.
    fn import_maximum_bytes(action: &str) -> usize {
        match action {
            "importCadFile" => semio_s_artifact_cad_cad_io::import_admission::CAD_IMPORT_MAXIMUM_BYTES.div_ceil(3) * 4 + 256,
            _ => semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES,
        }
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(cad_clipboard_media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        cad_clipboard_fragment(doc.snapshot, &doc.children, &interaction.selection(CAD_INTERACTION_DOMAIN).ids, false)
    }

    /// 🫂️ Every shown member of a group of the model tree stands for the whole group when it is picked.
    fn interaction_closed_groups(doc: &ArtifactView<'_, CadSnapshot>, domain_id: &str) -> std::collections::BTreeMap<String, String> {
        if domain_id != CAD_INTERACTION_DOMAIN {
            return Default::default();
        }
        cad_group_members(doc.snapshot, &cad_pane_models(doc.snapshot, &doc.children))
    }

    fn interaction_live_ids(doc: &ArtifactView<'_, Self::Snapshot>, domain_id: &str, ids: &[String]) -> Option<Vec<String>> {
        cad_live_ids(&cad_pane_models(doc.snapshot, &doc.children), ids).filter(|_| domain_id == CAD_INTERACTION_DOMAIN)
    }

    fn interaction_select_all(doc: &ArtifactView<'_, Self::Snapshot>, view: Option<&semio_framework::ViewModel>, domain_id: &str, _selected: &[String]) -> Option<Vec<String>> {
        let pane = view.and_then(|view| semio_s_artifact_cad_cad_modes::windows::config::cad_pane_from_view(view).ok());
        (domain_id == CAD_INTERACTION_DOMAIN).then(|| cad_select_all(doc.snapshot, &cad_pane_models(doc.snapshot, &doc.children), pane))
    }

    fn interaction_select_all_with_config(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, CadConfig>, view: Option<&ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        let mut ids = Self::interaction_select_all(doc, view, domain_id, selected)?;
        if cfg.window.is_some() {
            let view = semio_s_artifact_cad_cad_modes::windows::config::current(cfg).view;
            if !view.isolation_hidden_ids.is_empty() {
                ids.retain(|id| view.shows(id));
            }
        }
        Some(ids)
    }

    /// ✂️ The fragment of exactly what [`Self::cut_emit`] removes; it refuses before anything is removed.
    fn cut_fragment(doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        cad_clipboard_fragment(doc.snapshot, &doc.children, &interaction.selection(CAD_INTERACTION_DOMAIN).ids, true)
    }

    fn cut_emit(doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, interaction: &semio_plugin::app::InteractionView<'_>) -> Emit<CadMutation, CadConfigMutation, Self::DraftMutation> {
        let models = cad_pane_models(doc.snapshot, &doc.children);
        let leaves = cad_clipboard_cut_leaves(&models, &doc.snapshot.layers, &interaction.selection(CAD_INTERACTION_DOMAIN).ids);
        cad_child_leaves_emit(&models, None, leaves)
    }

    fn paste_emit(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Emit<CadMutation, CadConfigMutation, Self::DraftMutation>, ClipboardError> {
        let target = cfg.window.and_then(|window| {
            let kind = window.window_kind_id();
            [(shape::WINDOW_KIND_ID, CadPaneId::Shape), (building::WINDOW_KIND_ID, CadPaneId::Building), (energy::WINDOW_KIND_ID, CadPaneId::Energy), (structure_classic::WINDOW_KIND_ID, CadPaneId::StructureClassic)].into_iter().find(|(id, _)| *id == kind).map(|(_, pane)| pane)
        });
        let paste = cad_clipboard_paste(doc.snapshot, &doc.children, fragment, placement, target)?;
        let mut emit = cad_tool_entries_emit(doc, "paste", paste.entries).map_err(ClipboardError::Refused)?;
        emit.artifact_mutations.extend(paste.groups.into_iter().map(|node| CadMutation::CreateNode(semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode { node, index: None })));
        emit.interaction_writes.push(semio_plugin::InteractionWrite::replace(CAD_INTERACTION_DOMAIN, "object", paste.ids));
        Ok(emit)
    }

    fn handle(
        command: &CadCommand,
        doc: &ArtifactView<'_, CadSnapshot>,
        cfg: &ConfigView<'_, CadConfig>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<CadMutation, CadConfigMutation, Self::DraftMutation>, Fault> {
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::from_interaction(interaction), view_state.cloned(), CadWorldWindowTransient::default());
        let emit = command.dispatch(doc, cfg, &mut ctx)?;
        semio_s_artifact_cad_cad_kit::cad_admit_emit(doc.snapshot, &doc.children, emit)
    }

    /// 🕹️ Interaction-less twin of [`Self::render_with_request_context`] (exports, tests, the
    /// framework's own `render_with_request_context` default body): one render implementation
    /// ([`Self::render_body`]) against an empty `"cad"` domain.
    fn render(body_key: &str, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, &CadWorldWindowTransient::default(), CadInteractionSnapshot::default())
    }

    /// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: resolves the live `"cad"` domain (selection +
    /// `"pointer"` hover) once per render and threads it through [`CadPlayView`] into every body —
    /// the world scenes' selected/hovered instance flags and gumball, the engagement HUD's selected
    /// count, the inspection panel's selected-object fields and the document tree's marks.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, CadSnapshot>,
        cfg: &ConfigView<'_, CadConfig>,
        view_state: &ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        Self::render_body(body_key, doc, cfg, view_state, &window_transient::current(transient), CadInteractionSnapshot::from_interaction(interaction))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    /// 🕹️ Interaction-less twin of [`Self::window_engagements_with_request_context`] — the HUD's
    /// selected count reads `0` here, which is correct for an empty `"cad"` domain.
    fn window_engagements(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        Self::window_engagements_body(doc, cfg, view_state, &CadWorldWindowTransient::default(), &[])
    }

    /// 🕹️ The engagement HUD's `"N selected"` status reads the live framework-owned `"cad"` selection —
    /// the same one [`Self::render_with_request_context`] paints the world scenes from, so the HUD and
    /// the viewport can never disagree about what is picked.
    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, CadSnapshot>,
        cfg: &ConfigView<'_, CadConfig>,
        view_state: &ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        Self::window_engagements_body(doc, cfg, view_state, &window_transient::current(transient), &interaction.selection(CAD_INTERACTION_DOMAIN).ids)
    }

    /// 🪟️ Resolves measures for the exact addressed world-window instance.
    fn window_measures(_doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Some(kind) = view_state.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str()) else { return HashMap::new() };
        let runtime = runtime_of(cfg, &CadWorldWindowTransient::default());
        let locale = view_state.locale;
        let (pane, mut measures) = match kind {
            shape::WINDOW_KIND_ID => (CadPaneId::Shape, shape::window_measures(&runtime, locale)),
            building::WINDOW_KIND_ID => (CadPaneId::Building, building::window_measures(&runtime, locale)),
            energy::WINDOW_KIND_ID => (CadPaneId::Energy, energy::window_measures(&runtime, locale)),
            structure_classic::WINDOW_KIND_ID => (CadPaneId::StructureClassic, structure_classic::window_measures(&runtime, locale)),
            _ => return HashMap::new(),
        };
        measures.push(semio_s_artifact_cad_cad_modes::catalogue::cad_window_catalogue(pane, &runtime.view, view_state.terminology, locale));
        HashMap::from([(window_id.to_string(), measures)])
    }

    /// 🖱️ Transform/duplicate/delete section for the World3d context menu, shown with or without a selection so that it can
    /// be discovered; [`Self::context_menu_with_request_context`] says why a row cannot run yet.
    fn context_menu(_request: &ContextMenuRequest, _doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        let words = |english: &str, german: &str| LocalizedLabel::native(english, german).resolve(view_state.terminology, view_state.locale).to_string();
        Menu::of(registry, view_state)
            .action("translateSelection")
            .action("rotateSelection")
            .action("scaleSelection")
            .command("duplicateObject")
            .submenu("cad-clipboard", words("Clipboard and groups", "Zwischenablage und Gruppen"), "clipboard", |menu| menu.command("copy").command("cut").command("paste").separator().command("groupSelection").command("ungroupSelection"))
            .submenu("cad-visibility", words("Visibility and lock", "Sichtbarkeit und Sperre"), "eye", |menu| {
                menu.command("hideSelection").command("hideOthers").command("showAll").command("isolateSelection").command("endIsolation").separator().command("lockSelection").command("unlockSelection").command("unlockAll")
            })
            .submenu("cad-view", words("View", "Ansicht"), "camera", |menu| {
                let menu = menu.command("zoomSelection").command("zoomExtents").separator();
                let menu = cad_menu_choices(menu, "setStandardView", "view", "camera", &CAD_STANDARD_VIEW_WORDS, &words).separator();
                let menu = cad_menu_choices(menu, "setDisplayMode", "mode", "box", &CAD_DISPLAY_MODE_WORDS, &words).separator();
                let menu = cad_menu_choices(menu, "setSectionPlane", "mode", "scissors", &CAD_SECTION_WORDS, &words).separator();
                cad_menu_choices(menu, "setPickFilter", "filter", "mouse-pointer", &CAD_PICK_FILTER_WORDS, &words)
            })
            .destructive_command("deleteAnnotation")
            .destructive_command("deleteObject")
            .build()
    }

    /// 🚫️ The rows that act on the selection stay visible and are disabled, with the reason, while nothing is selected.
    fn context_menu_with_request_context(request: &ContextMenuRequest, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel, interaction: &semio_plugin::app::InteractionView<'_>, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        let items = Self::context_menu(request, doc, cfg, view_state, registry);
        let selected = interaction.selection(CAD_INTERACTION_DOMAIN);
        let document = selected.ids.is_empty().then(|| LocalizedLabel::native("Select an object first", "Zuerst ein Objekt auswählen").resolve(view_state.terminology, view_state.locale).to_string());
        let shown = !selected.ids.is_empty() && edit::windows::config::cad_pane_from_view(view_state).is_ok_and(|pane| {
            let panes = CadComposedPanes::compose(doc.snapshot, &doc.children);
            let config = edit::windows::config::current(cfg);
            semio_s_artifact_cad_cad_kit::cad_has_visible_selection(doc.snapshot, &panes.pane(pane).objects, &config.view, &selected.ids)
        });
        let window = (!shown).then(|| document.clone().unwrap_or_else(|| window_selection_hint(view_state)));
        items.into_iter().map(|item| cad_selection_gated(item, document.as_deref(), window.as_deref())).collect()
    }
}
//#endregion 🔖️PlayApp

#[cfg(test)]
mod archive_media_tests {
    use super::*;

    #[test]
    fn declared_spatial_port_matches_only_the_exact_archive_format() {
        let io = cad_io();
        let port = io.ports.iter().find(|port| port.id == "spatial:in").expect("spatial input port");
        assert_eq!(<CadPlayApp as ArtifactEditor>::original_archive_media_type("spatial:in", "spatial.modelspace"), Some(port.media_type));
        assert!(io.import_formats.iter().any(|format| format == "spatial.modelspace"));
        assert_eq!(<CadPlayApp as ArtifactEditor>::original_archive_media_type("geometry:in", "spatial.modelspace"), None);
        assert_eq!(<CadPlayApp as ArtifactEditor>::original_archive_media_type("spatial:in", "json"), None);
    }
}
