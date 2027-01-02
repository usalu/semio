//! 🕹️ Play app of the shooting editor: the `ShootingPlayApp` and its `ArtifactEditor` implementation. See [`super`].

use super::*;
use crate::editor::shooting::transient::{ShootingTransient, ShootingTransientMutation};
use semio_framework_2d_compute::EngineHandles;

type ShootingDocumentPreparation = store::ColdMutationApplyFactory<ShootingSnapshot, ShootingMutation>;

fn shooting_transient_footprint(_: &ShootingTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<ShootingTransientMutation>()))
}

/// 🫧️ The one transient mutation replaces the whole transient, so its admitted payload moves into the new root.
fn shooting_transient_transfer(mutation: ShootingTransientMutation) -> ShootingTransient {
    let ShootingTransientMutation::Snapshot { transient } = mutation;
    transient
}

//#region 🔖️ShootingPlayApp
/// 🧪️ B1: unit struct — every former runtime field now lives in `ShootingConfig`, written through
/// `ShootingConfigMutation`s.
#[derive(Default)]
pub struct ShootingPlayApp;

#[cfg(test)]
mod archive_reference_query_tests {
    use super::*;

    #[test]
    fn typed_query_obeys_reference_fixture_and_admission() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("../🎮️commands/📦️asset/🚚️interchange/🧪️tests/🔬️unit/references.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut snapshot = ShootingSnapshot::default();
            for (index, url) in row["urls"].as_array().unwrap().iter().enumerate() {
                snapshot.assets.push(crate::ShootingAsset { id: index.to_string(), name: String::new(), url: url.as_str().unwrap().into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None });
            }
            let mut output = [0u8; 4096];
            let len = <ShootingPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| true).unwrap();
            let actual: serde_json::Value = serde_json::from_slice(&output[..len]).unwrap();
            let expected = if row["expected"].is_null() { serde_json::json!({"version":1,"error":"invalid-reference"}) } else { serde_json::json!({"version":1,"references":row["expected"]}) };
            assert_eq!(actual, expected);
            assert!(<ShootingPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| false).is_none());
            assert!(<ShootingPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", b"x", &mut output, &mut |_| true).is_none());
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/archive-history.rs"]
mod archive_history_tests;

/// 🗂️ Admits and reads one canonical byte-file locator without scanning an unbounded payload.
fn archive_reference_url(url: &str, output: &mut [semio_os_kernel::ByteReference], used: &mut usize, admit: &mut dyn FnMut(u64) -> bool) -> Option<()> {
    if !admit(1) { return None; }
    let Some(line) = url.strip_prefix("semio-blob:") else { return Some(()); };
    if line.len() > 86 || !admit(u64::try_from(line.len()).ok()?.checked_mul(4)?.checked_add(8)?) { return None; }
    let parsed = semio_os_kernel::StoredReference::parse(line)?;
    let [semio_os_kernel::StoredReference::Bytes(reference)] = parsed.as_slice() else { return None; };
    for existing in output.get(..*used)? {
        if !admit(1) { return None; }
        if existing.root == reference.root { return (existing.byte_size == reference.byte_size).then_some(()); }
    }
    *output.get_mut(*used)? = *reference;
    *used = used.checked_add(1)?;
    Some(())
}

impl ArtifactEditor for ShootingPlayApp {
    fn snapshot_byte_references(snapshot: &ShootingSnapshot, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if !admit(1) { return None; }
        let mut used = 0;
        for asset in &snapshot.assets { archive_reference_url(&asset.url, output, &mut used, admit)?; }
        Some(used)
    }

    fn mutation_byte_references(mutation: &ShootingMutation, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if !admit(1) { return None; }
        let url = match mutation {
            ShootingMutation::CreateAsset(value) => Some(value.asset.url.as_str()),
            ShootingMutation::ChangeAssetUrl(value) => Some(value.new_url.as_str()),
            ShootingMutation::DeleteAsset(_) | ShootingMutation::RenameAsset(_) | ShootingMutation::ReorderAssets(_) |
            ShootingMutation::DragAssets(_) | ShootingMutation::RotateAssets(_) | ShootingMutation::ScaleAssets(_) |
            ShootingMutation::CreateShot(_) | ShootingMutation::DeleteShot(_) | ShootingMutation::RenameShot(_) |
            ShootingMutation::ChangeShotWidth(_) | ShootingMutation::ChangeShotHeight(_) | ShootingMutation::ChangeShotFormat(_) |
            ShootingMutation::ChangeShotShape(_) | ShootingMutation::ReorderShots(_) | ShootingMutation::ReplaceShotCamera(_) |
            ShootingMutation::CreateSavedCamera(_) | ShootingMutation::DeleteSavedCamera(_) | ShootingMutation::RenameSavedCamera(_) |
            ShootingMutation::ReplaceSavedCameraView(_) | ShootingMutation::ReorderSavedCameras(_) |
            ShootingMutation::SetActiveShot(_) | ShootingMutation::SetActiveAsset(_) |
            ShootingMutation::ChangeSceneSunEnabled(_) | ShootingMutation::ChangeSceneSunAzimuth(_) |
            ShootingMutation::ChangeSceneSunElevation(_) | ShootingMutation::ChangeSceneSunIntensity(_) |
            ShootingMutation::ChangeSceneAmbientIntensity(_) | ShootingMutation::ChangeSceneShadowEnabled(_) |
            ShootingMutation::ChangeSceneMaterialRoughness(_) | ShootingMutation::SetShotDrawing(_) |
            ShootingMutation::PatchShotCamera(_) | ShootingMutation::SetShotAutoFit(_) | ShootingMutation::SetShotSources(_) | ShootingMutation::SetAssetTransformAxis(_) |
            ShootingMutation::SetShotSheet(_) | ShootingMutation::SetShotSection(_) => None,
        };
        let mut used = 0;
        if let Some(url) = url { archive_reference_url(url, output, &mut used, admit)?; }
        Some(used)
    }


    fn document_query(snapshot: &ShootingSnapshot, _revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if capability != "archive-byte-references-v1" || !payload.is_empty() { return None; }
        let count = snapshot.assets.len();
        if count.checked_mul(std::mem::size_of::<semio_os_kernel::ByteReference>())? > output.len() || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let reply = match asset::interchange::snapshot_byte_references(snapshot) {
            Ok(references) => {
                let mut text = String::from("{\"version\":1,\"references\":[");
                for (index, reference) in references.into_iter().enumerate() {
                    let line = semio_os_kernel::StoredReference::line(&[reference.into()])?;
                    if text.len().checked_add(line.len())?.checked_add(3)? > output.len() { return None; }
                    if index > 0 { text.push(','); }
                    text.push('"'); text.push_str(&line); text.push('"');
                }
                text.push_str("]}"); text
            }
            Err(_) => String::from("{\"version\":1,\"error\":\"invalid-reference\"}"),
        };
        output.get_mut(..reply.len())?.copy_from_slice(reply.as_bytes());
        Some(reply.len())
    }

    /// 📢️ The localized notices of the refusals a shooting command raises.
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 3]> = std::sync::LazyLock::new(|| {
            [
                ("shooting.shot.value-invalid", LocalizedLabel::native("\"{value}\" is not a valid value for this shot setting.", "„{value}“ ist kein gültiger Wert für diese Aufnahme-Einstellung.")),
                ("shooting.export.nothing-to-export", LocalizedLabel::native("There is nothing to export. Import an asset and add a shot first.", "Es gibt nichts zu exportieren. Importiere zuerst ein Asset und füge eine Aufnahme hinzu.")),
                ("shooting.view.unknown", LocalizedLabel::native("\"{view}\" is not a standard view.", "„{view}“ ist keine Standardansicht.")),
            ]
        });
        NOTICES.as_slice()
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![
        crate::examples::demo::source(),
        crate::examples::hexagonal_cut_concrete_forest_left::source(),
    ]
    }
    type Snapshot = ShootingSnapshot;
    type Mutation = ShootingMutation;
    type Config = ShootingConfig;
    type ConfigMutation = ShootingConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = ShootingPresence;
    type PresenceMutation = ShootingPresenceMutation;
    type Transient = ShootingTransient;
    type TransientMutation = ShootingTransientMutation;

    type Command = ShootingCommand;

    const DIALECT: Dialect = crate::SHOOTING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SHOOTING_DOCUMENT_SCHEMA;

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<ShootingCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, shooting_command_maximum_raw_bytes))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| {
            semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<EditorApp<ShootingPlayApp>>(
                "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                "s.shooting.shooting@1/*#editor",
                factory,
                tool,
                SHOOTING_DOCUMENT_SCHEMA,
                contract,
            )
        };
        let mut proofs: Vec<_> = SHOOTING_BOUNDED_TOOL_IDS.iter().map(|tool| proof("ShootingCommandJobFactory", *tool, shooting_bounded_contract()).with_factory_type::<EditorApp<ShootingPlayApp>, ShootingCommandJobFactory>()).collect();
        proofs.extend(SHOOTING_FILE_IMPORT_TOOL_IDS.iter().map(|tool| proof("ShootingFileImportJobFactory", *tool, shooting_file_import_contract()).with_factory_type::<EditorApp<ShootingPlayApp>, ShootingFileImportJobFactory>()));
        proofs.extend(SHOOTING_BREP_PICKER_TOOL_IDS.iter().map(|tool| proof("ShootingBrepPickerJobFactory", *tool, shooting_brep_picker_contract()).with_factory_type::<EditorApp<ShootingPlayApp>, ShootingBrepPickerJobFactory>()));
        proofs
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(ShootingCommandJobFactory::new(&controller))?;
        registry.register(ShootingFileImportJobFactory::new(&controller))?;
        registry.register(ShootingBrepPickerJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let Some(maximum_raw_bytes) = shooting_tool_raw_bytes(&original.tool_id) else {
            return Ok(false);
        };
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Shooting command does not match its exact registered tool").into());
        }
        if shooting_bounded_extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Shooting bounded route exceeded its declared work extent").into());
        }
        let tool_id = original.command.command_id();
        if tool_id == "openBrepPicker" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, ShootingCommand::command_id, maximum_raw_bytes, 1, false, |_| ShootingBrepPickerWork::default());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, ShootingCommand::command_id, maximum_raw_bytes, SHOOTING_BOUNDED_WORK_ITEMS, false, |_request| ShootingCommandWork::new(tool_id))
    }

    fn build_original_picker_job(request: &mut Option<semio_plugin::ArtifactReservedToolJobRequest<EditorApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, brep_intake::ShootingPickedBrepWork>(request, body, construction, cx)
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::shooting::config::schema::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<ShootingSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot())
    })}

    fn io() -> Option<AppIo> {
        Some(shooting_io())
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, ShootingDocumentPreparation>(
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
        )
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(
            grant,
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
            ShootingDocumentPreparation::default,
        ))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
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

    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    /// 👥️ Shooting presence is a shot-id list plus one camera, so the default root is its exact empty terminal.
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |_| true).expect("default shooting presence is the exact empty terminal")))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
            shooting_transient_footprint,
            shooting_transient_transfer,
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::Transient>::default()),
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::TransientMutation>::default()),
        )))
    }

    /// 🎞️ `photos:out` (see `shooting_photo_media`) plus the
    /// inherited `document:out` default (the pack of `doc.snapshot`, replicated inline — overriding
    /// `export_media` shadows the trait's provided body for every port on this app, not just the new
    /// one).
    fn export_media(port: &str, doc: &ArtifactView<'_, ShootingSnapshot>) -> Result<Media, MediaError> {
        match port {
            "photos:out" => shooting_photo_media(doc.snapshot),
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🧬️ `"artifact:in"` is handled below as a `reset_document_effect` (a `Effect::LoadDocument`, outside undo history);
    /// whole-document replace has no mutation.
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, ShootingSnapshot>) -> Result<Emit<ShootingMutation, ShootingConfigMutation, NoDraftMutation>, MediaError> {
        if port != "artifact:in" {
            return Err(MediaError::NotImplemented);
        }
        let MediaPayload::Structured { json, .. } = &media.payload else {
            return Err(MediaError::Payload(port.to_string(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
        };
        let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        let snapshot = <ShootingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        Ok(Emit { effects: vec![reset_document_effect(&snapshot)], ..Default::default() })
    }

    /// 🏷️ Maps each `ShootingCommand` variant back to the action id it was declared under in
    /// `create_shooting_app` — used by `VcsArtifactApp` for command-log labeling and the registry's
    /// View/Shell kind-discipline check.
    fn command_id(command: &ShootingCommand) -> &'static str {
        command.command_id()
    }

    /// 🕹️ The flat `assets` domain: every asset of the document at `asset` granularity, in document order — without
    /// it the framework's revalidation drops every pick, and an id-less gumball gesture finds no selection to move.
    fn interaction_topology(doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let ordered = doc.snapshot.assets.iter().map(|asset| semio_plugin::TopologyNode { id: asset.id.clone(), granularity: "asset".into(), parent: None }).collect();
        semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(SHOOTING_INTERACTION_DOMAIN.into(), semio_plugin::DomainTopology { ordered })]) }
    
})())
}

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &ShootingCommand,
        doc: &ArtifactView<'_, ShootingSnapshot>,
        cfg: &ConfigView<'_, ShootingConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<ShootingMutation, ShootingConfigMutation, Self::DraftMutation>, Fault> {
        let mut ctx = ShootingDispatchCtx { selected_asset_ids: interaction.selection(SHOOTING_INTERACTION_DOMAIN).ids.clone(), view: view_state.cloned().map(std::sync::Arc::new), ..Default::default() };
        command.dispatch(doc, cfg, &mut ctx)
    }

    /// 🧮️ This app's typed configuration spec — mirrors `ShootingConfig`'s three sticky-default fields,
    /// each grounded in an existing `.action_args` default (see that struct's doc).
    fn config_spec() -> semio_plugin::ConfigSpec {
        semio_plugin::ConfigSpec {
            fields: vec![
                ActionArgDef::select(
                    "defaultShotFormat",
                    LocalizedLabel::native("Default Shot Format", "Standard-Aufnahmeformat"),
                    vec![ActionArgOption::new("svg", LocalizedLabel::native("SVG", "SVG")), ActionArgOption::new("png", LocalizedLabel::native("PNG", "PNG"))],
                )
                .default_value(&"svg"),
                ActionArgDef::select(
                    "defaultShotShape",
                    LocalizedLabel::native("Default Shot Shape", "Standard-Aufnahmeform"),
                    vec![ActionArgOption::new("rectangle", LocalizedLabel::native("Rectangle", "Rechteck")), ActionArgOption::new("ellipse", LocalizedLabel::native("Ellipse", "Ellipse"))],
                )
                .default_value(&"rectangle"),
                ActionArgDef::select("defaultAssetFormat", LocalizedLabel::native("Default Asset Format", "Standard-Asset-Format"), vec![ActionArgOption::new("glb", LocalizedLabel::native("GLB", "GLB"))]).default_value(&"glb"),
            ],
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, &ShootingTransient::default(), &[])
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, ShootingSnapshot>,
        cfg: &ConfigView<'_, ShootingConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, ShootingTransient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, transient.snapshot, &interaction.selection(SHOOTING_INTERACTION_DOMAIN).ids).map(Some).map_err(Into::into)
    }

    fn window_engagements(doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        let labels = shooting_play_labels(view_state);
        HashMap::from([(SHOOTING_PLAY_WINDOW_SCENE.into(), scene_window::engagement(doc.snapshot, labels)), (SHOOTING_PLAY_WINDOW_ICON.into(), icon_window::engagement(doc.snapshot, labels))])
    }

    fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        if request.surface.as_ref().is_none_or(|surface| surface.kind != "world3d") {
            return Vec::new();
        }
        scene_window::context_menu(doc.snapshot, shooting_play_labels(view_state), Menu::of(registry, view_state))
    }

    fn window_measures(doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = shooting_play_labels(view_state);
        HashMap::from([(SHOOTING_PLAY_WINDOW_SCENE.into(), scene_window::window_measures(doc.snapshot, cfg.snapshot.center_model, labels)), (SHOOTING_PLAY_WINDOW_ICON.into(), icon_window::window_measures(doc.snapshot, labels))])
    }
}
impl ShootingPlayApp {
    /// 🖼️ One body of the editor, from the document, the config, the source layers the scene hosts reported and the picked assets.
    fn render_body(body_key: &str, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, view_state: &semio_plugin::ViewModel, transient: &ShootingTransient, selected_assets: &[String]) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let snapshot = doc.snapshot;
        let labels = shooting_play_labels(view_state);
        match body_key {
            SHOOTING_PLAY_BODY_SCENE => scene_window::render(snapshot, cfg.snapshot, view_state.window_utility(None).unwrap_or_default(), view_state.locale, transient, selected_assets),
            SHOOTING_PLAY_BODY_ICON => icon_window::render(snapshot, cfg.snapshot, view_state.locale),
            SHOOTING_PLAY_BODY_ARTIFACT => document_panel::render(snapshot, &cfg.snapshot.selected_shot_ids, labels, &semio_plugin::TreeWindows::for_body(view_state, SHOOTING_PLAY_BODY_ARTIFACT)),
            SHOOTING_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, SHOOTING_PLAY_BODY_CATALOGUE)),
            SHOOTING_PLAY_BODY_INSPECTION => inspection_panel::render(snapshot, cfg.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, SHOOTING_PLAY_BODY_INSPECTION), transient),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| ui_capacity_error()),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️ShootingPlayApp
