//! 🧩️ Play app: `Block3dPlayApp`, the `ArtifactEditor` the framework mounts, with its dispatch, render and media bodies.

use super::*;
use semio_framework_2d_compute::EngineHandles;

/// 🕹️ The `vortex` domain's selection and pointer hover, as the world and inspector paint them.
fn block3d_marks(interaction: &InteractionView<'_>) -> semio_s_artifact_block_3d_editor_modes::world::Block3dMarks {
    semio_s_artifact_block_3d_editor_modes::world::Block3dMarks {
        selected: interaction.selection(BLOCK3D_INTERACTION_VORTEX).ids.clone(),
        hovered: interaction.hover(BLOCK3D_INTERACTION_VORTEX, "pointer").ids.clone(),
    }
}

//#region 🔖️Block3dPlayApp
/// 🧪️ B1: unit struct — every former `RefCell` field now lives in `crate::editor::block3d::config::
/// Block3dConfig`, written through `Block3dConfigMutation`s.
#[derive(Default)]
pub struct Block3dPlayApp;

impl ArtifactEditor for Block3dPlayApp {
    fn snapshot_byte_references(snapshot: &Block3dSnapshot, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let count = snapshot.representations.len();
        if count > 1024 || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut written = 0;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { return None; }
            let parsed = semio_os_kernel::StoredReference::parse(line);
            let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
            *output.get_mut(written)? = *reference; written += 1;
        }
        output[..written].sort_unstable();
        if output[..written].windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
        Some(written)
    }

    fn mutation_byte_references(mutation: &Block3dMutation, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if !admit(1) { return None; }
        let url = match mutation {
            Block3dMutation::CreateRepresentation(value) => value.representation.mesh_url.as_deref(),
            Block3dMutation::ChangeRepresentationMeshUrl(value) => value.new_mesh_url.as_deref(),
            Block3dMutation::RenameObjectKind(_) |
            Block3dMutation::ChangeObjectKindLabel(_) |
            Block3dMutation::ChangeObjectKindVariant(_) |
            Block3dMutation::ChangeObjectKindDescription(_) |
            Block3dMutation::ChangeObjectKindIcon(_) |
            Block3dMutation::ChangeObjectKindUnit(_) |
            Block3dMutation::DeleteRepresentation(_) |
            Block3dMutation::RenameRepresentation(_) |
            Block3dMutation::ChangeRepresentationLod(_) |
            Block3dMutation::ChangeRepresentationDescription(_) |
            Block3dMutation::AddRepresentationTag(_) |
            Block3dMutation::RemoveRepresentationTag(_) |
            Block3dMutation::AddRepresentationAttribute(_) |
            Block3dMutation::RemoveRepresentationAttribute(_) |
            Block3dMutation::CreateVortexKind(_) |
            Block3dMutation::DeleteVortexKind(_) |
            Block3dMutation::RenameVortexKind(_) |
            Block3dMutation::ChangeVortexKindLabel(_) |
            Block3dMutation::ChangeVortexKindColor(_) |
            Block3dMutation::ChangeVortexKindDefaultCableKind(_) |
            Block3dMutation::CreateVortex(_) |
            Block3dMutation::DeleteVortex(_) |
            Block3dMutation::MoveVortex(_) |
            Block3dMutation::ResizeVortex(_) |
            Block3dMutation::ChangeVortexVortexKind(_) |
            Block3dMutation::ChangeVortexLabel(_) |
            Block3dMutation::AddCompatibilityRule(_) |
            Block3dMutation::RemoveCompatibilityRule(_) |
            Block3dMutation::AddAttribute(_) |
            Block3dMutation::RemoveAttribute(_) |
            Block3dMutation::AddAuthor(_) |
            Block3dMutation::RemoveAuthor(_) |
            Block3dMutation::MoveCamera3d(_) |
            Block3dMutation::ScaleCamera3d(_) |
            Block3dMutation::ChangeMetaDescription(_) => None,
        };
        let Some(line) = url.and_then(|url| url.strip_prefix("semio-blob:")) else { return Some(0) };
        if line.len() > 76 { return None; }
        let parsed = semio_os_kernel::StoredReference::parse(line);
        let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
        *output.first_mut()? = *reference; Some(1)
    }

    fn original_picker_replacement_id<'a>(tool: &str, mutation: &'a Block3dMutation) -> Option<&'a str> {
        if tool != "openImportBrep" { return None; }
        let Block3dMutation::CreateRepresentation(create) = mutation else { return None };
        if create.index.is_some() { return None; }
        let row = &create.representation;
        if row.mesh_url.as_deref().is_none_or(str::is_empty) { return None; }
        Some(row.id.as_str())
    }

    fn original_picker_replacement_present(snapshot: &Block3dSnapshot, id: &str) -> bool {
        snapshot.representations.last().is_some_and(|row| row.id == id && row.mesh_url.as_deref().is_some_and(|url| !url.is_empty()))
    }

    fn document_query(snapshot: &Block3dSnapshot, _revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if capability != "archive-byte-references-v1" || !payload.is_empty() { return None; }
        let count = snapshot.representations.len();
        if count.checked_mul(std::mem::size_of::<semio_os_kernel::ByteReference>())? > output.len() || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut references = Vec::new();
        let mut invalid = false;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { invalid = true; break; }
            match semio_os_kernel::StoredReference::parse(line).as_deref() {
                Some([semio_os_kernel::StoredReference::Bytes(reference)]) => references.push(*reference),
                _ => { invalid = true; break; }
            }
        }
        references.sort_unstable();
        references.dedup();
        invalid |= references.windows(2).any(|pair| pair[0].root == pair[1].root);
        let reply = if invalid { String::from("{\"version\":1,\"error\":\"invalid-reference\"}") } else {
            let mut text = String::from("{\"version\":1,\"references\":[");
            for (index, reference) in references.into_iter().enumerate() {
                let line = semio_os_kernel::StoredReference::line(&[reference.into()])?;
                if text.len().checked_add(line.len())?.checked_add(3)? > output.len() { return None; }
                if index > 0 { text.push(','); }
                text.push('"'); text.push_str(&line); text.push('"');
            }
            text.push_str("]}"); text
        };
        output.get_mut(..reply.len())?.copy_from_slice(reply.as_bytes());
        Some(reply.len())
    }
    type Snapshot = Block3dSnapshot;
    type Members = semio_s_artifact_stdio_semio_kit_member::SemioKitMember;
    type Mutation = Block3dMutation;
    type Config = Block3dConfig;
    type ConfigMutation = Block3dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_s_artifact_block_3d_editor_presence::Block3dPresence;
    type PresenceMutation = semio_s_artifact_block_3d_editor_presence::Block3dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Block3dCommand;

    /// 🌱️ Restores only the content-addressed catalog named by the current snapshot.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_block_3d_model::genesis_catalog_pack(snapshot, slot, child_id))
    }

    const DIALECT: Dialect = BLOCK3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_3D_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🔁️ A saved document may hold history without a head, as an undone example switch does, so the store replays it.
    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(semio_os_kernel::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), semio_os_kernel::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<crate::store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<crate::store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<crate::store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn crate::store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn crate::store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<crate::store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(
            semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |value| value == &Self::Presence::default())
                .expect("default Block3d presence is the exact empty terminal"),
        ))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<crate::store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn crate::store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Block3dArtifactStorePreparationFactory))
    }

    /// 📬️ Required by the Config publication lane: 11 of the 22 retained tools are config-only, and
    /// `VcsArtifactApp` rejects any tool whose declared lane has no one-item preparation factory with
    /// `interactive-job.publication-authority-missing`.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn crate::store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(Block3dConfigStorePreparationFactory))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        use semio_plugin::ArtifactBoundedFirstStepProof;

        const OWNER_FILE: &str = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.block.block3d@1/*#editor";
        let standard = BLOCK3D_RETAINED_TOOL_IDS.iter().map(|tool| {
            ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(
                OWNER_FILE, CONTROLLER, "Block3dRetainedCommandJobFactory", tool, BLOCK_3D_SCHEMA, block3d_retained_contract(),
            ).with_factory_type::<EditorApp<Self>, Block3dRetainedCommandJobFactory>()
        });
        let picker = ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(
            OWNER_FILE, CONTROLLER, "Block3dBrepPickerJobFactory", "openImportBrep", BLOCK_3D_SCHEMA, block3d_brep_picker_contract(),
        ).with_factory_type::<EditorApp<Self>, Block3dBrepPickerJobFactory>();
        standard.chain(std::iter::once(picker)).collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(crate::Block3dRetainedCommandJobFactory::new(&controller_id))?;
        registry.register(crate::Block3dBrepPickerJobFactory::new(&controller_id))
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<Block3dWorldWindowTransientOwner>()
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if original.tool_id == "openImportBrep" && original.command.command_id() == "openImportBrep" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(
                request, output, cx, Block3dCommand::command_id, 4096, 1, false, |_| crate::Block3dBrepPickerWork,
            );
        }
        if !BLOCK3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || block3d_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "block3d-retained-command-tool-mismatch").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block3dCommand::command_id, if matches!(tool_id, "importSnapshot" | "importMesh") { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { BLOCK3D_RETAINED_RAW_BYTES }, BLOCK3D_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match tool_id {
            "worldSurfaceHover" | "worldSurfaceLeave" | "worldSurfacePlace" => Box::new(crate::Block3dWindowPreviewWork::new(tool_id)),
            "exportSnapshot" | "exportBrepSource" | "exportPuzzleCatalog" | "openImportSnapshot" | "importSnapshot" | "openImportMesh" | "importMesh" => Box::new(crate::Block3dFileWork::new(tool_id)),
            _ => Box::new(BoundedArtifactCommandWork::new(tool_id, block3d_retained_reduce, block3d_retained_extent)),
        } })
    }

    fn build_original_picker_job(
        request: &mut Option<semio_plugin::ArtifactReservedToolJobRequest<EditorApp<Self>>>,
        body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>,
        construction: &mut semio_framework_job::OriginalConstructionAdmission,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, crate::brep_import::Block3dPickedBrepWork>(
            request, body, construction, cx,
        )
    }

    /// 🚀️ Boots on the `hexagonal-cut-concrete-forest-left` fixture instead of the empty document —
    /// the `World3d` window renders `representations[].mesh_url`, so an empty boot document painted an
    /// empty scene until a client dispatched `setActiveExample`. See `dsl::block3d_boot_snapshot`.
    fn reference_birth()->Option<fn()->Result<Block3dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(block3d_io())
    }

    fn command_id(command: &Block3dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Block3dCommand` — React/wgpu still speak the stringly
    /// `{action,args}` wire; this is the typed-command bridge until those call sites send `OpBinary`
    /// bytes directly.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let args = args.map(semio_framework_pack_json::from_dsl_value);
        let args = args.as_ref();
        let str_field = |key: &str| args.and_then(|value| value.get(key)).and_then(Value::as_str).map(str::to_string);
        match action {
            "patchObjectKind" => Ok(Block3dCommand::PatchObjectKind(patch_object_kind::PatchObjectKind { field: str_field("field").unwrap_or_default(), value: str_field("value").unwrap_or_default() })),
            "addRepresentation" => Ok(Block3dCommand::AddRepresentation(add_representation::AddRepresentation {})),
            "removeRepresentation" => Ok(Block3dCommand::RemoveRepresentation(remove_representation::RemoveRepresentation { id: str_field("id").unwrap_or_default() })),
            "addVortexKind" => Ok(Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})),
            "removeVortexKind" => Ok(Block3dCommand::RemoveVortexKind(remove_vortex_kind::RemoveVortexKind { id: str_field("id").unwrap_or_default() })),
            "addVortex" => Ok(Block3dCommand::AddVortex(add_vortex::AddVortex {})),
            "removeVortex" => Ok(Block3dCommand::RemoveVortex(remove_vortex::RemoveVortex { id: str_field("id").unwrap_or_default() })),
            "setActiveExample" => Ok(Block3dCommand::SetActiveExample(set_active_example::SetActiveExample { id: str_field("exampleId").or_else(|| str_field("id")).unwrap_or_default() })),
            "edit" => Ok(Block3dCommand::Edit(edit::Edit { text: str_field("text").unwrap_or_default() })),
            "setActiveRepresentation" => Ok(Block3dCommand::SetActiveRepresentation(set_active_representation::SetActiveRepresentation { representation_id: str_field("representationId").or_else(|| str_field("representation_id")) })),
            "setWindowRepresentations" => {
                let value = str_field("value").unwrap_or_else(|| "custom".into());
                let representation_ids = match value.as_str() {
                    "all" => Some(Vec::new()),
                    "custom" => None,
                    value => Some(vec![value.strip_prefix("representation:").ok_or_else(|| Fault::from("block3d-representation-control-value-invalid"))?.to_string()]),
                };
                Ok(Block3dCommand::SetWindowRepresentations(set_window_representations::SetWindowRepresentations { window_id: window_id_from_args(args), representation_ids }))
            }
            "toggleWindowRepresentation" => Ok(Block3dCommand::ToggleWindowRepresentation(toggle_window_representation::ToggleWindowRepresentation {
                window_id: window_id_from_args(args),
                representation_id: str_field("representationId").unwrap_or_default(),
                visible: args.and_then(|value| value.get("visible")).and_then(Value::as_bool).unwrap_or(true),
            })),
            "setWindowArrangement" => Ok(Block3dCommand::SetWindowArrangement(set_window_arrangement::SetWindowArrangement { window_id: window_id_from_args(args), arrangement: str_field("value").unwrap_or_else(|| "overlap".into()) })),
            "setWindowSpacing" => Ok(Block3dCommand::SetWindowSpacing(set_window_spacing::SetWindowSpacing { window_id: window_id_from_args(args), spacing: args.and_then(|value| value.get("value")).and_then(Value::as_f64).unwrap_or(8.0) })),
            "setBrushVortexKind" => Ok(Block3dCommand::SetBrushVortexKind(set_brush_vortex_kind::SetBrushVortexKind { vortex_kind_id: str_field("value").or_else(|| str_field("vortexKindId")) })),
            "setBrushRadius" => Ok(Block3dCommand::SetBrushRadius(set_brush_radius::SetBrushRadius { radius: args.and_then(|value| value.get("value")).and_then(Value::as_f64).unwrap_or(0.3) })),
            "setBrushFlip" => Ok(Block3dCommand::SetBrushFlip(set_brush_flip::SetBrushFlip { flip: args.and_then(|value| value.get("flip")).and_then(Value::as_bool).unwrap_or(false) })),
            "worldSurfaceHover" => Ok(Block3dCommand::HoverSurface(hover_surface::HoverSurface {
                window_id: window_id_from_args(args),
                object_id: str_field("objectId").unwrap_or_default(),
                position: f64_vec3_field(args, "position").unwrap_or([0.0, 0.0, 0.0]),
                normal: f64_vec3_field(args, "normal").unwrap_or([0.0, 0.0, 1.0]),
            })),
            "worldSurfaceLeave" => Ok(Block3dCommand::LeaveSurface(leave_surface::LeaveSurface {})),
            "worldSurfacePlace" => Ok(Block3dCommand::PlaceVortex(place_vortex::PlaceVortex {
                window_id: window_id_from_args(args),
                object_id: str_field("objectId").unwrap_or_default(),
                position: f64_vec3_field(args, "position").unwrap_or([0.0, 0.0, 0.0]),
                normal: f64_vec3_field(args, "normal").unwrap_or([0.0, 0.0, 1.0]),
            })),
            "patchRepresentation" => {
                Ok(Block3dCommand::PatchRepresentation(patch_representation::PatchRepresentation { id: str_field("id").unwrap_or_default(), field: str_field("field").unwrap_or_default(), value: str_field("value").unwrap_or_default() }))
            }
            "exportSnapshot" => Ok(Block3dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: str_field("format").unwrap_or_default(), retained_zip_transport: match args.as_ref().and_then(|value| value.get("retainedZipTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-catalog-transport"))?.to_string()) } })),
            "openImportSnapshot" => Ok(Block3dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {})),
            "openImportBrep" => Ok(Block3dCommand::OpenImportBrep(crate::open_import_brep::OpenImportBrep {})),
            "exportBrepSource" => Ok(Block3dCommand::ExportBrepSource(crate::export_brep_source::ExportBrepSource { retained_byte_range_transport: match args.as_ref().and_then(|value| value.get("retainedByteRangeTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-range-transport"))?.to_string()) } })),
            "exportPuzzleCatalog" => Ok(Block3dCommand::ExportPuzzleCatalog(crate::export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: match args.as_ref().and_then(|value| value.get("retainedZipTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-catalog-transport"))?.to_string()) } })),
            "importSnapshot" => Ok(Block3dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
            "openImportMesh" => Ok(Block3dCommand::OpenImportMesh(open_import_mesh::OpenImportMesh {})),
            "importMesh" => Ok(Block3dCommand::ImportMesh(import_mesh::ImportMesh { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
            "deleteSelection" => Ok(Block3dCommand::DeleteSelection(delete_selection::DeleteSelection { ids: ids_field(args) })),
            "duplicateSelection" => Ok(Block3dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection { ids: ids_field(args) })),
            "translateSelection" => {
                let axis = |key: &str| args.and_then(|value| value.get(key)).and_then(Value::as_f64).unwrap_or(0.0);
                Ok(Block3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: ids_field(args), dx: axis("dx"), dy: axis("dy"), dz: axis("dz") }))
            }
            "patchVortex" => Ok(Block3dCommand::PatchVortex(patch_vortex::PatchVortex { ids: ids_field(args), field: str_field("field").unwrap_or_default(), value: str_field("value").unwrap_or_default() })),
            "rotateSelection" => {
                let axis = |key: &str| args.and_then(|value| value.get(key)).and_then(Value::as_f64).unwrap_or(0.0);
                Ok(Block3dCommand::RotateSelection(rotate_selection::RotateSelection { ids: ids_field(args), ax: axis("ax"), ay: axis("ay"), az: axis("az"), angle: axis("angle") }))
            }
            "dropVortex" => Ok(Block3dCommand::DropVortex(drop_vortex::DropVortex {
                window_id: window_id_from_args(args),
                id: str_field("id").unwrap_or_default(),
                object_id: str_field("objectId").unwrap_or_default(),
                position: f64_vec3_field(args, "position").unwrap_or([0.0, 0.0, 0.0]),
                normal: f64_vec3_field(args, "normal").unwrap_or([0.0, 0.0, 0.0]),
            })),
            "focusSelection" => Ok(Block3dCommand::FocusSelection(focus_selection::FocusSelection { ids: ids_field(args) })),
            "standardView" => Ok(Block3dCommand::StandardView(standard_view::StandardView { view: str_field("view").unwrap_or_default() })),
            "patchMetadata" => Ok(Block3dCommand::PatchMetadata(patch_metadata::PatchMetadata { field: str_field("field").unwrap_or_default(), id: str_field("id").unwrap_or_default(), key: str_field("key").unwrap_or_default(), value: str_field("value").unwrap_or_default() })),
            "setCamera" => {
                let pose = args.and_then(|value| value.get("camera"));
                Ok(Block3dCommand::SetCamera(set_camera::SetCamera {
                    camera: BlockCamera3d {
                        position: f64_vec3_field(pose, "position").unwrap_or([0.0, 0.0, 0.0]),
                        target: f64_vec3_field(pose, "target").unwrap_or([0.0, 0.0, 0.0]),
                        zoom: pose.and_then(|value| value.get("zoom")).and_then(Value::as_f64).unwrap_or(1.0),
                    },
                }))
            }
            other => Err(Fault::new(FaultOrigin::App, FaultCode::new("block3d.action.unhandled"), format!("action '{other}' is not a framework-reserved action — surface actions are dispatched exclusively through the typed command channel"))),
        }
    }

    /// 📥️ Only an import carries a whole file over the wire.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, |command| if matches!(command.command_id(), "importSnapshot" | "importMesh") { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM }))
    }

    fn handle(
        command: &Block3dCommand,
        doc: &ArtifactView<'_, Block3dSnapshot>,
        cfg: &ConfigView<'_, Block3dConfig>,
        interaction: &InteractionView<'_>, view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Block3dMutation, Block3dConfigMutation, Self::DraftMutation>, Fault> {
        if matches!(command, Block3dCommand::ExportBrepSource(_))
            || matches!(command, Block3dCommand::ExportSnapshot(payload) if payload.format.eq_ignore_ascii_case("sbrep"))
        {
            return crate::export_brep_source::inline(doc.snapshot, cfg.snapshot.active_representation_id.as_deref(),
                crate::brep_surface_selection(interaction.state), view_state.map_or("", |view| view.locale.as_str()));
        }
        crate::with_selection(command, interaction.state).dispatch(doc, cfg)
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `vortex` domain's
    /// `HierarchyProvider::Topology` — representations (`surface` granularity) and rim-vortex
    /// templates (`vortex` granularity) as a flat forest (no real structural parent between them, but
    /// declaring `Topology` rather than `Flat` lets `validate_state` prune stale selection/hover ids
    /// the moment a representation or vortex is removed — see `HierarchyProvider::Flat`'s doc comment
    /// on why `Flat` domains are never auto-pruned).
    fn interaction_topology(doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut ordered: Vec<TopologyNode> = Vec::new();
        for representation in &doc.snapshot.representations {
            ordered.push(TopologyNode { id: format!("surface:{}", representation.id), granularity: BLOCK3D_GRANULARITY_SURFACE.into(), parent: None });
        }
        for vortex in &doc.snapshot.vortices {
            ordered.push(TopologyNode { id: format!("vortex:{}", vortex.id), granularity: BLOCK3D_GRANULARITY_VORTEX.into(), parent: None });
        }
        let mut domains = BTreeMap::new();
        domains.insert(BLOCK3D_INTERACTION_VORTEX.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    fn window_measures(doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let labels = block3d_labels(view_state);
        let mut measures = HashMap::new();
        measures.insert(BLOCK3D_DEFAULT_WINDOW_ID.into(), world::window_measures(doc.snapshot, cfg.snapshot, BLOCK3D_DEFAULT_WINDOW_ID, labels));
        measures
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = block3d_labels(view_state);
        let active_representation_id = cfg.snapshot.active_representation_id.as_deref();
        let node = match body_key {
            world::BLOCK3D_BODY_WORLD => world::render_revision(
                doc.snapshot,
                cfg.snapshot,
                block3d_render_window_id(view_state),
                view_state.window_utility(None).unwrap_or(BLOCK3D_UTILITY_SELECT),
                None,
                &Default::default(),
                labels,
                None,
                doc.committed_render_operation().map(|operation| operation.canonical_base_revision),
            )?,
            document_panel::BLOCK3D_BODY_ARTIFACT => document_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BLOCK3D_BODY_ARTIFACT))?,
            inspection_panel::BLOCK3D_BODY_INSPECTOR => inspection_panel::render(doc.snapshot, active_representation_id, &[], labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK3D_BODY_INSPECTOR))?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block3d unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Block3dSnapshot>,
        cfg: &ConfigView<'_, Block3dConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        if body_key == world::BLOCK3D_BODY_WORLD {
            let preview = transient.window::<Block3dWorldWindowTransientOwner>().and_then(|window| window.brush_preview.as_ref());
            let root = world::render_revision(
                doc.snapshot,
                cfg.snapshot,
                block3d_render_window_id(view_state),
                view_state.window_utility(None).unwrap_or(BLOCK3D_UTILITY_SELECT),
                preview,
                &block3d_marks(interaction),
                block3d_labels(view_state),
                doc.render_operation().map(|operation| (operation.app_instance_id, operation.canonical_base_revision, doc.provisional_generation())),
                doc.committed_render_operation().map(|operation| operation.canonical_base_revision),
            )?;
            return Ok(semio_plugin::built_to_component_tree(root));
        }
        if body_key == inspection_panel::BLOCK3D_BODY_INSPECTOR {
            let root = inspection_panel::render(doc.snapshot, cfg.snapshot.active_representation_id.as_deref(), &block3d_marks(interaction).selected, block3d_labels(view_state), &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK3D_BODY_INSPECTOR))?;
            return Ok(semio_plugin::built_to_component_tree(root));
        }
        Self::render(body_key, doc, cfg, view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 6]> = std::sync::LazyLock::new(|| {
            use semio_s_artifact_block_3d_editor_commands::refusal::{METADATA_INVALID, SELECTION_EMPTY, VALUE_INVALID, VORTEX_NO_KIND};
            [
                {
                    let (code, en, de) = semio_s_plugin_block_exchange::PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE;
                    (code, LocalizedLabel::native(en, de))
                },
                ("block3d.action.unhandled", LocalizedLabel::native("This action is not available in the block editor.", "Diese Aktion ist im Block-Editor nicht verfügbar.")),
                (SELECTION_EMPTY, LocalizedLabel::native("Nothing is selected. Select a connection point or representation first.", "Nichts ist ausgewählt. Wähle zuerst einen Anschlusspunkt oder eine Darstellung.")),
                (VORTEX_NO_KIND, LocalizedLabel::native("This block has no vortex kind yet. Add a vortex kind first.", "Dieser Block hat noch keine Wirbelart. Füge zuerst eine Wirbelart hinzu.")),
                (VALUE_INVALID, LocalizedLabel::native("This value cannot be used. Enter a number; a radius must be greater than zero.", "Dieser Wert ist nicht verwendbar. Gib eine Zahl ein; ein Radius muss größer als null sein.")),
                (METADATA_INVALID, LocalizedLabel::native("This line cannot be read. Authors: Name <email>; attributes: key=value with a new key; rules: a > b or a <> b.", "Diese Zeile ist nicht lesbar. Autoren: Name <E-Mail>; Attribute: Schlüssel=Wert mit neuem Schlüssel; Regeln: a > b oder a <> b.")),
            ]
        });
        &*NOTICES
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::Kit, form: MediaForm::Type })
    }

    fn copy_fragment(doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let dsl_text = selection::fragment_text(doc.snapshot, &interaction.selection(BLOCK3D_INTERACTION_VORTEX).ids).ok_or(semio_plugin::kernel::ClipboardError::EmptySelection)?;
        Ok(semio_plugin::kernel::ClipboardFragment { schema: selection::CLIPBOARD_SCHEMA.into(), media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, dsl_text, pack_bytes: None, source_app: BLOCK3D_PLAY_APP_ID.into(), label: doc.snapshot.object_kind.name.clone() })
    }

    fn cut_operations(doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>, interaction: &InteractionView<'_>) -> Vec<Block3dMutation> {
        selection::delete_mutations(doc.snapshot, &interaction.selection(BLOCK3D_INTERACTION_VORTEX).ids)
    }

    fn paste_operations(doc: &ArtifactView<'_, Block3dSnapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, _placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Block3dMutation>, semio_plugin::kernel::ClipboardError> {
        if fragment.schema != selection::CLIPBOARD_SCHEMA {
            return Err(semio_plugin::kernel::ClipboardError::IncompatibleMediaType(fragment.media_type));
        }
        selection::paste(doc.snapshot, &fragment.dsl_text).map(|(mutations, _)| mutations).ok_or_else(|| semio_plugin::kernel::ClipboardError::ParseFailed("not a block selection".into()))
    }

    fn context_menu(request: &semio_plugin::ContextMenuRequest, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>, view_state: &semio_plugin::ViewModel, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        crate::context_menu::items(request, doc.snapshot, &[], block3d_labels(view_state), view_state, registry)
    }

    fn context_menu_with_request_context(request: &semio_plugin::ContextMenuRequest, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        crate::context_menu::items(request, doc.snapshot, &interaction.selection(BLOCK3D_INTERACTION_VORTEX).ids, block3d_labels(view_state), view_state, registry)
    }

    /// 🌉️ Exports this Block as a Puzzle3D Kit catalog or as its whole document.
    fn export_media(port: &str, doc: &ArtifactView<'_, Block3dSnapshot>) -> Result<Media, MediaError> {
        if port != "catalog:out" {
            if port != "artifact:out" {
                return Err(MediaError::NotImplemented);
            }
            let media_type = Self::io().map_or(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, |io| io.artifact_media_type);
            let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
            return Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: crate::store::pack_rt::pack_value_to_base64(&bytes) } });
        }
        use semio_s_artifact_block_3d_io_write::puzzle_catalog::{Puzzle3dCatalogTransfer, puzzle3d_catalog_transfer};
        let transport = puzzle3d_catalog_transfer(doc.snapshot).map_err(|error| MediaError::Payload(port.into(), error.into()))?;
        let value = match transport {
            Puzzle3dCatalogTransfer::Json(json) => semio_framework_value::DslValue::String(json),
            Puzzle3dCatalogTransfer::Zip(bytes) => semio_framework_value::DslValue::Bytes(bytes),
        };
        Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: MediaPayload::Intrinsic { schema: ARTIFACT_ID.into(), value } })
    }
}
//#endregion 🔖️Block3dPlayApp

#[cfg(test)]
mod byte_reference_query_tests {
    use super::*;

    #[test]
    fn snapshot_references_are_closed_and_admitted() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️byte-references.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut snapshot = Block3dSnapshot::default();
            for (index, url) in row["urls"].as_array().unwrap().iter().enumerate() {
                snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: index.to_string(), name: String::new(), mesh_url: Some(url.as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
            }
            let mut output = [0u8; 4096];
            let len = <Block3dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| true).unwrap();
            let actual: serde_json::Value = serde_json::from_slice(&output[..len]).unwrap();
            let expected = if row["expected"].is_null() { serde_json::json!({"version":1,"error":"invalid-reference"}) } else { serde_json::json!({"version":1,"references":row["expected"]}) };
            assert_eq!(actual, expected);
            assert!(<Block3dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| false).is_none());
            assert!(<Block3dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", b"x", &mut output, &mut |_| true).is_none());
        }
    }
    #[test]
    fn typed_history_keeps_forward_and_inverse_mesh_roots() {
        let root = format!("semio-blob:{}:3b", "a".repeat(64));
        let representation = semio_s_plugin_block::BlockRepresentation { id: "one".into(), name: String::new(), mesh_url: Some(root.clone()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
        let create = Block3dMutation::CreateRepresentation(semio_s_artifact_block_3d_mut_representations::create_representation::CreateRepresentation { representation, index: None });
        let change = Block3dMutation::ChangeRepresentationMeshUrl(semio_s_artifact_block_3d_mut_representations::change_representation_mesh_url::ChangeRepresentationMeshUrl { id: "one".into(), new_mesh_url: Some(root) });
        let mut output = [semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 }];
        for mutation in [create, change] {
            assert_eq!(<Block3dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| true), Some(1));
            assert_eq!(output[0].root, [0xaa; 32]); assert_eq!(output[0].byte_size, 3);
            assert_eq!(<Block3dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut [], &mut |_| true), None);
            assert_eq!(<Block3dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| false), None);
        }
    }

}
