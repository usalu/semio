//! 🎛️ Artifact editor of the remodeling editor: the dispatch-only implementation of the artifact editor trait for the remodeling play app. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;
use super::file_work::{self, MeshFileWork, RemodelingMeshFileJobFactory};
use semio_s_artifact_remodel_remodeling_mesh_edit::editor::remodeling::mesh_edit_session;
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_export;

//#region 🔖️RemodelingPlayApp
/// 🚪️ Largest staged import of the picking verbs: `MEDIA_IMPORT_STAGED_MAXIMUM_BYTES` of the shell, so that every file the shell
/// admits arrives, whatever the framework default is.
pub(super) const REMODELING_IMPORT_MAXIMUM_BYTES: usize = 1792 * semio_framework::kernel::IMPORT_CHUNK_BYTES;

#[cfg(test)]
#[path="🧪️import-limit/🦀️.rs"]
mod import_limit_tests;

#[cfg(test)]
#[path="🧪️host-event/🦀️.rs"]
mod host_event_birth_tests;

/// 🧾️ Proof owner of the retained command routes.
struct RemodelingRetainedProofs;

impl RemodelingRetainedProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RemodelingPlayApp>,
        owner_file: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.remodel.remodeling@1/*#editor",
        artifact_schema: "remodeling.scene",
        factory: "RemodelingRetainedCommandJobFactory",
        factory_type: RemodelingRetainedCommandJobFactory,
        contract: remodeling_retained_contract(),
        tools: [
            "importFramePayload", "importVideoFramePayload", "importVideoDone", "importVideoBytesPayload",
            "addStream", "removeStream", "togglePhoto", "removePhoto", "setStreamSync",
            "editCalibration", "calibrateCameras", "addGcp", "removeGcp", "placeGcpObservation",
            "setIngestParams", "setFeatureParams", "setMatchParams", "setSfmParams", "setDenseParams", "setMeshParams", "setMotionParams", "setGeoParams",
            "resetPlaceholderMesh", "clearSparse", "clearDense", "clearMeshResult", "clearTracks", "clearGeoProducts", "clearResult",
            "setCamera", "setLayerVisibility", "setFrameCursor", "setReportTable", "importFrames", "importVideo", "exportQcReport",
            "setActiveExample", "importAbort", "playFrames", "applyPreset", "setMeshEdit", "setInspection", "faceSelection", "worldPointerDown", "worldPointerMove", "worldPointerUp",
            "setDisplayMode", "worldPick", "previousCamera", "nextCamera", "viewCamera",
            "alignTool", "worldToolPick", "alignScale", "alignUnit", "alignGround", "resetPlacement", "setPlacement", "proposeRegion", "clearRegion", "setRegion", "relocateTargetVolume",
            "importModel", "importModelFile", "exportModel", "setExportOption", "setCameraPosition", "setCameraPoseMode"
        ]
    }
}

/// 🧾️ Proof owner of the mesh file export.
struct RemodelingMeshFileProofs;

impl RemodelingMeshFileProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RemodelingPlayApp>,
        owner_file: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.remodel.remodeling@1/*#editor",
        artifact_schema: "remodeling.scene",
        factory: "RemodelingMeshFileJobFactory",
        factory_type: RemodelingMeshFileJobFactory,
        contract: file_work::contract(),
        tools: ["exportMeshFile"]
    }
}

struct GalleryPreviewProofs;
impl GalleryPreviewProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RemodelingPlayApp>,
        owner_file: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.remodel.remodeling@1/*#editor",
        artifact_schema: "remodeling.scene",
        factory: "GalleryPreviewFactory",
        factory_type: gallery_preview::GalleryPreviewFactory,
        contract: gallery_preview::contract(),
        tools: ["prepareGalleryPreview"]
    }
}

impl ArtifactEditor for RemodelingPlayApp {
    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache::ModelPreviewCache::new())
    }
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 22]> = std::sync::LazyLock::new(|| {
            [
            ("remodeling.import.open", LocalizedLabel::native("An import is still running in this window.", "In diesem Fenster läuft noch ein Import.")),
            ("remodeling.import.window-required", LocalizedLabel::native("A streamed import needs an open window.", "Ein gestreamter Import braucht ein geöffnetes Fenster.")),
            ("remodeling.stream.unknown-camera", LocalizedLabel::native("This camera is not calibrated in the document.", "Diese Kamera ist im Dokument nicht kalibriert.")),
            ("remodeling.qc-report.missing", LocalizedLabel::native("There is no quality report to export yet.", "Es gibt noch keinen Qualitätsbericht zum Exportieren.")),
            ("remodeling.mesh-file.empty", LocalizedLabel::native("There is no mesh to export yet. Run a reconstruction first.", "Noch kein Netz zum Exportieren. Zuerst eine Rekonstruktion starten.")),
            ("remodeling.mesh-file.too-large", LocalizedLabel::native("This file would be larger than one download (32 MiB). Lower the target triangle or point count.", "Diese Datei wäre größer als ein Download (32 MiB). Die Ziel-Dreiecks- oder Punktzahl senken.")),
            ("remodeling.mesh-file.texture-too-large", LocalizedLabel::native("This file would be larger than one download (32 MiB). Choose a smaller texture size, such as 2048 or 1024.", "Diese Datei wäre größer als ein Download (32 MiB). Eine kleinere Texturgröße wählen, etwa 2048 oder 1024.")),
            ("remodeling.mesh-file.no-cloud", LocalizedLabel::native("There is no point cloud to export yet. Run a reconstruction first.", "Noch keine Punktwolke zum Exportieren. Zuerst eine Rekonstruktion starten.")),
            ("remodeling.mesh-file.texture", LocalizedLabel::native("The texture cannot be resized. Export it at its original size.", "Die Textur lässt sich nicht verkleinern. In Originalgröße exportieren.")),
            ("remodeling.mesh-file.options", LocalizedLabel::native("This file kind does not offer the chosen option.", "Diese Dateiart bietet die gewählte Option nicht.")),
            ("remodeling.faces.none", LocalizedLabel::native("No face is selected. Click faces or draw a rectangle first.", "Keine Fläche ausgewählt. Zuerst Flächen anklicken oder ein Rechteck aufziehen.")),
            ("remodeling.faces.utility", LocalizedLabel::native("Choose Select faces in the Model window first.", "Zuerst im Modellfenster Flächen wählen aktivieren.")),
            ("remodeling.align.no-mesh", LocalizedLabel::native("Points are picked on the mesh. Reconstruct or import a mesh first.", "Punkte werden auf dem Netz gewählt. Zuerst ein Netz rekonstruieren oder importieren.")),
            ("remodeling.align.no-cloud", LocalizedLabel::native("A region needs a sparse point cloud. Run a reconstruction first.", "Ein Arbeitsbereich braucht eine dünne Punktwolke. Zuerst eine Rekonstruktion starten.")),
            ("remodeling.align.no-region", LocalizedLabel::native("There is no region yet. Propose one first.", "Noch kein Arbeitsbereich. Zuerst einen vorschlagen lassen.")),
            ("remodeling.align.no-ground", LocalizedLabel::native("No ground plane was found automatically. Pick three points on the ground instead.", "Keine Bodenebene gefunden. Stattdessen drei Punkte auf dem Boden wählen.")),
            ("remodeling.align.collinear", LocalizedLabel::native("The three points lie on one line. Pick them again.", "Die drei Punkte liegen auf einer Geraden. Bitte neu wählen.")),
            ("remodeling.align.no-points", LocalizedLabel::native("Pick the two points first.", "Zuerst die zwei Punkte wählen.")),
            ("remodeling.align.number", LocalizedLabel::native("This is not a number.", "Das ist keine Zahl.")),
            ("remodeling.align.value", LocalizedLabel::native("This value is not allowed here.", "Dieser Wert ist hier nicht erlaubt.")),
            ("remodeling.faces.too-many", LocalizedLabel::native("More than 131,072 faces are selected. Select a smaller area or simplify the mesh first.", "Mehr als 131.072 Flächen sind ausgewählt. Einen kleineren Bereich wählen oder das Netz zuerst vereinfachen.")),
            ("remodeling.retained.extent", LocalizedLabel::native("The document is too large for this action.", "Das Dokument ist für diese Aktion zu groß.")),
            ]
        });
        &*NOTICES
    }

    type Snapshot = RemodelingSnapshot;
    type Mutation = RemodelingMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = transient::RemodelingTransient;
    type TransientMutation = transient::RemodelingTransientMutation;

    type Command = RemodelingCommand;

    const DIALECT: Dialect = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;

    /// 📬️ The document lane's one-item retained preparation — the framework's generic bounded
    /// preparation (the shooting/dag/trinity precedent), never a copied preparation factory. Without one,
    /// every route declaring `ArtifactToolPublicationLane::Artifact` is registered with an unsupported
    /// publication contract and stays dispatch-dead, no matter how it is classified. Item-count
    /// admission (`REMODELING_RETAINED_WORK_ITEMS`) is `remodeling_retained_extent`'s at dispatch.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, store::os_store::ColdMutationApplyFactory<Self::Snapshot, Self::Mutation>>(semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0)
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        let catalog = store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(
            grant,
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
            store::os_store::ColdMutationApplyFactory::<Self::Snapshot, Self::Mutation>::default,
        );
        Some(catalog.map(|(mut owners, progress)| {
            owners.operation_wire = store::os_store::original_edit::with_original_edit_message(owners.operation_wire);
            (owners, progress)
        }))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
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
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    /// 🫧️ Every window kind's transient partition — where the import a window started lives between its dispatches.
    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        transient::register(registry)
    }

    /// 📨️ A closing window aborts the import it started with zero trace; every other host fact leaves an import running.
    fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
        if !matches!(event,semio_plugin::HostEvent::Retiring{..}){return None}let header=std::mem::size_of::<RemodelingCommand>();Some(semio_framework_value::RetirementDemand{copy_bytes:header.saturating_mul(2).saturating_add(7),capacity_bytes:header.saturating_add(7),depth:1,..Default::default()})
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<RemodelingCommand> {
        match event {
            semio_plugin::HostEvent::Retiring { .. } => Some(RemodelingCommand::ImportAbort(import_abort::ImportAbort { reason: Some("retired".to_string()) })),
            _ => None,
        }
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<model::windows::model::config::RemodelingModelWindowConfigOwner>()?;
        registry.register::<capture::windows::frames::config::RemodelingFramesWindowConfigOwner>()?;
        registry.register::<analyze::windows::report::config::RemodelingReportWindowConfigOwner>()
    }

    /// 🧾️ The proofs of the retained command routes and of the resumable mesh file export.
    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = RemodelingRetainedProofs::bounded_first_step_tool_proofs();
        proofs.extend(RemodelingMeshFileProofs::bounded_first_step_tool_proofs());
        proofs.extend(GalleryPreviewProofs::bounded_first_step_tool_proofs());
        proofs
    }

    fn tool_run_blocker(tool_id: &str, snapshot: &Self::Snapshot) -> Option<LocalizedLabel> {
        if tool_id == model::tools::mesh_edit::TOOL_ID {
            return (snapshot.results.mesh.source == semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource::Placeholder).then(|| LocalizedLabel::native("Reconstruct or import a mesh first", "Zuerst ein Netz rekonstruieren oder importieren"));
        }
        (tool_id == model::tools::reconstruction::TOOL_ID && snapshot.streams.is_empty()).then(|| LocalizedLabel::native("Import photos or a video first", "Zuerst Fotos oder ein Video importieren"))
    }
    /// ⏯️ The reconstruction tool's run job over the run's base, and its finalize revalidation over the head
    /// (`📋️tool-run-contract.md` §3.7).
    fn operation_progress_total(tool_id: &str) -> Option<u64> {
        (tool_id == "exportMeshFile").then_some(100)
    }

    /// 🔄️ An advancing operation refreshes the Export tab, which shows it with its Cancel button.
    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![export_panel::REMODELING_PLAY_BODY_EXPORT.into()], utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    /// 🤝️ The Frames measures show the picture selected anywhere, like the window body.
    fn window_measures_with_request_context(doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, transient: &semio_plugin::TransientView<'_, Self::Transient>, _interaction: &semio_plugin::app::InteractionView<'_>) -> HashMap<String, Vec<WindowMeasure>> {
        let mut measures = Self::window_measures(doc, cfg, view_state);
        if let Some(shown) = measures.get_mut(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES) {
            let mut config = capture::windows::frames::config::current(cfg);
            let cursor = transient.snapshot;
            config.frame_cursor = capture::windows::frames::followed(&config.frame_cursor, cursor.stream_id.as_deref(), cursor.frame_index);
            *shown = capture::windows::frames::window_measures(doc.snapshot, &config, remodeling_labels(view_state));
            shown.extend(capture::windows::frames::camera_position_measure(doc.snapshot, &config, view_state.locale));
        }
        if let Some(shown) = measures.get_mut(model::windows::model::REMODELING_PLAY_WINDOW_MAIN) {
            shown.extend(model::windows::model::camera_position_measure(doc.snapshot, transient.snapshot, view_state.locale));
        }
        measures
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        if request.tool_id == model::tools::mesh_edit::TOOL_ID {
            let provisional = u32::try_from(request.provisional.len()).map_err(|_| Fault::from("remodeling.mesh-edit.provisional-count"))?;
            return Ok(Some(match request.purpose {
                ToolRunJobPurpose::Run => {
                    let plan = model::windows::model::config::from_snapshot(request.window_config.as_ref()).mesh_edit.plan(request.snapshot.region.as_ref());
                    Box::new(mesh_edit_session::MeshEditRunJob::new(request.identity, request.snapshot, plan, provisional))
                }
                ToolRunJobPurpose::Revalidate => Box::new(mesh_edit_session::MeshEditRevalidateJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),
            }));
        }
        if request.tool_id != model::tools::reconstruction::TOOL_ID {
            return Ok(None);
        }
        let provisional = u32::try_from(request.provisional.len()).map_err(|_| Fault::from("remodeling.reconstruction.provisional-count"))?;
        Ok(Some(match request.purpose {
            ToolRunJobPurpose::Run => Box::new(ReconstructionRunJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),
            ToolRunJobPurpose::Revalidate => Box::new(ReconstructionRevalidateJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),
        }))
    }

    /// 📏️ Photo, video-frame and video-bytes picks may stage a whole camera file; every other verb keeps the default.
    fn import_maximum_bytes(action: &str) -> usize {
        match action {
            "importFramePayload" | "importVideoFramePayload" | "importVideoBytesPayload" | "importModelFile" => REMODELING_IMPORT_MAXIMUM_BYTES,
            _ => semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES,
        }
    }

    /// 📨️ The picking verbs carry whole files, so their command wire may be as large as one retained import; every other
    /// verb keeps the runtime's bound.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        static PROVIDER: semio_plugin::OriginalActionCommandBridge<RemodelingCommand> = semio_plugin::OriginalActionCommandBridge(<RemodelingPlayApp as ArtifactEditor>::command_from_action, |command| match command.command_id() {
            "importFramePayload" | "importVideoFramePayload" | "importVideoBytesPayload" | "importModelFile" => REMODELING_RETAINED_RAW_BYTES,
            _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
        });
        Some(&PROVIDER)
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(RemodelingRetainedCommandJobFactory::new(&controller))?;
        registry.register(gallery_preview::GalleryPreviewFactory::new(&controller))?;
        registry.register(RemodelingMeshFileJobFactory::new(&controller))?;
        registry.register(mesh_export::MeshExportFactory::<EditorApp<Self>>::new(&controller))?;
        registry.register(semio_plugin::native_snapshot_export::NativeSnapshotPackExportFactory::<EditorApp<Self>>::new(&controller))
    }

    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>, output: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction:&mut semio_plugin::MediaConstruction,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        match request.as_ref().map(|request| request.port.as_str()) {
            Some(mesh_export::PORT) => mesh_export::MeshExportJob::<EditorApp<Self>>::admit_original(request, output, construction, cx),
            Some(semio_plugin::native_snapshot_export::SNAPSHOT_PACK_PORT) | None => semio_plugin::native_snapshot_export::NativeSnapshotPackExportJob::<EditorApp<Self>>::admit_original(request, output, construction, cx),
            _ => Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::UnsupportedOwner, "Remodeling media port has no registered resumable producer").into()),
        }
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if original.tool_id == PREPARE_GALLERY_PREVIEW {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RemodelingCommand::command_id, 8192, 1, false, |_| gallery_preview::PhotoPreviewWork::new());
        }
        if original.tool_id == file_work::TOOL_ID {
            if original.command.command_id() != file_work::TOOL_ID {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Remodeling command does not match its exact registered tool").into());
            }
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RemodelingCommand::command_id, file_work::RAW_BYTES, REMODELING_RETAINED_WORK_ITEMS, false, |_| MeshFileWork::default());
        }
        if !REMODELING_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Remodeling command does not match its exact registered tool").into());
        }
        if remodeling_retained_extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Remodeling bounded route exceeded its declared work extent").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RemodelingCommand::command_id, REMODELING_RETAINED_RAW_BYTES, REMODELING_RETAINED_WORK_ITEMS, false, |request| RemodelingWindowCommandWork::new(tool_id))
    }

    /// 🚀️ Boots on the registered boot example when its committed text parses, falling back to the
    /// artifact's own `default_remodeling_scene()` otherwise — the same shape `🧱️block`'s
    /// `default_block2d_snapshot()` uses, so an unparsable example degrades instead of panicking.
    fn reference_birth()->Option<fn()->Result<RemodelingSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::boot_snapshot())
    })}

    fn io() -> Option<AppIo> {
        Some(remodeling_io())
    }

    /// 🎞️ `mesh:out` (the current reconstructed mesh, GLB-encoded) plus the inherited `document:out`
    /// default (the pack of `doc.snapshot`, replicated inline — overriding `export_media` shadows the
    /// trait's provided body for every port, not just the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, RemodelingSnapshot>) -> Result<Media, MediaError> {
        match port {
            "mesh:out" => {
                let mut mesh =
                    semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_remodeling_result_mesh(&doc.snapshot).ok_or_else(|| MediaError::Payload(port.to_string(), "mesh:out: no reconstructed or imported mesh is available".into()))?;
                let placement = &doc.snapshot.placement;
                let turn = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Placement { rotation_wxyz: placement.rotation_wxyz, ..Default::default() };
                for point in mesh.positions.as_chunks_mut::<3>().0 {
                    *point = placement.world(point.map(f64::from)).map(|value| value as f32);
                }
                for normal in mesh.normals.as_chunks_mut::<3>().0 {
                    *normal = turn.world(normal.map(f64::from)).map(|value| value as f32);
                }
                let bytes = MeshExporter::export(&GlbExporter, &mesh).map_err(|error| MediaError::Payload(port.to_string(), error))?;
                Ok(Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh }, payload: MediaPayload::Structured { schema: "3d.mesh".into(), json: base64_codec::base64_standard_encode(bytes) } })
            }
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🎞️ `photos:in` — inserts an incoming photo as one new frame on the well-known
    /// `REMODELING_WORKFLOW_PHOTOS_STREAM_ID` image-sequence stream (creating it on the first import).
    /// `document:in` stays `MediaError::NotImplemented`, unchanged from the inherited default: remodeling
    /// has no whole-document-replace `Mutation` variant to satisfy `whole_document_mutation`
    /// (`RemodelingMutation` is deliberately field-granular — see that enum's doc comment).
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, RemodelingSnapshot>) -> Result<Emit<RemodelingMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "photos:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "photos:in only accepts a Structured base64-image payload".into()));
                };
                let bytes = base64_codec::base64_standard_decode(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                    "image/png"
                } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
                    "image/jpeg"
                } else {
                    return Err(MediaError::Payload(port.to_string(), "photos:in requires PNG or JPEG image bytes".into()));
                };
                let scene = doc.snapshot;
                let photo = prepare_photo(bytes, mime, scene.params.ingest.downscale_long_edge_px, MAX_STILL_PIXELS as usize).map_err(|error| MediaError::Payload(port.to_string(), format!("photos:in cannot decode the image payload: {error}")))?;
                let base = REMODELING_WORKFLOW_PHOTOS_STREAM_ID;
                let ordinal = |id: &str| id.strip_prefix(base).and_then(|rest| if rest.is_empty() { Some(1) } else { rest.strip_prefix('-')?.parse::<u32>().ok() });
                let candidates: Vec<String> = scene.streams.iter().filter(|stream| ordinal(&stream.id).is_some()).map(|stream| stream.id.clone()).collect();
                let stream_id = matching_photo_stream(scene, &candidates, (photo.width, photo.height), photo.focal_pixels).unwrap_or_else(|| match candidates.iter().filter_map(|id| ordinal(id)).max() {
                    Some(last) => format!("{base}-{}", last.saturating_add(1)),
                    None => base.to_string(),
                });
                let asset_prefix = format!("{stream_id}-frame-");
                let reserved = scene.streams.iter().filter(|stream| stream.id == stream_id).flat_map(|stream| stream.frames.iter().map(|frame| frame.index))
                    .chain(scene.assets.iter().filter_map(|(id, _)| id.strip_prefix(&asset_prefix)?.parse::<u32>().ok())).max();
                let frame_index = match reserved {
                    Some(index) => index.checked_add(1).ok_or_else(|| MediaError::Payload(port.to_string(), "photos:in exhausted the frame index range".into()))?,
                    None => 0,
                };
                let position: u32 = scene.streams.iter().filter(|stream| ordinal(&stream.id).is_some()).map(|stream| stream.frames.len() as u32).sum();
                let frame = FrameRef { index: frame_index, timestamp_ms: f64::from(position.max(frame_index)) * 1000.0 / 30.0, asset_id: format!("{stream_id}-frame-{frame_index}") };
                let camera = photo.focal_pixels.filter(|_| !candidates.contains(&stream_id)).map(|focal_pixels| photo_calibration(format!("{stream_id}-camera"), &PhotoCamera { name: photo.camera_name.clone(), focal_pixels, width: photo.width, height: photo.height }));
                let asset = ImageAsset { mime: photo.mime, data: base64_codec::base64_standard_encode(&photo.bytes), width: photo.width, height: photo.height };
                let mut mutations = stored_asset_mutations(scene, &frame.asset_id, &asset);
                if mutations.is_empty() {
                    return Err(MediaError::Payload(port.to_string(), "photos:in carries no base64 image".into()));
                }
                let creates = !candidates.contains(&stream_id);
                mutations.extend(frame_mutations(&stream_id, "Workflow Photos", frame, creates, camera));
                Ok(Emit::mutations(mutations))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &RemodelingCommand) -> &'static str {
        command.command_id()
    }

    /// 🌉️ Host action id + JSON args → typed command. **Forward-fix, not a preserved behaviour**: the
    /// pre-migration `remodeling_ui` never implemented this at all, so every one of remodeling's own actions
    /// (the media drop zone, the layer toggles, every command-palette entry) fell through to the
    /// framework's reserved-action error and could only be reached by a direct `dispatch_typed` —
    /// i.e. the whole manifest surface was dead from the host's side. Arg keys are the camelCase ids
    /// declared in `🔖️Manifest`; each is read leniently (a missing setting keeps the document's value) because
    /// `effective_action_args` stages defaults before dispatch and select-typed args arrive as strings.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<RemodelingCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &RemodelingCommand,
        doc: &ArtifactView<'_, RemodelingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<RemodelingMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        let mut emit = remodeling_dispatch(command, doc, cfg, _view_state)?;
        if let Some(view) = _view_state {
            if let Some(mutation) = remodeling_window_config_mutation(command, cfg.window, view)? { emit.window_config_mutations.push(mutation); }
        }
        Ok(emit)
    }

    /// 📣️ Announces an ended reconstruction run once, to whoever looked away.
    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::Effect> {
        let mut effects = gallery_preview_schedule::pending_effects(owner, doc, cfg, view);
        effects.extend(model_preview_schedule::pending_effects(owner, doc, cfg, view));
        if let (Some(view), Some(run)) = (view, doc.tool_run().filter(|run| run.tool_id == model::tools::reconstruction::TOOL_ID)) {
            effects.extend(semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::announce_run_end(run.identity.id, run.state, remodeling_labels(view)).map(|message| semio_plugin::Effect::Notify { message }));
        }
        effects
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let no_preview = |_: &str| -> Option<&[u8]> { None };
        remodeling_render_body(body_key, doc, cfg, view_state, &transient::RemodelingTransient::default(), None, None, Some(&no_preview))
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, RemodelingSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let faces = face_commands::face_utility(view_state);
        let measuring = view_state.window_utility(None) == Some(model::windows::model::MEASURE_TOOL) && transient.snapshot.align_tool.is_none();
        let measured = measuring.then(|| transient::RemodelingTransient { align_tool: Some(model::windows::model::MEASURE_TOOL.into()), ..transient.snapshot.clone() });
        if body_key == capture::windows::frames::REMODELING_PLAY_BODY_FRAMES {
            if let Some(operation) = doc.render_operation() {
                if let Some(rendered) = owner.inspect_original::<semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache::ModelPreviewCache, _>(|cache| {
                    let preview = |asset: &str| {
                        let source = &doc.snapshot.assets.get(asset)?.child_id;
                        let png = cache.lookup(operation.generation.0, source)?;
                        Some(format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(png)))
                    };
                    remodeling_render_body(body_key, doc, cfg, view_state, measured.as_ref().unwrap_or(transient.snapshot), faces, Some(&preview), None)
                })? { return rendered.map(Some).map_err(Into::into); }
            }
        }
        if body_key == model::windows::model::REMODELING_PLAY_BODY_MAIN {
            if let (Some(operation), Some(window)) = (doc.render_operation(), cfg.window.filter(|window| window.get::<model::windows::model::config::RemodelingModelWindowConfigOwner>().is_some() && view_state.window_id.as_deref().or(view_state.focused_window_id.as_deref()) == Some(window.window_id()))) {
                use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache::{ModelPreviewCache, PreviewDocumentStamp};
                let cursor = measured.as_ref().unwrap_or(transient.snapshot);
                let selected = model::windows::model::selected_camera(doc.snapshot, cursor).unwrap_or_default();
                let stamp = PreviewDocumentStamp { generation: operation.generation.0, revision: operation.canonical_base_revision, provisional: doc.provisional_generation() };
                let (bytes, work) = ModelPreviewCache::model_selection_cost(window.window_id(), &selected);
                if !_cx.charge_work_units(work) || !_cx.charge_retained_item(bytes, 0, 0)? { return Ok(None); }
                if owner.with_original_mut::<ModelPreviewCache, _>(|cache| {
                    cache.observe_model_selection(stamp, window.window_id(), window.revision(), &selected);
                    Ok(())
                })?.is_none() { return Ok(None); }
                if let Some(rendered) = owner.inspect_original::<ModelPreviewCache, _>(|cache| {
                    let preview = |source: &str| cache.lookup(operation.generation.0, source);
                    remodeling_render_body(body_key, doc, cfg, view_state, cursor, faces, None, Some(&preview))
                })? { return rendered.map(Some).map_err(Into::into); }
            }
        }
        let no_preview = |_: &str| -> Option<&[u8]> { None };
        let rendered = remodeling_render_body(body_key, doc, cfg, view_state, measured.as_ref().unwrap_or(transient.snapshot), faces, None, Some(&no_preview));
        rendered.map(Some).map_err(Into::into)
    }

    /// 👁️ Dynamic per-render window measures — the Model window's layer toggles must reflect the LIVE
    /// config, so they are supplied here rather than frozen into the manifest.
    fn retained_typed_window_config_target<'a>(verb: &str, command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
        if let RemodelingCommand::PrepareGalleryPreview(payload) = command {
            let kind = view.and_then(|view| view.window_instances.iter().find(|window| window.id == payload.window_id)).map(|window| window.window_kind_id.as_str());
            return Ok(match kind {
                Some(model::windows::model::REMODELING_PLAY_WINDOW_MAIN) => Some((&payload.window_id, model::windows::model::REMODELING_PLAY_WINDOW_MAIN)),
                Some(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES) | None => Some((&payload.window_id, capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES)),
                _ => None,
            });
        }
        if let RemodelingCommand::PlayFrames(play) = command {
            if let Some(window_id) = play.window_id.as_deref() {
                return Ok(Some((window_id, capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES)));
            }
        }
        Self::retained_window_config_target(verb, view)
    }

    fn window_measures(doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = remodeling_labels(view_state);
        let Some(kind) = view_state.window_id.as_deref().and_then(|id| view_state.window_instances.iter().find(|window| window.id == id)).map(|window| window.window_kind_id.as_str()) else { return HashMap::new() };
        let measures = match kind {
            model::windows::model::REMODELING_PLAY_WINDOW_MAIN => model::windows::model::window_measures(doc.snapshot, &model::windows::model::config::current(cfg), labels),
            capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES => capture::windows::frames::window_measures(doc.snapshot, &capture::windows::frames::config::current(cfg), labels),
            analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT => analyze::windows::report::window_measures(&analyze::windows::report::config::current(cfg), labels),
            _ => return HashMap::new(),
        };
        HashMap::from([(kind.to_string(), measures)])
    }
}

/// ⏯️ The run a window of this document shows: the ledger's identity and state, and the progress the run last published.
fn shown_run<'a>(doc: &'a ArtifactView<'_, RemodelingSnapshot>) -> Option<model::windows::model::run_view::RunState<'a>> {
    let run = doc.tool_run_poll()?;
    Some(model::windows::model::run_view::RunState { tool_id: run.tool_id, state: run.state, progress: doc.original_tool_run().filter(|shown| shown.identity == run.identity).map(|shown| shown.progress), ending: semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::run_ending(run.identity.id) })
}

/// 🖼️ One window or panel body over the document, the window's config and the time cursor.
fn remodeling_render_body<'a>(body_key: &str, doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, cursor: &transient::RemodelingTransient, faces: Option<bool>, prepared: Option<&dyn Fn(&str) -> Option<String>>, model_prepared: Option<&dyn Fn(&str) -> Option<&'a [u8]>>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let scene = doc.snapshot;
        let labels = remodeling_labels(view_state);
        let built = match body_key {
            model::windows::model::REMODELING_PLAY_BODY_MAIN => {
                let mut config = model::windows::model::config::current(cfg);
                if doc.tool_run_poll().is_some_and(|run| run.tool_id == model::tools::mesh_edit::TOOL_ID) { config.view.representation = "reconstruction".into(); }
                model::windows::model::render_picking_faces_with_previews(scene, &config, cursor, view_state.locale, semio_plugin::WindowResourceRequests::scene(view_state, body_key).as_ref(), faces, shown_run(doc), doc.streamed_transaction_tool() == Some(import_video_frame_payload::REMODELING_IMPORT_TOOL_ID), model_prepared)
            },
            capture::windows::frames::REMODELING_PLAY_BODY_FRAMES => capture::windows::frames::render_inspected(scene, &{
                let mut shown = capture::windows::frames::config::current(cfg);
                shown.frame_cursor = capture::windows::frames::followed(&shown.frame_cursor, cursor.stream_id.as_deref(), cursor.frame_index);
                shown
            }, view_state.window_id.as_deref().is_some_and(|window| cursor.playing_window.as_deref() == Some(window)), cursor, view_state.locale, labels, semio_plugin::WindowResourceRequests::scene(view_state, body_key).as_ref(), prepared, shown_run(doc), doc.streamed_transaction_tool() == Some(import_video_frame_payload::REMODELING_IMPORT_TOOL_ID), doc.streamed_transaction_tool().is_some()),
            analyze::windows::report::REMODELING_PLAY_BODY_REPORT => analyze::windows::report::render(scene, &analyze::windows::report::config::current(cfg), cursor, labels, view_state.locale),
            media::REMODELING_PLAY_BODY_MEDIA => media::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, media::REMODELING_PLAY_BODY_MEDIA)),
            document::REMODELING_PLAY_BODY_ARTIFACT => document::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, document::REMODELING_PLAY_BODY_ARTIFACT)),
            results::REMODELING_PLAY_BODY_RESULTS => results::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, results::REMODELING_PLAY_BODY_RESULTS)),
            align_panel::REMODELING_PLAY_BODY_ALIGN => align_panel::render(scene, cursor, view_state.locale),
            mesh_panel::REMODELING_PLAY_BODY_MESH => mesh_panel::render(scene, &model::windows::model::config::current(cfg).mesh_edit, view_state.locale),
            export_panel::REMODELING_PLAY_BODY_EXPORT => export_panel::render(scene, cursor, doc.operations(), view_state.locale),
            parameters::REMODELING_PLAY_BODY_PARAMETERS => parameters::render(scene, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, parameters::REMODELING_PLAY_BODY_PARAMETERS)),
            calibration_panel::REMODELING_PLAY_BODY_CALIBRATION => calibration_panel::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, calibration_panel::REMODELING_PLAY_BODY_CALIBRATION)),
            tracks::REMODELING_PLAY_BODY_TRACKS => tracks::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, tracks::REMODELING_PLAY_BODY_TRACKS)),
            quality::REMODELING_PLAY_BODY_QC => quality::render(scene, labels, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, quality::REMODELING_PLAY_BODY_QC)),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        };
        built.map(semio_plugin::built_to_component_tree)
}
//#endregion 🔖️RemodelingPlayApp

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this editor leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::RemodelingPlayApp>>(crate::editor::remodeling::create_remodeling_app).await;
    }
}
