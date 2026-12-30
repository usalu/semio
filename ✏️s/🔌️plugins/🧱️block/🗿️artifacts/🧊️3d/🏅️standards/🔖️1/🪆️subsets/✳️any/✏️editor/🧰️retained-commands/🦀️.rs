//! 🧰️ Retained commands: the tool id catalog, the publication contracts, the bounded reducer and the retained command job factory of the block 3d editor.

use super::*;

//#region 🧵️RetainedCommands
/// 🧾️ Every block3d tool id, in `Block3dCommand` declaration order — a bijection with the enum's 23
/// rows, with `BLOCK3D_PUBLICATION_CONTRACTS`, and with the `.action_interactive_job(…, Migrated)` set
/// `create_block3d_app` declares (asserted by `retained_route_dispositions_are_exact_and_exhaustive`).
/// `AppActionRegistry::tool_job_registration` enforces exactly that set equality at construction time:
/// a row missing here, or an action left `Unclassified`, faults the whole app with
/// `interactive-job.catalog-incomplete` instead of silently going dispatch-dead at the UI gate.
pub(super) const BLOCK3D_RETAINED_TOOL_IDS: &[&str] = &[
    "patchObjectKind",
    "addRepresentation",
    "removeRepresentation",
    "addVortexKind",
    "removeVortexKind",
    "addVortex",
    "removeVortex",
    "setActiveExample",
    "edit",
    "setActiveRepresentation",
    "setWindowRepresentations",
    "toggleWindowRepresentation",
    "setWindowArrangement",
    "setWindowSpacing",
    "setBrushVortexKind",
    "setBrushRadius",
    "setBrushFlip",
    "worldSurfaceHover",
    "worldSurfaceLeave",
    "worldSurfacePlace",
    "setCamera",
    "patchRepresentation",
    "exportSnapshot",
    "exportBrepSource",
    "exportPuzzleCatalog",
    "openImportSnapshot",
    "importSnapshot",
    "deleteSelection",
    "duplicateSelection",
    "translateSelection",
    "patchVortex",
    "rotateSelection",
    "dropVortex",
    "focusSelection",
    "standardView",
    "patchMetadata",
    "openImportMesh",
    "importMesh",
];
const BLOCK3D_RETAINED_PAYLOAD_SCHEMA: &str = "block.3d.tool-command.v1";
pub(super) const BLOCK3D_RETAINED_RAW_BYTES: usize = 65_536;
pub(super) const BLOCK3D_RETAINED_WORK_ITEMS: usize = 4_096;
/// 🎒️ Real bound for one Artifact-lane edit: `setActiveExample`/`edit` replay a whole example fixture
/// (`📚️examples/*/🖼️assets/*/🗣️.dsl.semio`, ~1–2 KB of text) as the single largest document mutation any
/// of the 23 tools emits, so 64 KiB is a real ceiling rather than a rubber stamp.
pub(super) const BLOCK3D_ARTIFACT_STORE_MAXIMUM_BYTES: usize = crate::store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
/// 🎒️ Real bound for one Config-lane edit: a field-sparse `Block3dConfigDiff` whose largest member is the per-window
/// `representation_ids` view — 256 KiB covers that without being unbounded.
pub(super) const BLOCK3D_CONFIG_STORE_MAXIMUM_BYTES: usize = 262_144;

pub(super) const BLOCK3D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "patchObjectKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addRepresentation", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeRepresentation", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addVortexKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeVortexKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addVortex", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchVortex", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "dropVortex", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "focusSelection", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "standardView", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "patchMetadata", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeVortex", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "edit", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setActiveRepresentation", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setWindowRepresentations", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "toggleWindowRepresentation", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setWindowArrangement", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setWindowSpacing", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushVortexKind", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushRadius", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushFlip", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "worldSurfaceHover", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldSurfaceLeave", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldSurfacePlace", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "patchRepresentation", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "exportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportBrepSource", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportPuzzleCatalog", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "openImportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importSnapshot", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "openImportMesh", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importMesh", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

pub(super) fn block3d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, archive_upload::READ_WORK as u64, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1)
}

pub(super) fn block3d_retained_extent(command: &Block3dCommand, snapshot: &Block3dSnapshot, _interaction: &crate::protocol::InteractionState) -> Option<usize> {
    if !BLOCK3D_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let collections = [snapshot.representations.len(), snapshot.vortex_kind_extra.len(), snapshot.vortices.len(), snapshot.compatibility.len(), snapshot.attributes.len(), snapshot.authors.len()];
    let items = collections.into_iter().try_fold(1usize, |total, count| total.checked_add(count))?;
    (items <= BLOCK3D_RETAINED_WORK_ITEMS).then_some(1)
}

#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
pub(super) fn block3d_retained_reduce(
    command: &Block3dCommand,
    snapshot: &Block3dSnapshot,
    config: &Block3dConfig,
    history: &semio_plugin::HistoryView,
    interaction: &crate::protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block3dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation, NoDraftMutation>, Fault> {
    crate::with_selection(command, interaction).dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })
}

pub(super) struct Block3dWindowPreviewWork {
    pub(super) tool_id: &'static str,
    consumed: bool,
}

impl Block3dWindowPreviewWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Block3dPlayApp>> for Block3dWindowPreviewWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Block3dCommand,
        _snapshot: &Block3dSnapshot,
        _interaction: &crate::protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block3dPlayApp>>>,
    ) -> Option<usize> {
        let view_state = context.and_then(|context| context.view_state.as_deref())?;
        let targets_world = view_state.active_window_kind_id.as_deref() == Some(world::BLOCK3D_WINDOW_WORLD)
            && view_state.window_id.as_deref().is_some_and(|window_id| !window_id.is_empty());
        (targets_world && command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(Fault::from("block3d-window-preview-work-repeated"));
        }
        self.consumed = true;
        let view_state = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("block3d-window-preview-requires-view"))?;
        if view_state.active_window_kind_id.as_deref() != Some(world::BLOCK3D_WINDOW_WORLD) {
            return Err(Fault::from("block3d-window-preview-kind-mismatch"));
        }
        let window_id = view_state.window_id.as_deref().filter(|window_id| !window_id.is_empty()).ok_or_else(|| Fault::from("block3d-window-preview-requires-concrete-window"))?;
        let (emit, preview) = match input.command {
            Block3dCommand::HoverSurface(payload) => (
                Emit::default(),
                Some(Block3dBrushPreview { position: payload.position, direction: payload.normal }),
            ),
            Block3dCommand::LeaveSurface(_) => (Emit::default(), None),
            Block3dCommand::PlaceVortex(payload) => {
                let trusted = place_vortex::PlaceVortex {
                    window_id: window_id.to_string(),
                    object_id: payload.object_id.clone(),
                    position: payload.position,
                    normal: payload.normal,
                };
                let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
                let cfg = ConfigView { snapshot: input.config, window: None };
                (place_vortex::handle(&trusted, &doc, &cfg)?, None)
            }
            _ => return Err(Fault::from("block3d-window-preview-route-mismatch")),
        };
        let mutation = semio_plugin::WindowTransientMutation::of::<Block3dWorldWindowTransientOwner>(
            window_id,
            SetBrushPreview { preview }.into(),
        );
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
            emit,
            ephemeral: EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![mutation] },
        })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

#[path = "📦️archive-upload/🦀️.rs"]
mod archive_upload;

/// 📁️ The file commands: the export needs the view's locale for its notice and may stream, the import needs it for a refusal.
pub(super) struct Block3dFileWork {
    tool_id: &'static str,
    consumed: bool,
    brep: crate::export_brep_source::BrepExport,
    archive: archive_upload::ArchiveUpload,
}

impl Block3dFileWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false, brep: Default::default(), archive: Default::default() }
    }

    fn step_brep_export(
        &mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        const PENDING: ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>> = ArtifactCommandWorkStep::Pending { stage: "brep-export", preview: b"" };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(PENDING); }
        let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
        if !cx.charge_retained_item(size_of::<crate::export_brep_source::BrepExport>(), 0, 0)? || !cx.charge_work_unit() { return Ok(PENDING); }
        let transport = match input.command {
            Block3dCommand::ExportBrepSource(payload) => payload.retained_byte_range_transport.as_deref(),
            _ => None,
        };
        let publication = match transport {
            None => self.brep.step(input.snapshot, input.config.active_representation_id.as_deref(), crate::brep_surface_selection(input.interaction), locale)?,
            Some("retained-byte-range-v1") => self.brep.step_mounted(input.snapshot, input.config.active_representation_id.as_deref(), crate::brep_surface_selection(input.interaction), locale, input.operation.operation_id, input.operation.generation, input.operation.canonical_base_revision, input.operation.app_instance_id, cx)?,
            Some(_) => return Err(Fault::from("invalid-range-transport").into()),
        };
        let Some(publication) = publication else { return Ok(PENDING); };
        self.consumed = true;
        Ok(match publication {
            Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
            Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
            Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
        })
    }
}

impl ArtifactCommandWork<EditorApp<Block3dPlayApp>> for Block3dFileWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        (self.archive.terminal_is_empty() && self.brep.terminal_is_empty()).then_some(::core::mem::size_of::<Self>())
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if let Block3dCommand::ExportBrepSource(payload) = input.command { return self.brep.work_demand(input.snapshot, input.operation.canonical_base_revision, payload.retained_byte_range_transport.as_deref() == Some("retained-byte-range-v1"), body); }
        Ok(self.archive.work_demand())
    }

    fn receive_original_command(&mut self, command: &mut Block3dCommand, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.archive.receive(command, cx)
    }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        if !self.brep.terminal_is_empty() {
            if !self.brep.close(cx)? { return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        }
        self.archive.close_step(cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(if self.brep.terminal_is_empty() { self.archive.close_demand(0)? } else { self.brep.close_demand(0)? }.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(if self.brep.terminal_is_empty() { self.archive.close_demand(body)? } else { self.brep.close_demand(body)? }.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(if self.brep.terminal_is_empty() { self.archive.close_demand(0)? } else { self.brep.close_demand(0)? }.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(if self.brep.terminal_is_empty() { self.archive.close_demand(0)? } else { self.brep.close_demand(0)? }.depth) }
    fn terminal_is_empty(&self) -> bool { self.archive.terminal_is_empty() && self.brep.terminal_is_empty() }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Block3dCommand, _snapshot: &Block3dSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block3dPlayApp>>>) -> Option<usize> {
        (command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if !self.consumed && self.archive.is_active() {
            let step = self.archive.step(input, cx)?;
            self.consumed = matches!(step, ArtifactCommandWorkStep::Complete(_));
            return Ok(step);
        }
        if !self.consumed && (matches!(input.command, Block3dCommand::ExportBrepSource(_))
            || matches!(input.command, Block3dCommand::ExportSnapshot(payload) if payload.format.eq_ignore_ascii_case("sbrep")))
        {
            return self.step_brep_export(input, cx);
        }
        let original: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("block3d-file-work-repeated"));
            }
            self.consumed = true;
            if let Block3dCommand::ExportPuzzleCatalog(payload) = input.command {
                match payload.retained_zip_transport.as_deref() {
                    Some("retained-zip-v1") => {
                        if let Some(effect) = export_puzzle_catalog::retained_effect(input.snapshot, input.operation.canonical_base_revision)? {
                            return Ok(ArtifactCommandWorkStep::Complete(Emit::effect(effect)));
                        }
                    }
                    Some(_) => return Err(Fault::from("invalid-catalog-transport")),
                    None => {}
                }
            }
            if let Block3dCommand::ExportSnapshot(payload) = input.command {
                if semio_s_plugin_block_exchange::requested_format(&payload.format) == "puzzle-catalog" {
                    match payload.retained_zip_transport.as_deref() {
                        Some("retained-zip-v1") => {
                            if let Some(effect) = export_puzzle_catalog::retained_effect(input.snapshot, input.operation.canonical_base_revision)? {
                                return Ok(ArtifactCommandWorkStep::Complete(Emit::effect(effect)));
                            }
                        }
                        Some(_) => return Err(Fault::from("invalid-catalog-transport")),
                        None => {}
                    }
                }
            }
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
            let export_format = match input.command {
                Block3dCommand::ExportSnapshot(payload) => Some(payload.format.as_str()),
                Block3dCommand::ExportPuzzleCatalog(_) => Some("puzzle-catalog"),
                _ => None,
            };
            if let Some(format) = export_format {
                let window_id = input.context.and_then(|context| context.view_state.as_deref()).and_then(|view| view.window_id.as_deref()).unwrap_or(BLOCK3D_DEFAULT_WINDOW_ID);
                let shown = export_snapshot::window_meshes(input.snapshot, input.config, window_id, crate::brep_surface_selection(input.interaction));
                return Ok(match export_snapshot::export_shown_at_revision(input.snapshot, &shown, format, locale, Some(input.operation.canonical_base_revision))? {
                    Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
                    Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                    Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
                });
            }
            Ok(match input.command {
                Block3dCommand::OpenImportSnapshot(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::open_effect(open_import_snapshot::BLOCK3D_IMPORT_REQUEST, &semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS))),
                Block3dCommand::OpenImportMesh(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::mesh_open_effect(open_import_mesh::BLOCK3D_MESH_REQUEST))),
                Block3dCommand::ImportMesh(payload) => ArtifactCommandWorkStep::Complete(import_mesh::import_mesh_answer(payload, input.snapshot, locale)),
                Block3dCommand::ImportSnapshot(payload) => ArtifactCommandWorkStep::Complete(import_snapshot::import_answer(payload, input.snapshot, locale)?),
                _ => return Err(Fault::from("block3d-file-route-mismatch")),
            })
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}


/// \u{1f4c2}\uFE0F Issues the bounded typed BRep picker under the actual mounted operation's identity.
#[derive(Default)]
pub(super) struct Block3dBrepPickerWork;

impl ArtifactCommandWork<EditorApp<Block3dPlayApp>> for Block3dBrepPickerWork {
    fn tool_id(&self) -> &'static str { "openImportBrep" }
    fn extent(&self, command: &Block3dCommand, _snapshot: &Block3dSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block3dPlayApp>>>) -> Option<usize> {
        (command.command_id() == self.tool_id()).then_some(1)
    }
    fn reports_progress(&self) -> bool { false }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if input.command.command_id() != self.tool_id() { return Err(Fault::from("block3d-brep-picker-route-mismatch").into()); }
        semio_s_plugin_block_exchange::issue_brep_picker(input, semio_plugin::RequestId(1311), semio_s_plugin_block_hubs::brep::INLINE_CARRIER_MAX_BYTES, cx)
    }
}

pub(super) fn block3d_brep_picker_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(4096, 1, semio_plugin::original_media::RawMediaIntent::ISSUE_WORK + 5, 4096, 7_500, 1, 1)
}

/// \u{1f9f5}\uFE0F Separate picker factory: original-media issuance needs more than the default one-unit turn.
pub(super) struct Block3dBrepPickerJobFactory { keys: Vec<ToolFactoryKey> }
impl Block3dBrepPickerJobFactory {
    pub(super) fn new(controller_id: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller_id, "openImportBrep")] } }
}
impl semio_framework::ToolJobFactory for Block3dBrepPickerJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block3dPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK3D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { block3d_brep_picker_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 4096, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for Block3dBrepPickerJobFactory {
    type Owner = EditorApp<Block3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &["openImportBrep"];
    const DOCUMENT_SCHEMA: &'static str = BLOCK_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "openImportBrep", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

pub(super) struct Block3dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Block3dRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: BLOCK3D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Block3dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        BLOCK3D_RETAINED_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        block3d_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Block3dRetainedCommandJobFactory {
    type Owner = EditorApp<Block3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = BLOCK3D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BLOCK3D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
