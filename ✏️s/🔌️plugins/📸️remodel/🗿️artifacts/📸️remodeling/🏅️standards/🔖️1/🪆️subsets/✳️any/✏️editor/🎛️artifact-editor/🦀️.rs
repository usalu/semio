//! 🎛️ Artifact editor of the remodeling editor: the dispatch-only implementation of the artifact editor trait for the remodeling play app. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️RemodelingPlayApp
#[cfg(test)]
#[path="🧪️host-event/🦀️.rs"]
mod host_event_birth_tests;

impl ArtifactEditor for RemodelingPlayApp {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 5]> = std::sync::LazyLock::new(|| {
            [
            ("remodeling.import.open", LocalizedLabel::native("An import is still running in this window.", "In diesem Fenster läuft noch ein Import.")),
            ("remodeling.import.window-required", LocalizedLabel::native("A streamed import needs an open window.", "Ein gestreamter Import braucht ein geöffnetes Fenster.")),
            ("remodeling.stream.unknown-camera", LocalizedLabel::native("This camera is not calibrated in the document.", "Diese Kamera ist im Dokument nicht kalibriert.")),
            ("remodeling.qc-report.missing", LocalizedLabel::native("There is no quality report to export yet.", "Es gibt noch keinen Qualitätsbericht zum Exportieren.")),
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
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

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
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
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

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RemodelingPlayApp>,
        owner_file: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.remodel.remodeling@1/*#editor",
        artifact_schema: "remodeling.scene",
        factory: "RemodelingRetainedCommandJobFactory",
        factory_type: RemodelingRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(65_536, 4_096, 1, 262_144, 7_500),
        tools: [
            "importFramePayload", "importVideoFramePayload", "importVideoDone", "importVideoBytesPayload",
            "addStream", "removeStream", "setStreamSync",
            "editCalibration", "calibrateCameras", "addGcp", "removeGcp", "placeGcpObservation",
            "setIngestParams", "setFeatureParams", "setMatchParams", "setSfmParams", "setDenseParams", "setMeshParams", "setMotionParams", "setGeoParams",
            "resetPlaceholderMesh", "clearSparse", "clearDense", "clearMeshResult", "clearTracks", "clearGeoProducts", "clearResult",
            "setCamera", "setLayerVisibility", "setFrameCursor", "setReportTable", "importFrames", "importVideo", "exportQcReport",
            "setActiveExample", "importAbort", "importModel", "importModelFile", "exportModel"
        ]
    }

    /// ⏯️ The reconstruction tool's run job over the run's base, and its finalize revalidation over the head
    /// (`📋️tool-run-contract.md` §3.7).
    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        if request.tool_id != model::tools::reconstruction::TOOL_ID {
            return Ok(None);
        }
        let provisional = u32::try_from(request.provisional.len()).map_err(|_| Fault::from("remodeling.reconstruction.provisional-count"))?;
        Ok(Some(match request.purpose {
            ToolRunJobPurpose::Run => Box::new(ReconstructionRunJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),
            ToolRunJobPurpose::Revalidate => Box::new(ReconstructionRevalidateJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),
        }))
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(RemodelingRetainedCommandJobFactory::new(&controller))?;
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
                let mesh =
                    semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh(&doc.snapshot.durable_artifacts, &doc.snapshot.results.mesh.mesh).ok_or_else(|| MediaError::Payload(port.to_string(), "mesh:out: bounded composed mesh content is unavailable".into()))?;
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
                let image = decode_still_image(mime, &bytes).map_err(|error| MediaError::Payload(port.to_string(), format!("photos:in cannot decode the image payload: {error}")))?;
                if image.width == 0 || image.height == 0 {
                    return Err(MediaError::Payload(port.to_string(), "photos:in requires nonzero image dimensions".into()));
                }
                let (width, height) = (image.width, image.height);
                let scene = doc.snapshot;
                let stream_id = REMODELING_WORKFLOW_PHOTOS_STREAM_ID;
                let asset_prefix = format!("{stream_id}-frame-");
                let reserved = scene.streams.iter().filter(|stream| stream.id == stream_id).flat_map(|stream| stream.frames.iter().map(|frame| frame.index))
                    .chain(scene.assets.iter().filter_map(|(id, _)| id.strip_prefix(&asset_prefix)?.parse::<u32>().ok())).max();
                let frame_index = match reserved {
                    Some(index) => index.checked_add(1).ok_or_else(|| MediaError::Payload(port.to_string(), "photos:in exhausted the frame index range".into()))?,
                    None => 0,
                };
                let asset_key = format!("{stream_id}-frame-{frame_index}");
                let asset = ImageAsset { mime: mime.into(), data: json.clone(), width, height };
                let mut mutations = vec![semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_asset::create_asset(asset_key.clone(), asset)];
                match scene.streams.iter().any(|stream| stream.id == stream_id) {
                    true => mutations.push(semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::add_stream_frame::add_stream_frame(stream_id.to_string(), FrameRef { index: frame_index, timestamp_ms: f64::from(frame_index) * 1000.0 / 30.0, asset_id: asset_key }, MediaKind::ImageSequence)),
                    false => mutations.push(semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_stream::create_stream(MediaStream {
                        id: stream_id.to_string(),
                        name: "Workflow Photos".into(),
                        kind: MediaKind::ImageSequence,
                        camera_id: None,
                        sync_offset_ms: 0.0,
                        fps_hint: 30.0,
                        frames: vec![FrameRef { index: frame_index, timestamp_ms: f64::from(frame_index) * 1000.0 / 30.0, asset_id: asset_key }],
                        source: None,
                    })),
                }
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
    /// declared in `🔖️Manifest`; each is read leniently (missing → the manifest's own default) because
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
        let mut emit = command.dispatch(doc, cfg)?;
        if let Some(view) = _view_state {
            if let Some(mutation) = remodeling_window_config_mutation(command, cfg.window, view)? { emit.window_config_mutations.push(mutation); }
        }
        Ok(emit)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let scene = doc.snapshot;
        let labels = remodeling_labels(view_state);
        let built = match body_key {
            model::windows::model::REMODELING_PLAY_BODY_MAIN => model::windows::model::render(scene, &model::windows::model::config::current(cfg), view_state.locale),
            capture::windows::frames::REMODELING_PLAY_BODY_FRAMES => capture::windows::frames::render(scene, &capture::windows::frames::config::current(cfg), view_state.locale),
            analyze::windows::report::REMODELING_PLAY_BODY_REPORT => analyze::windows::report::render(scene, &analyze::windows::report::config::current(cfg), view_state.locale),
            media::REMODELING_PLAY_BODY_MEDIA => media::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, media::REMODELING_PLAY_BODY_MEDIA)),
            document::REMODELING_PLAY_BODY_ARTIFACT => document::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, document::REMODELING_PLAY_BODY_ARTIFACT)),
            results::REMODELING_PLAY_BODY_RESULTS => results::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, results::REMODELING_PLAY_BODY_RESULTS)),
            parameters::REMODELING_PLAY_BODY_PARAMETERS => parameters::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, parameters::REMODELING_PLAY_BODY_PARAMETERS)),
            calibration_panel::REMODELING_PLAY_BODY_CALIBRATION => calibration_panel::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, calibration_panel::REMODELING_PLAY_BODY_CALIBRATION)),
            tracks::REMODELING_PLAY_BODY_TRACKS => tracks::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, tracks::REMODELING_PLAY_BODY_TRACKS)),
            quality::REMODELING_PLAY_BODY_QC => quality::render(scene, labels, &semio_plugin::TreeWindows::for_body(view_state, quality::REMODELING_PLAY_BODY_QC)),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        };
        built.map(semio_plugin::built_to_component_tree)
    }

    /// 👁️ Dynamic per-render window measures — the Model window's layer toggles must reflect the LIVE
    /// config, so they are supplied here rather than frozen into the manifest.
    fn window_measures(doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = remodeling_labels(view_state);
        let Some(kind) = view_state.window_id.as_deref().and_then(|id| view_state.window_instances.iter().find(|window| window.id == id)).map(|window| window.window_kind_id.as_str()) else { return HashMap::new() };
        let measures = match kind {
            model::windows::model::REMODELING_PLAY_WINDOW_MAIN => model::windows::model::window_measures(&model::windows::model::config::current(cfg), labels),
            capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES => capture::windows::frames::window_measures(doc.snapshot, &capture::windows::frames::config::current(cfg), labels),
            analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT => analyze::windows::report::window_measures(&analyze::windows::report::config::current(cfg), labels),
            _ => return HashMap::new(),
        };
        HashMap::from([(kind.to_string(), measures)])
    }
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
