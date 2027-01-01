//! ✍️ Artifact editor: the `ArtifactEditor` implementation of the puzzle5d play app. See [`super`].

use super::*;

#[path = "📥️catalog-file/🦀️.rs"]
mod catalog_file;
#[path = "../../../../../../../../🔨️modules/🔖️byte-roots/🦀️.rs"]
mod byte_roots;
#[cfg(test)]
#[path = "🔖️byte-roots/🧪️tests/🔗️integration.rs"]
mod byte_root_integration_tests;

use semio_framework_value::retained_clone::RetainedCloneBirthDemand;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use std::sync::Arc;
use store::os_store::document_store_owners::{self, DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

type Puzzle5dHistoryPreparation = store::os_store::ColdMutationApplyFactory<Puzzle5dPlaySnapshot, Puzzle5dMutation>;

fn puzzle5d_document_semantic_birth() -> RetainedCloneBirthDemand {
    RetainedCloneBirthDemand {
        capacity_bytes: semio_framework_value::factory_arc_birth_bytes::<Puzzle5dStorePreparationFactory>()
            + semio_framework_value::factory_arc_birth_bytes::<Puzzle5dHistoryPreparation>(),
        depth: 1,
    }
}

//#region 🔖️PlayApp
impl ArtifactEditor for Puzzle5dPlayApp {
    fn snapshot_byte_references(snapshot: &Puzzle5dPlaySnapshot, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let snapshot = snapshot.typed();
        let catalogs = snapshot.kind_catalogs_extra.iter().flat_map(|catalog| &catalog.parts).flat_map(|part| std::iter::once("").chain(part.representations.iter().map(|row| row.url.as_str())));
        let parts = snapshot.parts.iter().map(|part| part.part_3d.mesh_url.as_deref().unwrap_or(""));
        byte_roots::collect(catalogs.chain(parts), output, admit)
    }

    fn mutation_byte_references(mutation: &Puzzle5dMutation, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        match mutation {
            Puzzle5dMutation::ReplaceKindCatalogs(value) => byte_roots::collect(value.new_catalogs.iter().flat_map(|catalog| &catalog.parts).flat_map(|part| std::iter::once("").chain(part.representations.iter().map(|row| row.url.as_str()))), output, admit),
            Puzzle5dMutation::CreatePart(value) => byte_roots::collect(std::iter::once(value.part.part_3d.mesh_url.as_deref().unwrap_or("")), output, admit),
            Puzzle5dMutation::ChangePart3dMesh(value) => byte_roots::collect(std::iter::once(value.new_mesh_url.as_deref().unwrap_or("")), output, admit),
            Puzzle5dMutation::SpliceSceneRows(value) => byte_roots::collect(value.parts.iter().map(|part| part.part_3d.mesh_url.as_deref().unwrap_or("")), output, admit),
            Puzzle5dMutation::SpliceSceneRowBatch(value) => byte_roots::collect(value.edits.iter().flat_map(|edit| std::iter::once("").chain(edit.parts.iter().map(|part| part.part_3d.mesh_url.as_deref().unwrap_or("")))), output, admit),
            Puzzle5dMutation::DeletePart(_)
            | Puzzle5dMutation::MovePart2d(_)
            | Puzzle5dMutation::ReplacePart2dGeometry(_)
            | Puzzle5dMutation::EditPart2dText(_)
            | Puzzle5dMutation::ChangePart2dIcon(_)
            | Puzzle5dMutation::ChangePart2dHidden(_)
            | Puzzle5dMutation::ChangePart2dLocked(_)
            | Puzzle5dMutation::MovePart3d(_)
            | Puzzle5dMutation::RotatePart3d(_)
            | Puzzle5dMutation::ScalePart3d(_)
            | Puzzle5dMutation::EditPart3dLabel(_)
            | Puzzle5dMutation::ChangePartKind(_)
            | Puzzle5dMutation::ChangePartAnchor(_)
            | Puzzle5dMutation::AddPartGrip(_)
            | Puzzle5dMutation::RemovePartGrip(_)
            | Puzzle5dMutation::ReplacePartGrip(_)
            | Puzzle5dMutation::ConnectGrips(_)
            | Puzzle5dMutation::DisconnectGrips(_)
            | Puzzle5dMutation::ReplaceFastenerGeometry(_)
            | Puzzle5dMutation::ChangeFastenerKind(_)
            | Puzzle5dMutation::RenamePuzzle5d(_)
            | Puzzle5dMutation::ChangeDomain(_)
            | Puzzle5dMutation::ChangeDescription(_)
            | Puzzle5dMutation::ConnectKindCompatibility(_)
            | Puzzle5dMutation::DisconnectKindCompatibility(_)
            | Puzzle5dMutation::CreateTargetVolume(_)
            | Puzzle5dMutation::DeleteTargetVolume(_)
            | Puzzle5dMutation::MoveTargetVolume(_)
            | Puzzle5dMutation::RotateTargetVolume(_)
            | Puzzle5dMutation::ScaleTargetVolume(_)
            | Puzzle5dMutation::ChangeTargetVolumeHidden(_)
            | Puzzle5dMutation::ChangeTargetVolumeLocked(_)
            | Puzzle5dMutation::DragSelection2d(_)
            | Puzzle5dMutation::DragSelection3d(_)
            | Puzzle5dMutation::RotateSelection3d(_)
            | Puzzle5dMutation::ScaleSelection3d(_) => byte_roots::collect(std::iter::empty(), output, admit),
            _ => None,
        }
    }

    type Members = semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dMembers;
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_os_kernel::semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_os_kernel::semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot)
            .map_err(|error| Fault::from(error.to_string()))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, ValueError> {
        let document = snapshot.typed();
        semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::genesis_kind_catalogs_pack(
            &document.kind_catalogs, &document.kind_catalogs_extra, slot, child_id,
        )
    }

    const DIALECT: semio_plugin::app::Dialect = crate::PUZZLE5D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = PUZZLE5D_SCHEMA;
    type Snapshot = Puzzle5dPlaySnapshot;
    type Mutation = Puzzle5dMutation;
    type Config = Puzzle5dConfig;
    type ConfigMutation = Puzzle5dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = Puzzle5dPresence;
    type PresenceMutation = Puzzle5dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;
    type Command = Puzzle5dCommand;

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        window_ownership::register_config(registry)
    }

    /// 🪧️ A history-edit reference chip names its board/world entity as the outliner does ([`puzzle5d_entity_label`]).
    fn entity_label(snapshot: &Puzzle5dPlaySnapshot, kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        puzzle5d_entity_label(snapshot.typed(), kinds, id)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        window_ownership::register_transient(registry)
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

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    /// 👥️ Puzzle 5d presence is inline camera scalars, so the default root is its exact empty terminal.
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |_| true).expect("default Puzzle5d presence is the exact empty terminal")))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Puzzle5dStorePreparationFactory))
    }

    fn document_store_owners_source_demands() -> Result<RetirementDemand, ValueError> {
        let mut demand = document_store_owners::bounded_artifact_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()?;
        let semantics = puzzle5d_document_semantic_birth();
        demand.capacity_bytes = demand.capacity_bytes.checked_add(semantics.capacity_bytes)
            .ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Puzzle5d document catalog capacity overflows"))?;
        demand.depth = demand.depth.max(semantics.depth);
        Ok(demand)
    }

    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(document_store_owners::bounded_artifact_store_owners_with_semantic_preparations(grant, puzzle5d_document_semantic_birth(), || {
            (Arc::new(Puzzle5dStorePreparationFactory), Arc::new(Puzzle5dHistoryPreparation::default()))
        }).map(|(mut owners, progress)| {
            owners.operation_wire.source = semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::io::binary::mutations::prepared_operation_wire_source;
            owners.operation_wire = store::os_store::original_edit::with_original_edit_message(
                owners.operation_wire.with_original_target(Self::Mutation::original_conflict_target).with_original_binary_receiving(),
            );
            (owners, progress)
        }))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(Puzzle5dConfigStorePreparationFactory))
    }

    /// ⏯️ The fill utility's run and revalidate jobs and the brush utility's suggestions run: the puzzle 3d planners
    /// behind the 5d translation.
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        match request.tool_id {
            board2d::utilities::brush::UTILITY_ID => crate::editor::puzzle5d::precompute::brush::build_run_job(request),
            _ => Ok(None),
        }
    }

    /// 🎯️ The fill tool's run and revalidate jobs, retargeted in place across base and count changes.
    fn build_retargetable_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<Box<dyn semio_plugin::ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>>, Fault> {
        crate::editor::puzzle5d::precompute::fill::build_run_job(request)
    }

    /// 📜️ The retained command catalog's proofs plus the two host-configuration verbs' generic ones.
    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = Puzzle5dRetainedCommandProofs::proofs();
        proofs.extend(Puzzle5dHostConfigurationProofs::proofs());
        proofs
    }

    /// 🧠️ What one document instance retains across turns: puzzle 3d's brush suggestions link, which the brush run
    /// job follows and publishes to.
    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(Puzzle3dInstanceOperationOwner::default())
    }

    /// 🚦️ Starts, wakes or aborts the brush suggestions run for the grip the link points at.
    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Puzzle5dPlaySnapshot>, _cfg: &ConfigView<'_, Puzzle5dConfig>, _view: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
        owner.with_mut::<Puzzle3dInstanceOperationOwner, _>(|owner| Ok(semio_s_artifact_puzzle_3d_editor_modes::windows::main::utilities::brush::run_effects(&mut owner.brush_suggestions, doc.tool_run()))).unwrap_or_default()
    }


    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Puzzle5dRetainedCommandJobFactory::new(&controller_id))?;
        registry.register(Puzzle5dExportCommandJobFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_framework::ErasedToolJob>, _construction:&mut semio_framework_job::OriginalConstructionAdmission,cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        let original=request.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original puzzle5d producer request is absent"))?;
        if !PUZZLE5D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {return Ok(false);}
        if original.command.action_id()!=original.tool_id {return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"puzzle5d-command-tool-mismatch").into());}
        let tool_id=original.command.action_id();
        macro_rules! work {
            (|$request:ident| $make:expr) => {
                semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,Puzzle5dCommand::action_id,PUZZLE5D_RETAINED_RAW_BYTES,crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS,true,|$request|{let _=&$request;$make})
            };
        }
        macro_rules! seed {
            (|$request:ident,$seed:ident| $make:expr) => {{
                let bytes=original.authoring_seed.len();
                let demand=semio_framework_value::RetirementDemand{copy_bytes:bytes,capacity_bytes:bytes,depth:1,..Default::default()};
                semio_plugin::retained_command::producer::admit_retained_tool_producer_measured(request,output,cx,Puzzle5dCommand::action_id,PUZZLE5D_RETAINED_RAW_BYTES,crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS,true,demand,|$request,_|{
                    let $seed=$request.authoring_seed.clone();let capacity=$seed.capacity();
                    Ok(($make,semio_framework_job::RetainedCloneProgress{copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()}))
                })
            }};
        }
        macro_rules! owned {
            ($owner:ty, |$request:ident, $scope:ident| $make:expr) => {{
                let demand = <$owner>::original_birth_demands()?;
                semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
                    request, output, cx, Puzzle5dCommand::action_id, PUZZLE5D_RETAINED_RAW_BYTES,
                    crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS, true, demand,
                    |$request, $scope| { let _ = &$request; $make },
                )
            }};
        }
        let nonce=puzzle5d_operation_nonce(&original.operation);
        macro_rules! patch {
            ($owner:ty) => {{
                let demand = <$owner>::original_birth_demands(&original.command);
                semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
                    request, output, cx, Puzzle5dCommand::action_id, PUZZLE5D_RETAINED_RAW_BYTES,
                    crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS, true, demand,
                    |request, scope| <$owner>::from_original_construction(&request.command, scope),
                )
            }};
        }
        match tool_id {
            "engagementAbort" | "openVortexSuggestions" | "closeVortexSuggestions" => seed!(|request, seed| Puzzle5dWindowCommandWork::new(tool_id, seed).bound(request.instance_operation_owner.clone())),
            window if PUZZLE5D_WINDOW_TOOL_IDS.contains(&window) => seed!(|request, seed| Puzzle5dWindowCommandWork::new(window, seed).bound(request.instance_operation_owner.clone())),
            "addBrushPart" | "addPartKind" => owned!(Puzzle5dAddBrushPartWork, |request, scope| Puzzle5dAddBrushPartWork::from_original_construction(tool_id, scope).map(|(work, progress)| (work.bound(nonce), progress))),
            "applyBoardEvents" => owned!(Puzzle5dBoardEventsWork, |request, scope| Puzzle5dBoardEventsWork::from_original_construction(scope).map(|(work, progress)| (work.bound(nonce), progress))),
            "translateSelection" | "rotateSelection" | "scaleSelection" | "worldRelocate" | "relocateTargetVolume" => seed!(|request, seed| Puzzle5dTransformWork::new(tool_id, seed)),
            "patchPart" if puzzle5d_inspector_nudge(original.command.args()).is_some() => seed!(|request, seed| Puzzle5dTransformWork::new(tool_id, seed)),
            "focusSelection" => work!(|request| Puzzle5dFocusSelectionWork::default()),
            "patchPart" => patch!(Puzzle5dPatchPartWork),
            "patchFastener" => patch!(Puzzle5dPatchFastenerWork),
            "editFastener" => owned!(Puzzle5dEditFastenerWork, |request, scope| Puzzle5dEditFastenerWork::from_original_construction(scope)),
            "retargetFastener" => owned!(Puzzle5dRetargetFastenerWork, |request, scope| Puzzle5dRetargetFastenerWork::from_original_construction(scope)),
            "proximityConnect" => owned!(Puzzle5dProximityConnectWork, |request, scope| Puzzle5dProximityConnectWork::from_original_construction(scope).map(|(work, progress)| (work.bound(nonce), progress))),
            "patchGrip" => patch!(Puzzle5dPatchGripWork),
            "deleteFastener" => owned!(Puzzle5dDeleteFastenerWork, |request, scope| Puzzle5dDeleteFastenerWork::from_original_construction(scope)),
            "addNode" => owned!(Puzzle5dAddNodeWork, |request, scope| Puzzle5dAddNodeWork::from_original_construction(scope).map(|(work, progress)| (work.bound(nonce), progress))),
            "createFastener" => work!(|request| Puzzle5dCreateFastenerWork::default().bound(nonce)),
            "importSnapshot" if catalog_file::matches(original.command.args()) => work!(|request| catalog_file::Puzzle5dCatalogFileWork::default()),
            "exportSnapshot" => work!(|request| Puzzle5dExportWork::default()),
            "setActiveExample" => {
                let capacity = Puzzle5dSetActiveExampleWork::mutation_capacity(&original.command, &original.snapshot);
                let demand = Puzzle5dSetActiveExampleWork::original_birth_demands(capacity)?;
                semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
                    request, output, cx, Puzzle5dCommand::action_id, PUZZLE5D_RETAINED_RAW_BYTES,
                    crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS, true, demand,
                    |_, scope| Puzzle5dSetActiveExampleWork::from_original_construction(capacity, scope),
                )
            }
            "registerBrushMesh" => work!(|request| Puzzle5dRegisterBrushMeshWork::default()),
            "setPartKindWeight" | "setGripKindWeight" => owned!(Puzzle5dKindWeightWork, |_request, scope| Puzzle5dKindWeightWork::from_original_construction(tool_id, scope)),
            "worldPointerDown" | "canvasPointerDown" => work!(|request| crate::retained_command::NoopPuzzleCommandWork::new(tool_id)),
            _ => work!(|request| crate::retained_command::BoundedFirstStepCommandWork::new(tool_id, puzzle5d_retained_reduce::<Puzzle5dPlayApp>, puzzle5d_retained_extent)),
        }
    }

    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if body.is_none()&&!request.as_ref().is_some_and(|request|["copy","cut","paste","import-media"].contains(&request.tool_id.as_str())){return Ok(false)}
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,crate::editor::puzzle5d::session::Puzzle5dReservedWork>(request,body,construction,cx)
    }

    /// 📎 Ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W1d: replaces the old
    /// `crate::editor::puzzle5d::config::schema::register_app_schema()` self-registering call, which
    /// puzzle's plugin root used to reach `.setup()` for — `register_document_app`/`document_app`
    /// now call this automatically the moment `Puzzle5dPlayApp` is bound to a plugin, exactly like
    /// `🗒️note`'s own `app_schema` override.
    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::puzzle5d::config::schema::app_schema_descriptor())
    }

    /// 🚀️ Boots on `default_document()` and on NOTHING else.
    ///
    /// 🐛️ This used to pre-warm three statics before returning: `NAKAGIN_EXAMPLE_DOCUMENT` (168 355 B
    /// of DSL), `CAPSULE_DREAM_EXAMPLE_DOCUMENT` (3 035 200 B of DSL → ~3.5 MB of JSON → a typed
    /// `Puzzle5dDocument` of 2 880 parts) and `PUZZLE5D_EXAMPLE_OPERATIONS` — the 4×4 matrix of
    /// PAIRWISE semantic diffs between all four example documents, i.e. sixteen diffs, several of them
    /// between a 2 880-part and a 180-part document. Every mount of this app paid all of it before its
    /// first frame, which is why a pane took seconds to boot and why this crate's own example-switch
    /// and retained-import laws ran for over a minute each (the 2026-09-21 test binary was killed by
    /// the 10-minute watchdog). None of it is needed to produce the boot document, and nothing is lost:
    /// each static is a `LazyLock`, forced only when its example is switched to. That matrix has since been
    /// deleted outright.
    fn reference_birth()->Option<fn()->Result<Puzzle5dPlaySnapshot,semio_plugin::Fault>>{Some(||{
        puzzle5d_snapshot_from_document(&default_document()).map(Puzzle5dPlaySnapshot::new).map_err(|error|semio_plugin::reference_birth_fault("authored initial document admits",format_args!("{error:?}")))
    })}

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::Kit, form: MediaForm::Design })
    }

    fn copy_fragment(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, _cfg: &ConfigView<'_, Puzzle5dConfig>, interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        let (part_ids, fastener_ids) = puzzle5d_interaction_part_and_fastener_ids(interaction);
        puzzle5d_copy_fragment(doc.snapshot, &part_ids, &fastener_ids)
    }

    /// ✂️ B1: `ArtifactApp::cut_operations`'s signature carries no config output channel (it
    /// returns a bare `Vec<Self::Mutation>`, not an `Emit`), so this can only emit the document
    /// removal; clearing the selection is left to the framework's own post-cut selection reconciliation
    /// (the cut parts/fasteners are gone from the document either way, so a stale selection referencing
    /// them is inert until the next real selection action overwrites it).
    fn cut_operations(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, _cfg: &ConfigView<'_, Puzzle5dConfig>, interaction: &InteractionView<'_>) -> Vec<Puzzle5dMutation> {
        let (part_ids, fastener_ids) = puzzle5d_interaction_part_and_fastener_ids(interaction);
        puzzle5d_cut_operations(doc.snapshot, &part_ids, &fastener_ids)
    }

    /// 📋️ B1: `ArtifactApp::paste_operations` carries no `ConfigView` at all (only `doc`/
    /// `fragment`/`placement`), so the new selection can't be threaded through this call; a following
    /// `setSelection` command (which the host already issues after a paste in practice) is what
    /// actually selects the pasted parts now.
    fn paste_operations(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Vec<Puzzle5dMutation>, ClipboardError> {
        let expected = Self::clipboard_media_type().unwrap_or(MediaType { class: MediaClass::Kit, form: MediaForm::Design });
        if fragment.media_type != expected {
            return Err(ClipboardError::IncompatibleMediaType(fragment.media_type));
        }
        let fragment_value: Value = parse(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        let fragment_parts: Vec<Puzzle5dPart> = puzzle5d_record_from_projection(fragment_value.get("parts").cloned().unwrap_or_else(|| semio_framework_pack_json::json!([]))).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        let fragment_fasteners: Vec<Puzzle5dFastener> = puzzle5d_record_from_projection(fragment_value.get("fasteners").cloned().unwrap_or_else(|| semio_framework_pack_json::json!([]))).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        let before = puzzle5d_editor_projection(&doc.snapshot);
        let document: Puzzle5dDocument = <Puzzle5dDocument as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&before)).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        let delta = paste_delta_2d(&fragment_parts, &document.parts, placement);
        let (fresh_parts, fresh_fasteners) = paste_selection_local(&document, &fragment_parts, &fragment_fasteners, delta);
        puzzle5d_paste_mutations(fresh_parts, fresh_fasteners).map_err(|error| ClipboardError::ParseFailed(error.to_string()))
    }

    /// 🏷️ Maps each `Puzzle5dCommand` variant back to the action id it was declared under.
    fn command_id(command: &Puzzle5dCommand) -> &'static str {
        command.action_id()
    }

    /// 📢️ The localized notices of this guest's refusal codes ([`puzzle5d_fault_notices`]).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        puzzle5d_fault_notices()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        if let Some(flag) = puzzle5d_flag_value_argument(action) {
            args.and_then(|value| value.get(flag)).and_then(semio_framework_value::DslValue::as_bool).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("puzzle5d.action.flag-value-required"), format!("action '{action}' requires the boolean '{flag}' it sets")))?;
        }
        let args = args.map(semio_framework_pack_json::from_dsl_value);
        let window_id = args.as_ref().and_then(|value| value.get("windowId").or_else(|| value.get("window_id"))).and_then(Value::as_str).map(str::to_string);
        Puzzle5dCommand::try_from_action(action, args, window_id).ok_or_else(|| Fault::from(format!("unknown Puzzle 5D action '{action}'")))
    }

    /// 📥️ The reassembled import uses the declared Puzzle file wire budget.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, |command| {
            if matches!(command, Puzzle5dCommand::ImportSnapshot { .. }) {
                crate::retained_command::PUZZLE_IMPORT_RAW_BYTES
            } else {
                semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM
            }
        }))
    }

    /// 🧩️ Thin typed-command adapter — reconstructs the exact `(action, args, window_id)`
    /// triple `handle_action_impl` expects from the typed `Puzzle5dCommand`.
    fn handle(
        command: &Puzzle5dCommand,
        doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>,
        cfg: &ConfigView<'_, Puzzle5dConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Puzzle5dMutation, Puzzle5dConfigMutation, Self::DraftMutation>, Fault> {
        let selection = interaction.selection(PUZZLE5D_INTERACTION_DOMAIN);
        let window_id = view_state.and_then(|view| view.window_id.as_deref()).or_else(|| command.window_id()).unwrap_or(crate::editor::puzzle5d::entities::PUZZLE5D_WORLD_WINDOW_KIND_ID);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::Puzzle5dWindowTransient::default(), window_id);
        let authoring_seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        Ok(puzzle5d_handle_action::<Self>(authoring_seed, command.action_id(), command.args(), command.window_id(), doc.snapshot, &runtime, view_state, selection, None, None).0)
    }

    /// 🕹️ `vortex` domain topology (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM):
    /// parts and fasteners as flat roots, grips nested under their owning part (mirrors puzzle3d's
    /// object→vortex-marker nesting).
    fn interaction_topology(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, _cfg: &ConfigView<'_, Puzzle5dConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let document: Puzzle5dDocument = puzzle5d_document_from_snapshot(doc.snapshot.typed()).expect("admitted snapshot projects to native editor document");
        let mut ordered = Vec::new();
        for part in &document.parts {
            ordered.push(semio_plugin::TopologyNode { id: part.id.clone(), granularity: PUZZLE5D_GRANULARITY_PART.into(), parent: None });
            for grip in &part.grips {
                ordered.push(semio_plugin::TopologyNode { id: puzzle5d_grip_full_id(&part.id, &grip.id), granularity: PUZZLE5D_GRANULARITY_GRIP.into(), parent: Some(part.id.clone()) });
            }
        }
        for fastener in &document.fasteners {
            ordered.push(semio_plugin::TopologyNode { id: fastener.id.clone(), granularity: PUZZLE5D_GRANULARITY_FASTENER.into(), parent: None });
        }
        let mut domains = std::collections::BTreeMap::new();
        domains.insert(PUZZLE5D_INTERACTION_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered });
        semio_plugin::InteractionTopology { domains }
    
})())
}

    /// 🔌️ Declares puzzle5d's typed media I/O surface: the implicit document ports (from
    /// `.document([...])`/`.artifact_kind(...)` in `create_puzzle5d_app`) plus `kit:in` (accepting a
    /// `kit.catalog` fragment shaped like block3d's `puzzle3d_catalog_fragment`, fanning IN from
    /// potentially many producers) and `design:out` (this app's own `5d.puzzle` design artifact, fanning
    /// OUT to potentially many consumers).
    fn io() -> Option<AppIo> {
        let io = ::semio_framework_async::poll::resolve_ready(AppIo::from_artifact(
            "puzzle.5d",
            MediaType { class: MediaClass::Kit, form: MediaForm::Design },
            ArtifactPresentation { id: "5d.puzzle".into(), name: "5D Puzzle".into(), dimension: "5d".into(), component_kind: "puzzle5d".into() },
        ));
        Some(::semio_framework_async::poll::resolve_ready(io.with_ports(vec![
            MediaPortSpec {
                id: "kit:in".into(),
                label: LocalizedLabel::native("Kit Catalog", "Kit-Katalog"),
                direction: MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                kind_id: Some("kit.catalog".into()),
                required: false,
                multiplicity: PortMultiplicity::Many,
            },
            MediaPortSpec {
                id: crate::editor::puzzle5d::session::geometry::media::GEOMETRY_5D_PORT.into(),
                label: LocalizedLabel::native("5D Kit Catalog", "5D-Kit-Katalog"),
                direction: MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                kind_id: Some("kit.catalog.5d".into()),
                required: false,
                multiplicity: PortMultiplicity::Many,
            },
            MediaPortSpec {
                id: crate::editor::puzzle5d::session::geometry::media::GEOMETRY_BUNDLE_PORT.into(),
                label: LocalizedLabel::native("5D Kit Catalog Bundle", "5D-Kit-Katalogpaket"),
                direction: MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                kind_id: Some("kit.catalog.5d.bundle".into()),
                required: false,
                multiplicity: PortMultiplicity::Many,
            },
            MediaPortSpec {
                id: crate::editor::puzzle5d::session::PUZZLE5D_REWRITE_INPUT_PORT.into(),
                label: LocalizedLabel::native("Rewrite Rule", "Umschreibregel"),
                direction: MediaPortDirection::In,
                media_type: semio_s_artifact_trinity_rewriting_inferences::rule_media::REWRITE_MEDIA_TYPE,
                kind_id: Some(semio_s_artifact_trinity_rewriting_inferences::rule_media::REWRITE_MEDIA_SCHEMA.into()),
                required: false,
                multiplicity: PortMultiplicity::One,
            },
            MediaPortSpec {
                id: "design:out".into(),
                label: LocalizedLabel::native("5D Puzzle Design", "5D-Puzzle-Entwurf"),
                direction: MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Design },
                kind_id: Some("5d.puzzle".into()),
                required: false,
                multiplicity: PortMultiplicity::Many,
            },
        ])))
    }

    fn accepts_original_structured_media(port: &str, schema: &str, media_type: &MediaType) -> bool {
        use semio_s_artifact_trinity_rewriting_inferences::rule_media::{REWRITE_MEDIA_SCHEMA, REWRITE_MEDIA_TYPE};
        match port {
            crate::editor::puzzle5d::session::PUZZLE5D_REWRITE_INPUT_PORT => schema == REWRITE_MEDIA_SCHEMA && media_type == &REWRITE_MEDIA_TYPE,
            "kit:in" => matches!(schema, "kit.catalog" | crate::editor::puzzle5d::session::geometry::media::GEOMETRY_MEDIA_SCHEMA)
                && media_type == &(MediaType { class: MediaClass::Kit, form: MediaForm::Type }),
            crate::editor::puzzle5d::session::geometry::media::GEOMETRY_5D_PORT => schema == crate::editor::puzzle5d::session::geometry::media::GEOMETRY_MEDIA_SCHEMA
                && media_type == &(MediaType { class: MediaClass::Kit, form: MediaForm::Type }),
            _ => false,
        }
    }

    /// 🧵️ The synchronous editor callback is deliberately closed: production import enters only
    /// remains batch-only until an artifact-lane preparation owner can retire its publication roots.
    fn import_media(_port: &str, _media: &Media, _doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>) -> Result<Emit<Puzzle5dMutation, Puzzle5dConfigMutation, Self::DraftMutation>, MediaError> {
        Err(MediaError::NotImplemented)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, cfg: &ConfigView<'_, Puzzle5dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let projection = puzzle5d_editor_projection(&doc.snapshot);
        let window_for_body = if body_key == board2d::BODY_KEY { crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID } else { crate::editor::puzzle5d::entities::PUZZLE5D_WORLD_WINDOW_KIND_ID };
        let window_id = view_state.window_id.as_deref().unwrap_or(window_for_body);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::Puzzle5dWindowTransient::default(), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection(&projection, runtime, &active_utility);
        let labels = puzzle5d_labels(view_state).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.localization.unsupported", "puzzle5d has no authored label set for the host's locale/terminology axes"))?;
        let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
        let node = match body_key {
            board2d::BODY_KEY => board2d::render(&envelope, labels, None),
            world3d::BODY_KEY => world3d::render(&envelope, labels, doc.original_tool_run(), &crate::editor::puzzle5d::precompute::puzzle5d_mesh_lane(doc.snapshot, &envelope.document), None),
            artifact_panel::BODY_KEY => artifact_panel::render(&envelope, labels, &windows),
            catalogue::BODY_KEY => catalogue::render(&envelope, labels, &windows),
            inspection::BODY_KEY => inspection::render(&envelope, labels, &windows),
            settings_panel::BODY_KEY => settings_panel::render(&envelope, labels, settings_panel::panel_window_id(view_state)),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "puzzle5d unknown-body label admission failed")),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>,
        cfg: &ConfigView<'_, Puzzle5dConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let projection = puzzle5d_editor_projection(&doc.snapshot);
        let window_kind = window_ownership::kind_for_view(view_state).unwrap_or_else(|| if body_key == board2d::BODY_KEY { crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID } else { crate::editor::puzzle5d::entities::PUZZLE5D_WORLD_WINDOW_KIND_ID });
        let window_id = view_state.window_id.as_deref().unwrap_or(window_kind);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::transient_from_view(transient), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection_with_interaction(&projection, runtime, &active_utility, Puzzle5dInteractionSnapshot::from_interaction(interaction));
        let labels = puzzle5d_labels(view_state).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.localization.unsupported", "puzzle5d has no authored label set for the host's locale/terminology axes"))?;
        let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
        let menu_target = envelope.runtime.suggestion_menu.as_ref().map(|menu| menu.vortex_full_id.as_str());
        let suggestions = menu_target.and_then(|target| owner.with_mut::<Puzzle3dInstanceOperationOwner, _>(|owner| Ok(owner.brush_suggestions.found(target).cloned())).ok().flatten());
        let node = match body_key {
            board2d::BODY_KEY => board2d::render(&envelope, labels, suggestions.as_ref()),
            world3d::BODY_KEY => world3d::render(&envelope, labels, doc.original_tool_run(), &crate::editor::puzzle5d::precompute::puzzle5d_mesh_lane(doc.snapshot, &envelope.document), suggestions.as_ref()),
            artifact_panel::BODY_KEY => artifact_panel::render(&envelope, labels, &windows),
            catalogue::BODY_KEY => catalogue::render(&envelope, labels, &windows),
            inspection::BODY_KEY => inspection::render(&envelope, labels, &windows),
            settings_panel::BODY_KEY => settings_panel::render(&envelope, labels, settings_panel::panel_window_id(view_state)),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "puzzle5d unknown-body label admission failed")),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn window_engagements(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, cfg: &ConfigView<'_, Puzzle5dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        let projection = puzzle5d_editor_projection(&doc.snapshot);
        let Some(labels) = puzzle5d_labels(view_state) else { return HashMap::new() };
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let window_kind = window_ownership::kind_for_view(view_state).unwrap_or(crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::Puzzle5dWindowTransient::default(), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection(&projection, runtime, &active_utility);
        HashMap::from([(window_id.to_string(), edit::puzzle5d_engagement(&envelope, window_kind, labels, doc.tool_run_poll()))])
    }

    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>,
        cfg: &ConfigView<'_, Puzzle5dConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Some(labels) = puzzle5d_labels(view_state) else { return HashMap::new() };
        let window_kind = window_ownership::kind_for_view(view_state).unwrap_or(crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::transient_from_view(transient), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection(&puzzle5d_editor_projection(&doc.snapshot), runtime, &active_utility);
        HashMap::from([(window_id.to_string(), edit::puzzle5d_engagement(&envelope, window_kind, labels, doc.tool_run_poll()))])
    }

    fn window_measures(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, cfg: &ConfigView<'_, Puzzle5dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let projection = puzzle5d_editor_projection(&doc.snapshot);
        let Some(labels) = puzzle5d_labels(view_state) else { return HashMap::new() };
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let window_kind = window_ownership::kind_for_view(view_state).unwrap_or(crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::Puzzle5dWindowTransient::default(), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection(&projection, runtime, &active_utility);
        let measures = if window_kind == crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID { board2d::window_measures(&envelope, labels) } else { world3d::window_measures(&envelope, labels) };
        HashMap::from([(window_id.to_string(), measures)])
    }

    /// 🛠️ The mode-level tool options rail: the fill tool's count entry and distribution trees, live against
    /// this instance's run so the count reads `loading` while the run is working.
    fn tool_measures(doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>, cfg: &ConfigView<'_, Puzzle5dConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(labels) = puzzle5d_labels(view_state) else { return HashMap::new() };
        let window_id = view_state.window_id.as_deref().unwrap_or(crate::editor::puzzle5d::entities::PUZZLE5D_WORLD_WINDOW_KIND_ID);
        let runtime = window_ownership::runtime(cfg.snapshot, &window_ownership::config_from_view(cfg), &window_ownership::Puzzle5dWindowTransient::default(), window_id);
        let active_utility = puzzle5d_scene_active_utility(Some(view_state), Some(window_id));
        let envelope = scene_from_projection(&puzzle5d_editor_projection(&doc.snapshot), runtime, &active_utility);
        HashMap::from([(fill_tool::TOOL_ID.to_string(), fill_tool::measures(&envelope, labels, doc.tool_run_poll()))])
    }

    fn context_menu(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>,
        cfg: &ConfigView<'_, Puzzle5dConfig>,
        view_state: &semio_plugin::ViewModel,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        Self::context_menu_body(request, doc, cfg, view_state, &Puzzle5dInteractionSnapshot::default(), registry)
    }

    /// 🕹️ The live-`vortex`-domain twin: a grip or fastener selected in EITHER pane reaches the menu even though
    /// the world host's surface only reports its painted part ids.
    fn context_menu_with_request_context(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, Puzzle5dPlaySnapshot>,
        cfg: &ConfigView<'_, Puzzle5dConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &InteractionView<'_>,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        Self::context_menu_body(request, doc, cfg, view_state, &Puzzle5dInteractionSnapshot::from_interaction(interaction), registry)
    }
}
//#endregion 🔖️PlayApp

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this editor leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::Puzzle5dPlayApp>>(super::create_puzzle5d_app).await;
    }
}
