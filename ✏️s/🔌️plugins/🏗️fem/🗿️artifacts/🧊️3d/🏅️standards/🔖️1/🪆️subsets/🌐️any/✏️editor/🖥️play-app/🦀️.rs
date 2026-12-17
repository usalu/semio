//! 🖥️ Play app of the FEM 3D editor: the `Fem3dPlayApp` and its `ArtifactEditor` implementation. See [`super`].

use super::*;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::FEM3D_PLAY_CONTROLLER_ID;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Fem3dPlayApp
/// 🧮️ v0 design: results are recomputed fresh inside `render()`, no cache, no `RunAnalysis` operation.
/// Persisted viewport preferences belong to their exact Model or Results window configuration.
#[derive(Default)]
pub struct Fem3dPlayApp;

thread_local! {
    /// 🅿️ Gumball preview owners whose retirement the mounted maintenance and close turns finish, because it waits on owners that only advance between turns.
    static PARKED_PREVIEWS: std::cell::RefCell<semio_s_fem_app_surface::ParkedPreviews<Fem3dSnapshot>> = const { std::cell::RefCell::new(semio_s_fem_app_surface::ParkedPreviews::new()) };
}

/// 🫧️ The one transient mutation replaces the whole gumball transient, so its admitted payload moves into the new transient.
fn fem3d_transient_footprint(_: &<Fem3dPlayApp as ArtifactEditor>::TransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<<Fem3dPlayApp as ArtifactEditor>::TransientMutation>()))
}

fn fem3d_transient_transfer(mutation: <Fem3dPlayApp as ArtifactEditor>::TransientMutation) -> <Fem3dPlayApp as ArtifactEditor>::Transient {
    let semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation::Snapshot { transient } = mutation;
    transient
}

/// 📣️ The EN/DE notices of every refusal the FEM 3D editor raises with a `{name}` param: the gumball and canvas table it shares with FEM 2D, then the `addCombination` terms and `addSolid` refusals.
fn fem3d_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let notice = LocalizedLabel::native;
        let mut table = semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::fem_fault_notices().to_vec();
        table.extend([
            ("fem3d.combination.terms-unreadable", notice("The terms '{terms}' could not be read. Write load case ids with factors, for example dead:1.35, live:1.5 or dead=1.35, live=1.5 or 1.35 dead + 1.5 live or JSON [[\"dead\", 1.35], [\"live\", 1.5]].", "Die Terme '{terms}' konnten nicht gelesen werden. Gib Lastfall-Kennungen mit Faktoren an, zum Beispiel dead:1.35, live:1.5 oder dead=1.35, live=1.5 oder 1.35 dead + 1.5 live oder JSON [[\"dead\", 1.35], [\"live\", 1.5]].")),
            ("fem3d.combination.terms-empty", notice("A combination needs at least one term, for example dead:1.35.", "Eine Kombination braucht mindestens einen Term, zum Beispiel dead:1.35.")),
            ("fem3d.combination.terms-case-unknown", notice("'{case}' is not a load case of this document.", "'{case}' ist kein Lastfall dieses Dokuments.")),
            ("fem3d.combination.terms-case-repeated", notice("The load case '{case}' appears more than once.", "Der Lastfall '{case}' kommt mehrfach vor.")),
            ("fem3d.combination.terms-factor-invalid", notice("The factor of '{case}' is not a finite number.", "Der Faktor von '{case}' ist keine endliche Zahl.")),
            ("fem3d.solid.material-unknown", notice("'{material}' is not a material of this document. Add a material first or use the id of an existing one.", "'{material}' ist kein Material dieses Dokuments. Füge zuerst ein Material hinzu oder nutze die Kennung eines vorhandenen.")),
            ("fem3d.solid.extent", notice("A solid needs a positive width, depth and height.", "Ein Volumenkörper braucht positive Breite, Tiefe und Höhe.")),
        ]);
        table.extend(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::fem_editor_fault_notices("fem3d", &[("node", "node", "Knoten"), ("element", "element", "Element"), ("material", "material", "Material"), ("section", "section", "Querschnitt"), ("support", "support", "Lager"), ("solid", "solid", "Volumenkörper"), ("load", "load", "Last"), ("load-case", "load case", "Lastfall"), ("combination", "combination", "Kombination")]));
        table.extend([
            ("fem3d.camera.orbit-required", notice("Set Camera needs a camera: a position, a target and a zoom.", "Kamera festlegen braucht eine Kamera: Position, Ziel und Zoom.")),
            ("fem3d.camera.orbit-invalid", notice("This camera is not valid: {reason}.", "Diese Kamera ist nicht gültig: {reason}.")),
            ("fem3d.self-weight.case-unknown", notice("'{case}' is not a load case of this document.", "'{case}' ist kein Lastfall dieses Dokuments.")),
            ("fem3d.analysis.nothing", notice("Give at least one analysis setting to change: modal count, buckling count or deformation scale.", "Gib mindestens eine zu ändernde Analyseeinstellung an: Anzahl Moden, Anzahl Beulmoden oder Verformungsmaßstab.")),
            ("fem3d.analysis.value", notice("'{value}' is not a number.", "'{value}' ist keine Zahl.")),
            ("fem3d.settings.count-invalid", notice("'{field}' must be an unsigned 32-bit whole number.", "'{field}' muss eine vorzeichenlose 32-Bit-Ganzzahl sein.")),
            ("fem3d.analysis.field", notice("'{field}' is not an analysis setting.", "'{field}' ist keine Analyseeinstellung.")),
            ("fem3d.remove-selection.empty", notice("Nothing is selected to remove. Select something in the model first.", "Es ist nichts zum Entfernen ausgewählt. Wähle zuerst etwas im Modell aus.")),
            ("fem3d.remove-selection.material-referenced", notice("Nothing was removed: the material '{id}' is still used by {referrers}. Remove or change those first.", "Nichts wurde entfernt: Das Material '{id}' wird noch von {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem3d.remove-selection.section-referenced", notice("Nothing was removed: the section '{id}' is still used by {referrers}. Remove or change those first.", "Nichts wurde entfernt: Der Querschnitt '{id}' wird noch von {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem3d.remove-selection.load-case-referenced", notice("Nothing was removed: the load case '{id}' is still used by the combinations {referrers}. Remove or change those first.", "Nichts wurde entfernt: Der Lastfall '{id}' wird noch von den Kombinationen {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem3d.remove-selection.identity-refused", notice("Nothing was removed: the selection no longer matches the document. Select again.", "Nichts wurde entfernt: Die Auswahl passt nicht mehr zum Dokument. Wähle erneut.")),
            ("fem3d.interaction.identity-refused", notice("The selection no longer matches the document. Select again.", "Die Auswahl passt nicht mehr zum Dokument. Wähle erneut.")),
            ("fem3d.gumball.identity-refused", notice("The gumball no longer matches the document. Select again.", "Der Transformationsgriff passt nicht mehr zum Dokument. Wähle erneut.")),
        ]);
        table
    });
    &NOTICES
}

impl ArtifactEditor for Fem3dPlayApp {
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        use semio_s_artifact_fem_3d_editor_session::editor::fem3d::session;
        if request.tool_id != session::FEM3D_ANALYSIS_TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run { return Ok(None); }
        Ok(Some(Box::new(session::FemAnalysisToolJob::new(request.identity, request.port))))
    }

    fn admit_tool_run_shared_work(request: semio_plugin::ToolRunSharedWorkAdmission<'_, EditorApp<Self>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_fem_3d_editor_session::editor::fem3d::session;
        if request.tool_id != session::FEM3D_ANALYSIS_TOOL_ID { return Ok(true); }
        let window = request.window.ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM analysis requires its exact Results window"))?;
        if window.get::<window_results::config::Fem3dResultsWindowConfigOwner>().is_none() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM analysis requires a Results window").into()); }
        session::admit_tool_run_subscription(request.identity, window.authority, request.port, cx)
    }

    fn release_tool_run_shared_work(request: semio_plugin::ToolRunSharedWorkRelease<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_fem_3d_editor_session::editor::fem3d::session;
        if request.tool_id != session::FEM3D_ANALYSIS_TOOL_ID { return Ok(true); }
        session::release_tool_run_subscription(request.identity, cx)
    }

    fn tool_run_shared_work_release_demand(request: semio_plugin::ToolRunSharedWorkRelease<'_>, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_s_artifact_fem_3d_editor_session::editor::fem3d::session;
        if request.tool_id != session::FEM3D_ANALYSIS_TOOL_ID { return Ok(Default::default()); }
        session::tool_run_subscription_close_demand(request.identity, body)
    }

    /// 📢️ The localized notices of the gumball and canvas refusals (design §20.12), the fem 2d table.
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        fem3d_fault_notices()
    }

    /// 🎯️ A pick repaints the two worlds and the two panels that render the selection; Results and History read none. See [`semio_s_fem_app_surface::fem_interaction_scope`].
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        semio_s_fem_app_surface::fem_interaction_scope(verb, domains, FEM3D_INTERACTION_DOMAIN, &[window_model::FEM3D_BODY_MODEL, window_results::FEM3D_BODY_RESULTS], &[inspection_panel::BODY_KEY, artifact_panel::BODY_KEY])
    }

    type Snapshot = Fem3dSnapshot;
    type Mutation = Fem3dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransient;
    type TransientMutation = semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation;

    type Command = Fem3dCommand;

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        None
    }

    /// 🪪️ W2 packet P7: the canonical `ArtifactEditor::DIALECT`, derived from the artifact-level
    /// `FEM3D_DIALECT` constant (`🗿️artifacts/🧊️3d/🦀️.rs`) so the sibling `👁️viewer` surface
    /// can read the very same value without ever importing through this `editor` module.
    const DIALECT: Dialect = semio_s_artifact_fem_3d_io::standards::v1::subsets::any::io::FEM3D_DIALECT;

    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FEM_3D_SCHEMA;

    /// 📬️ Required by the Artifact publication lane — see `Fem3dArtifactPreparationFactory`.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Fem3dArtifactPreparationFactory))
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
        Some(fem3d_envelope_decode_owner_bundle())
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
        Some(semio_plugin::bounded_presence_store_disposer::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
            fem3d_transient_footprint,
            fem3d_transient_transfer,
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::Transient>::default()),
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::TransientMutation>::default()),
        )))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<window_model::config::Fem3dModelWindowConfigOwner>()?;
        registry.register::<window_results::config::Fem3dResultsWindowConfigOwner>()
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<draw_solid::transient::DraftOwner>()?;
        registry.register::<window_results::transient::Fem3dResultsWindowTransientOwner>()
    }

    /// 🎯️ The playback chain publishes into ONE results window's transient: the tick names it off its
    /// PAYLOAD (the shell redispatches a self-armed `DispatchAction` under whichever pane is
    /// current), and a panel-tagged transport gesture names it the same way so a pause can rest
    /// where the running clock is. The runtime validates the id against the trusted roster and
    /// captures that exact window's mutation authority.
    fn retained_typed_window_config_target<'a>(verb: &str, command: &'a Fem3dCommand, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let Some(view) = view else { return Ok(None) };
        let requested = match command {
            Fem3dCommand::SetResultDisplay(payload) => payload.window_id.as_deref(),
            Fem3dCommand::SetResultAnimation(payload) => payload.window_id.as_deref(),
            Fem3dCommand::ResultAnimationTick(payload) => Some(payload.window_id.as_str()),
            Fem3dCommand::ResetWindowSettings(payload) => return payload.target(Some(view), window_model::FEM3D_WINDOW_MODEL, window_results::FEM3D_WINDOW_RESULTS).map(Some),
            Fem3dCommand::FocusEntity(_) => {
                let (id, kind) = focus_entity::addressed_window(view)?;
                let kind = match kind {
                    window_model::FEM3D_WINDOW_MODEL => window_model::FEM3D_WINDOW_MODEL,
                    window_results::FEM3D_WINDOW_RESULTS => window_results::FEM3D_WINDOW_RESULTS,
                    _ => return Err(Fault::from("focusEntity requires a FEM model or results window")),
                };
                return Ok(Some((id, kind)));
            }
            _ => return Self::retained_window_config_target(verb, Some(view)),
        };
        let target = requested.filter(|id| !id.is_empty()).or_else(|| results_window_instance_id(view));
        Ok(target.map(|id| (id, window_results::FEM3D_WINDOW_RESULTS)))
    }

    fn linked_render_window<'a>(body_key: &str, view: &'a ViewModel) -> Option<&'a str> {
        (body_key == results_panel::BODY_KEY).then(|| results_window_instance_id(view)).flatten()
    }

    fn retained_window_transient_target<'a>(command: &'a Fem3dCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        if let Some(edit) = draft_edit(command) {
            return draw_solid_command::addressed_window(&edit, view).map(|id| Some((id, window_model::FEM3D_WINDOW_MODEL)));
        }
        let kind = window_results::transient::WINDOW_KIND_ID;
        Ok(match command {
            Fem3dCommand::ResultAnimationTick(payload) if !payload.window_id.is_empty() => set_result_animation::playback_transient_target(payload.window_id.as_str(), view, kind),
            Fem3dCommand::SetResultAnimation(payload) => payload.window_id.as_deref().filter(|id| !id.is_empty()).and_then(|id| set_result_animation::playback_transient_target(id, view, kind)),
            _ => None,
        })
    }



    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Fem3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🦀️.rs",
        controller: FEM3D_PLAY_CONTROLLER_ID,
        artifact_schema: "fem.3d",
        factory: "Fem3dRetainedCommandJobFactory",
        factory_type: Fem3dRetainedCommandJobFactory,
        tools: {
            "addNode" => fem3d_tool_contract("addNode"),
            "addBar" => fem3d_tool_contract("addBar"),
            "addFrame" => fem3d_tool_contract("addFrame"),
            "addMaterial" => fem3d_tool_contract("addMaterial"),
            "addSection" => fem3d_tool_contract("addSection"),
            "addSupport" => fem3d_tool_contract("addSupport"),
            "addNodalLoad" => fem3d_tool_contract("addNodalLoad"),
            "addMemberUdl" => fem3d_tool_contract("addMemberUdl"),
            "addAreaLoad" => fem3d_tool_contract("addAreaLoad"),
            "addSolid" => fem3d_tool_contract("addSolid"),
            "addLoadCase" => fem3d_tool_contract("addLoadCase"),
            "addCombination" => fem3d_tool_contract("addCombination"),
            "setSelfWeight" => fem3d_tool_contract("setSelfWeight"),
            "setAnalysisSettings" => fem3d_tool_contract("setAnalysisSettings"),
            "removeSelection" => fem3d_tool_contract("removeSelection"),
            "setActiveExample" => fem3d_tool_contract("setActiveExample"),
            "setCamera" => fem3d_tool_contract("setCamera"),
            "setResultDisplay" => fem3d_tool_contract("setResultDisplay"),
            "patchNode" => fem3d_tool_contract("patchNode"),
            "patchElement" => fem3d_tool_contract("patchElement"),
            "patchMaterial" => fem3d_tool_contract("patchMaterial"),
            "patchSection" => fem3d_tool_contract("patchSection"),
            "patchSupport" => fem3d_tool_contract("patchSupport"),
            "patchSolid" => fem3d_tool_contract("patchSolid"),
            "patchLoad" => fem3d_tool_contract("patchLoad"),
            "patchLoadCase" => fem3d_tool_contract("patchLoadCase"),
            "patchCombination" => fem3d_tool_contract("patchCombination"),
            "setResultAnimation" => fem3d_tool_contract("setResultAnimation"),
            "resultAnimationTick" => fem3d_tool_contract("resultAnimationTick"),
            "focusEntity" => fem3d_tool_contract("focusEntity"),
            "translateSelection" => fem3d_tool_contract("translateSelection"),
            "rotateSelection" => fem3d_tool_contract("rotateSelection"),
            "scaleSelection" => fem3d_tool_contract("scaleSelection"),
            "setMeshSettings" => fem3d_tool_contract("setMeshSettings"),
            "addMeshSize" => fem3d_tool_contract("addMeshSize"),
            "patchMeshSize" => fem3d_tool_contract("patchMeshSize"),
            "removeMeshSize" => fem3d_tool_contract("removeMeshSize"),
            "addFaceLoad" => fem3d_tool_contract("addFaceLoad"),
            "addPointLoad" => fem3d_tool_contract("addPointLoad"),
            "addThermalLoad" => fem3d_tool_contract("addThermalLoad"),
            "addPrescribedDisplacement" => fem3d_tool_contract("addPrescribedDisplacement"),
            "requestFaceLoad" => fem3d_tool_contract("requestFaceLoad"),
            "requestNodalLoad" => fem3d_tool_contract("requestNodalLoad"),
            "requestMemberUdl" => fem3d_tool_contract("requestMemberUdl"),
            "requestPointLoad" => fem3d_tool_contract("requestPointLoad"),
            "requestThermalLoad" => fem3d_tool_contract("requestThermalLoad"),
            "requestMemberThermalLoad" => fem3d_tool_contract("requestMemberThermalLoad"),
            "requestPrescribedDisplacement" => fem3d_tool_contract("requestPrescribedDisplacement"),
            "requestNodeSupport" => fem3d_tool_contract("requestNodeSupport"),
            "requestAreaLoad" => fem3d_tool_contract("requestAreaLoad"),
            "addFaceSupport" => fem3d_tool_contract("addFaceSupport"),
            "resetWindowSettings" => fem3d_tool_contract("resetWindowSettings"),
            "requestFaceSupport" => fem3d_tool_contract("requestFaceSupport"),
            "worldPointerDown" => fem3d_tool_contract("worldPointerDown"),
            "worldPointerCancel" => fem3d_tool_contract("worldPointerCancel"),
            "finishSolidRing" => fem3d_tool_contract("finishSolidRing"),
            "finishDrawnSolid" => fem3d_tool_contract("finishDrawnSolid"),
            "setSolidDraftPlane" => fem3d_tool_contract("setSolidDraftPlane"),
            "setTransformGumballFlag" => fem3d_tool_contract("setTransformGumballFlag")
        }
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Fem3dRetainedCommandJobFactory::new(&controller))
    }

    /// 🎯️ The one reducer pass of the tools declared `ToolExecutionShape::BoundedOneShot`.
    fn bounded_one_shot_reduce(input: &semio_plugin::ArtifactBoundedOneShotInputs<'_, EditorApp<Self>>) -> Result<Emit<Fem3dMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        fem3d_one_shot_reduce(input)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_framework_job::OriginalConstructionAdmission,cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original FEM request is absent"))?;
        if !FEM3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("app.command.tool-mismatch"), "fem3d retained command does not match its exact registered tool").into());
        }
        if fem3d_retained_extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(Fault::from("fem3d-command-payload-too-large").into());
        }

        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Fem3dCommand::command_id, FEM3D_RETAINED_RAW_BYTES, FEM3D_RETAINED_WORK_ITEMS, true, |_original| Fem3dCommandWork::new(tool_id))
    }

    /// 🚀️ Boots on the bundled `default` example instead of the empty document — the Model window is a
    /// `World3d` surface fed by `live_visual`, and an empty boot document meshes to nothing, so the very
    /// first paint was a blank scene until a client dispatched `setActiveExample`. Mirrors the sibling
    /// `Fem3dViewer::initial_snapshot` (and block3d's `block3d_boot_snapshot`) so editor and viewer boot
    /// the same geometry. See `semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::fem3d_boot_snapshot`.
    fn reference_birth()->Option<fn()->Result<Fem3dSnapshot,semio_plugin::Fault>>{Some(||{
        semio_s_artifact_fem_3d_io::standards::v1::subsets::any::io::fem3d_boot_snapshot().map_err(|error|semio_plugin::reference_birth_fault("fem3d bundled boot document",error))
    })}

    fn io() -> Option<AppIo> {
        Some(fem3d_io())
    }

    fn interaction_topology(doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_interaction_topology(doc.snapshot))
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(fem3d_clipboard_media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        fem3d_copy_fragment(doc.snapshot, &Fem3dInteractionSnapshot::from_interaction(interaction).selected_ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Vec<Fem3dMutation> {
        fem3d_cut_operations(doc, cfg, &Fem3dInteractionSnapshot::from_interaction(interaction).selected_ids)
    }

    fn paste_operations(doc: &ArtifactView<'_, Fem3dSnapshot>, fragment: &semio_framework::kernel::ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Vec<Fem3dMutation>, semio_framework::kernel::ClipboardError> {
        fem3d_paste_operations(doc, fragment, placement)
    }

    fn mounted_job_maintenance_phase(instance_id: u32) -> Option<semio_plugin::MountedOwnerPhaseV1> {
        (PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) || semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::maintenance_pending(instance_id)).then_some(semio_plugin::MountedOwnerPhaseV1::Maintenance)
    }

    fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, false, body));
        }
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::maintenance_demands(instance_id)
    }

    fn mounted_job_close_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, true, body));
        }
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::close_demands(instance_id)
    }

    fn mounted_job_maintenance_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, false, cx, grant));
        }
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::maintenance_step(instance_id, cx, grant)
    }

    fn take_mounted_pending_effects_retry(instance_id: u32) -> bool {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::take_pending_effects_retry(instance_id)
    }
    fn mounted_ui_refresh_pending(instance_id: u32) -> bool {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::mounted_ui_refresh_pending(instance_id)
    }
    fn take_mounted_ui_refresh(instance_id: u32) -> bool {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::take_mounted_ui_refresh(instance_id)
    }
    fn mounted_job_preparation_retry_demand(operation: AppRenderOperationContext, snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::mounted_rebind_preparation_demand(operation, snapshot)
    }
    fn mounted_deferred_retirement_pending(instance_id: u32) -> bool {
        PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) || semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::deferred_retirement_pending(instance_id)
    }

    fn mounted_job_close_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, true, cx, grant));
        }
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::close_step(instance_id, cx, grant)
    }

    fn mounted_jobs_terminal_is_empty(instance_id: u32) -> bool {
        !PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) && semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::terminal_is_empty(instance_id)
    }

    fn mounted_job_prepare_snapshot_read(operation: AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &semio_plugin::WindowConfigOwnerRegistry, view: Option<&semio_plugin::ViewModel>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::prepare_snapshot_read(operation, snapshot, windows, view, grant)
    }

    /// 🎞️ `"artifact:out"` reproduces the trait's default whole-document pack (overriding
    /// `export_media` shadows the trait's provided body for every port on this app, not just the new
    /// one). `"results:out"` runs every load case/combination's analysis fresh and returns them as plain
    /// JSON text in a `Structured` payload. A document with no load cases, or a solve failure, is
    /// reported as `MediaError::Payload` rather than an empty/panicking export.
    fn export_media(port: &str, doc: &ArtifactView<'_, Fem3dSnapshot>) -> Result<Media, MediaError> {
        match port {
            "artifact:out" => {
                let media_type = fem3d_io().artifact_media_type;
                let bytes = <Fem3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(doc.snapshot);
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            "results:out" => {
                if doc.snapshot.load_cases.is_empty() {
                    return Err(MediaError::Payload("results:out".into(), "no load cases defined".into()));
                }
                let results = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve_all(doc.snapshot).map_err(|error| MediaError::Payload("results:out".into(), error.to_string()))?;
                let json = fem3d_results_map_json(&results).to_string();
                Ok(Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Structured { schema: "computation.fem3d".into(), json } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🎞️ `"artifact:in"` swaps the whole live document via `reset_document_effect` (a
    /// `Effect::LoadDocument`, the sanctioned non-history whole-doc-replace path — see
    /// `reset_document_effect`'s own doc comment).
    /// `"geometry:in"` decodes a minimal, app-owned `{"outline": [[f64;2]...], "holes": [[[f64;2]...]...],
    /// "baseZ"?: f64, "height"?: f64, "layers"?: usize}` extruded-footprint contract into a new
    /// `FemSolid`, defaulted to the document's first existing material if any, else an `"unassigned"`
    /// placeholder id — the solid simply won't solve until a real material is assigned.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, Fem3dSnapshot>) -> Result<Emit<Fem3dMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "artifact:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
                };
                let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let snapshot = <Fem3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                Ok(Emit { effects: vec![reset_document_effect(&snapshot)], ..Default::default() })
            }
            "geometry:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "geometry:in only accepts a Structured JSON payload".into()));
                };
                let value = semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let outline: Vec<[f64; 2]> = semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&value.get("outline").cloned().unwrap_or(Value::Null))).map_err(|error| MediaError::Payload(port.to_string(), format!("outline: {error}")))?;
                let holes: Vec<Vec<[f64; 2]>> = match value.get("holes").cloned() {
                    Some(holes_value) => semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&holes_value)).map_err(|error| MediaError::Payload(port.to_string(), format!("holes: {error}")))?,
                    None => Vec::new(),
                };
                let base_z = value.get("baseZ").and_then(Value::as_f64).unwrap_or(0.0);
                let height = value.get("height").and_then(Value::as_f64).unwrap_or(1.0);
                let layers = value.get("layers").and_then(Value::as_u64).map_or(1, |v| v as usize);
                let axis = value.get("axis").and_then(Value::as_str).and_then(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis::from_key).unwrap_or_default();
                let material_id = doc.snapshot.materials.iter().next().map_or_else(|| "unassigned".to_owned(), |material| material.id.as_str().to_owned());
                let id = doc.operation().and_then(|operation| operation.entity_id("sol", "solids")).map_err(|fault| MediaError::Payload(port.into(), format!("{fault:?}")))?;
                let solid = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid { id, name: "Imported Geometry".into(), outline, holes, base_z, height, layers, mesh_size: Some(0.5), material_id, axis };
                Ok(Emit::mutations(vec![Fem3dMutation::CreateSolid(semio_s_artifact_fem_3d_mesh_solids::standards::v1::subsets::any::schema::mutations::create_solid::CreateSolid { solid, index: None })]))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🧮️ No sticky `ActionArgDef` defaults are mirrored here (all of `addSolid`'s
    /// `baseZ`/`layers`/`meshSize` defaults are baked directly into its handler, not user-configurable
    /// settings).
    fn config_spec() -> ConfigSpec {
        ConfigSpec::default()
    }

    fn command_id(command: &Fem3dCommand) -> &'static str {
        command.command_id()
    }

    fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
        if !matches!(event, semio_plugin::HostEvent::UtilityChanged { from: Some(from), to, .. }
            if from == draw_solid::UTILITY && to.as_deref() != Some(draw_solid::UTILITY)) { return None; }
        let bytes = event.window_id()?.len();
        let header = size_of::<Fem3dCommand>();
        Some(semio_framework_value::RetirementDemand { copy_bytes: header * 2 + bytes, capacity_bytes: header + bytes, depth: 1, ..Default::default() })
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<Fem3dCommand> {
        Self::host_event_demands(event)?;
        Some(Fem3dCommand::CancelSolidDraft(draw_solid_command::CancelSolidDraft { pane: event.window_id().map(str::to_owned) }))
    }

    /// 🎯️ Maps host action id + staged args onto `Fem3dCommand` — the React/wgpu shells still speak the
    /// stringly `{action, args}` wire (`ShellHost`'s action pane and its example switcher both do), and
    /// the trait's default rejects every app action outright, so without this bridge none of fem3d's
    /// eighteen declared actions can reach `dispatch`. Every key here is the `ActionArgDef.id` declared
    /// for that action in `🔖️Manifest` below; `setCamera` carries the host's whole orbit record.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let lookup = |key: &str| args.and_then(|value| value.get(key).or_else(|| value.get(&key.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['_', c.to_ascii_lowercase()] } else { vec![c] }).collect::<String>())));
        let text = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let number = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_f64);
        let flag = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_bool);
        let list = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_array).map(|items| items.iter().filter_map(semio_framework_value::DslValue::as_str).map(str::to_string).collect::<Vec<_>>());
        let scalar_text = |key: &str| {
            lookup(key).and_then(|value| match value {
                semio_framework_value::DslValue::String(text) => Some(text.clone()),
                semio_framework_value::DslValue::Bool(flag) => Some(flag.to_string()),
                other => other.as_f64().map(|number| number.to_string()),
            })
        };
        let count = |key: &str| -> Result<Option<u32>, Fault> {
            lookup(key).map(|value| {
                value.as_f64().and_then(semio_s_fem_app_surface::mesh_panel_spec::exact_u32).ok_or_else(|| {
                    if key == "face" {
                        Fault::from("fem3d.face-load.face-invalid")
                    } else {
                        Fault::from("fem3d.settings.count-invalid").with_param("field", key)
                    }
                })
            }).transpose()
        };
        let patch = |key: &str| (text("id").unwrap_or_default(), text("field").unwrap_or_default(), scalar_text(key).unwrap_or_default());
        match action {
            "setMeshSettings" => Ok(Fem3dCommand::SetMeshSettings(set_mesh_settings::SetMeshSettings { order: text("order").filter(|value| !value.is_empty()), size: number("size"), clear_size: flag("clearSize"), min_size: number("minSize"), max_size: number("maxSize"), growth_rate: number("growthRate"), min_angle: number("minAngle"), max_elements: count("maxElements")?, smoothing_iterations: count("smoothingIterations")?, singularity_mode: text("singularityMode").filter(|value| !value.is_empty()), corner_angle: number("cornerAngle"), size_ratio: number("sizeRatio"), singularity_radius: number("singularityRadius"), clear_singularity_radius: flag("clearSingularityRadius"), point_loads: flag("pointLoads"), point_supports: flag("pointSupports"), adaptive_enabled: flag("adaptiveEnabled"), target_error: number("targetError"), adaptive_iterations: count("adaptiveIterations")?, singular_reach: number("singularReach"), pass_growth: number("passGrowth"), field: text("field").filter(|value| !value.is_empty()), value: scalar_text("value"), window_id: text("windowId") })),
            "addMeshSize" => Ok(Fem3dCommand::AddMeshSize(add_mesh_size::AddMeshSize { id: text("id").filter(|value| !value.is_empty()), target_kind: text("targetKind").unwrap_or_default(), target_id: text("targetId").filter(|value| !value.is_empty()), value: text("value").filter(|value| !value.is_empty()), x: number("x"), y: number("y"), z: number("z"), size: number("size").unwrap_or_default(), radius: number("radius") })),
            "patchMeshSize" => Ok(Fem3dCommand::PatchMeshSize(patch_mesh_size::PatchMeshSize { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "removeMeshSize" => Ok(Fem3dCommand::RemoveMeshSize(remove_mesh_size::RemoveMeshSize { id: text("id").unwrap_or_default() })),
            "addFaceLoad" => Ok(Fem3dCommand::AddFaceLoad(add_face_load::AddFaceLoad { solid_id: text("solidId").unwrap_or_default(), face: count("face")?.ok_or_else(|| Fault::from("fem3d.face-load.face-invalid"))?, fx: number("fx").unwrap_or_default(), fy: number("fy").unwrap_or_default(), fz: number("fz").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addPointLoad" => Ok(Fem3dCommand::AddPointLoad(add_point_load::AddPointLoad { solid_id: text("solidId").unwrap_or_default(), x: number("x").unwrap_or_default(), y: number("y").unwrap_or_default(), z: number("z").unwrap_or_default(), fx: number("fx").unwrap_or_default(), fy: number("fy").unwrap_or_default(), fz: number("fz").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addThermalLoad" => Ok(Fem3dCommand::AddThermalLoad(add_thermal_load::AddThermalLoad { solid_id: text("solidId").filter(|value| !value.is_empty()), element_id: text("elementId").filter(|value| !value.is_empty()), delta_t: number("deltaT").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addPrescribedDisplacement" => Ok(Fem3dCommand::AddPrescribedDisplacement(add_prescribed_displacement::AddPrescribedDisplacement { node_id: text("nodeId").unwrap_or_default(), dof: fem3d_dof(text("dof").as_deref()).unwrap_or(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Tz), value: number("value").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "requestFaceLoad" => Ok(Fem3dCommand::RequestFaceLoad(request_face_load::RequestFaceLoad { solid_id: text("solidId").unwrap_or_default(), face: count("face")?.ok_or_else(|| Fault::from("fem3d.face-load.face-invalid"))?, case_id: text("caseId").unwrap_or_default() })),
            "requestNodalLoad" => Ok(Fem3dCommand::RequestNodalLoad(request_nodal_load::RequestNodalLoad { node_id: text("nodeId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestMemberUdl" => Ok(Fem3dCommand::RequestMemberUdl(request_member_udl::RequestMemberUdl { element_id: text("elementId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestPointLoad" => Ok(Fem3dCommand::RequestPointLoad(request_point_load::RequestPointLoad { solid_id: text("solidId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestThermalLoad" => Ok(Fem3dCommand::RequestThermalLoad(request_thermal_load::RequestThermalLoad { solid_id: text("solidId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestMemberThermalLoad" => Ok(Fem3dCommand::RequestMemberThermalLoad(request_member_thermal_load::RequestMemberThermalLoad { element_id: text("elementId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestPrescribedDisplacement" => Ok(Fem3dCommand::RequestPrescribedDisplacement(request_prescribed_displacement::RequestPrescribedDisplacement { node_id: text("nodeId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "requestNodeSupport" => Ok(Fem3dCommand::RequestNodeSupport(request_node_support::RequestNodeSupport { node_id: text("nodeId").unwrap_or_default() })),
            "requestAreaLoad" => Ok(Fem3dCommand::RequestAreaLoad(request_area_load::RequestAreaLoad { solid_id: text("solidId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "addFaceSupport" => Ok(Fem3dCommand::AddFaceSupport(add_face_support::AddFaceSupport { solid_id: text("solidId").unwrap_or_default(), face: count("face")?.ok_or_else(|| Fault::from("fem3d.face-load.face-invalid"))?, fixed: fem3d_dofs(text("fixed").as_deref().or(Some("tx,ty,tz"))), spring_tx: number("springTx"), spring_ty: number("springTy"), spring_tz: number("springTz") })),
            "resetWindowSettings" => Ok(Fem3dCommand::ResetWindowSettings(reset_window_settings::ResetWindowSettings { window_id: text("windowId").filter(|value| !value.is_empty()) })),
            "requestFaceSupport" => Ok(Fem3dCommand::RequestFaceSupport(request_face_support::RequestFaceSupport { solid_id: text("solidId").unwrap_or_default(), face: count("face")?.ok_or_else(|| Fault::from("fem3d.face-load.face-invalid"))? })),
            "worldPointerDown" => Ok(Fem3dCommand::DrawSolidPoint(draw_solid_command::DrawSolidPoint {
                position: lookup("position").and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).ok_or_else(|| Fault::from("fem3d.draw-solid.point"))?,
            })),
            "worldPointerCancel" => Ok(Fem3dCommand::CancelSolidDraft(draw_solid_command::CancelSolidDraft { pane: text("pane").filter(|pane| !pane.is_empty()) })),
            "finishSolidRing" => Ok(Fem3dCommand::FinishSolidRing(draw_solid_command::FinishSolidRing { pane: text("pane") })),
            "finishDrawnSolid" => Ok(Fem3dCommand::FinishDrawnSolid(draw_solid_command::FinishDrawnSolid { pane: text("pane") })),
            "setSolidDraftPlane" => Ok(Fem3dCommand::SetSolidDraftPlane(draw_solid_command::SetSolidDraftPlane { field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default(), pane: text("pane") })),
            "addNode" => Ok(Fem3dCommand::AddNode(add_node::AddNode { x: number("x").unwrap_or_default(), y: number("y").unwrap_or_default(), z: number("z").unwrap_or_default() })),
            "addBar" => {
                Ok(Fem3dCommand::AddBar(add_bar::AddBar { start: text("start").unwrap_or_default(), end: text("end").unwrap_or_default(), material_id: text("materialId").unwrap_or_default(), section_id: text("sectionId").unwrap_or_default() }))
            }
            "addFrame" => Ok(Fem3dCommand::AddFrame(add_frame::AddFrame {
                start: text("start").unwrap_or_default(),
                end: text("end").unwrap_or_default(),
                material_id: text("materialId").unwrap_or_default(),
                section_id: text("sectionId").unwrap_or_default(),
                roll: number("roll").unwrap_or_default(),
            })),
            "addMaterial" => Ok(Fem3dCommand::AddMaterial(add_material::AddMaterial { name: text("name").unwrap_or_default(), e: number("e").unwrap_or(2.1e11), g: number("g").unwrap_or(8.1e10), nu: number("nu"), rho: number("rho"), alpha: number("alpha") })),
            "addSection" => Ok(Fem3dCommand::AddSection(add_section::AddSection {
                name: text("name").unwrap_or_default(),
                area: number("area").unwrap_or_default(),
                iy: number("iy").unwrap_or_default(),
                iz: number("iz").unwrap_or_default(),
                j: number("j").unwrap_or_default(),
            })),
            "addSupport" => Ok(Fem3dCommand::AddSupport(add_support::AddSupport { node_id: text("nodeId").unwrap_or_default(), fixed: fem3d_dofs(text("fixed").as_deref()), spring_tx: number("springTx"), spring_ty: number("springTy"), spring_tz: number("springTz"), spring_rx: number("springRx"), spring_ry: number("springRy"), spring_rz: number("springRz") })),
            "addNodalLoad" => Ok(Fem3dCommand::AddNodalLoad(add_nodal_load::AddNodalLoad {
                node_id: text("nodeId").unwrap_or_default(),
                dof: fem3d_dof(text("dof").as_deref()).unwrap_or(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Tz),
                value: number("value").unwrap_or_default(),
                case_id: text("caseId").filter(|id| !id.is_empty()),
            })),
            "addMemberUdl" => Ok(Fem3dCommand::AddMemberUdl(add_member_udl::AddMemberUdl {
                element_id: text("elementId").unwrap_or_default(),
                wx: number("wx").unwrap_or_default(),
                wy: number("wy").unwrap_or_default(),
                wz: number("wz").unwrap_or_default(),
                case_id: text("caseId").filter(|id| !id.is_empty()),
            })),
            "addAreaLoad" => Ok(Fem3dCommand::AddAreaLoad(add_area_load::AddAreaLoad { solid_id: text("solidId").unwrap_or_default(), pressure: number("pressure").unwrap_or_default(), case_id: text("caseId").filter(|id| !id.is_empty()) })),
            "addSolid" => Ok(Fem3dCommand::AddSolid(add_solid::AddSolid {
                name: text("name"),
                outline: lookup("outline").cloned().map(semio_framework_value::FromValue::from_value).transpose().map_err(|_| Fault::from("fem3d.solid.outline"))?,
                holes: lookup("holes").cloned().map(semio_framework_value::FromValue::from_value).transpose().map_err(|_| Fault::from("fem3d.solid.holes"))?,
                x: number("x").unwrap_or_default(),
                y: number("y").unwrap_or_default(),
                width: number("width").unwrap_or_default(),
                depth: number("depth").unwrap_or_default(),
                height: number("height").unwrap_or_default(),
                material_id: text("materialId").unwrap_or_default(),
                base_z: number("baseZ"),
                layers: lookup("layers").map(|value| {
                    value.as_f64()
                        .and_then(semio_s_fem_app_surface::mesh_panel_spec::exact_u32)
                        .filter(|layers| *layers > 0)
                        .ok_or_else(|| Fault::from("fem3d.solid.geometry"))
                }).transpose()?,
                mesh_size: number("meshSize"),
                axis: text("axis").and_then(|value| semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis::from_key(&value)),
            })),
            "addLoadCase" => Ok(Fem3dCommand::AddLoadCase(add_load_case::AddLoadCase { name: text("name").unwrap_or_default(), self_weight: flag("selfWeight").unwrap_or(false) })),
            "addCombination" => Ok(Fem3dCommand::AddCombination(add_combination::AddCombination { name: text("name").unwrap_or_default(), terms: text("terms").unwrap_or_else(|| "[]".into()) })),
            "setSelfWeight" => Ok(Fem3dCommand::SetSelfWeight(set_self_weight::SetSelfWeight { case_id: text("caseId").unwrap_or_default(), enabled: flag("enabled").unwrap_or(false) })),
            "setAnalysisSettings" => Ok(Fem3dCommand::SetAnalysisSettings(set_analysis_settings::SetAnalysisSettings {
                modal_count: count("modalCount")?,
                buckling_count: count("bucklingCount")?,
                deformation_scale: number("deformationScale"),
                solver: text("solver"),
                tolerance: number("tolerance"),
                max_iterations: count("maxIterations")?,
                preconditioner: text("preconditioner"),
                residual_limit: number("residualLimit"),
                eigen_tolerance: number("eigenTolerance"),
                eigen_max_iterations: count("eigenMaxIterations")?,
                field: text("field"),
                value: scalar_text("value"),
                window_id: text("windowId"),
            })),
            "removeSelection" => Ok(Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: list("ids").unwrap_or_default() })),
            "setActiveExample" => Ok(Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text("exampleId").or_else(|| text("id")).unwrap_or_default() })),
            "setCamera" => {
                let camera = args.and_then(|value| value.get("camera")).cloned().ok_or_else(|| Fault::from("fem3d.camera.orbit-required"))?;
                let camera: semio_os_kernel::Viewport3dOrbit = semio_framework_value::FromValue::from_value(camera).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem3d.camera.orbit-invalid"), error.to_string()).with_param("reason", error.to_string()))?;
                Ok(Fem3dCommand::SetCamera(set_camera::SetCamera { camera }))
            }
            "setResultDisplay" => Ok(Fem3dCommand::SetResultDisplay(set_result_display::SetResultDisplay {
                source_id: text("sourceId").filter(|id| !id.is_empty()),
                mode: text("mode").unwrap_or_else(|| "static".into()),
                mode_index: number("modeIndex").map(semio_s_fem_app_surface::mode_index_of_number).unwrap_or_default(),
                contour_scalar: text("contourScalar"),
                field: text("field"),
                value: scalar_text("value"),
                window_id: text("windowId"),
            })),
            "patchNode" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchNode(patch_node::PatchNode { id, field, value }))
            }
            "patchElement" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchElement(patch_element::PatchElement { id, field, value }))
            }
            "patchMaterial" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchMaterial(patch_material::PatchMaterial { id, field, value }))
            }
            "patchSection" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchSection(patch_section::PatchSection { id, field, value }))
            }
            "patchSupport" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchSupport(patch_support::PatchSupport { id, field, value }))
            }
            "patchSolid" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchSolid(patch_solid::PatchSolid { id, field, value }))
            }
            "patchLoad" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchLoad(patch_load::PatchLoad { id, field, value }))
            }
            "patchLoadCase" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchLoadCase(patch_load_case::PatchLoadCase { id, field, value }))
            }
            "patchCombination" => {
                let (id, field, value) = patch("value");
                Ok(Fem3dCommand::PatchCombination(patch_combination::PatchCombination { id, field, value }))
            }
            "setResultAnimation" => Ok(Fem3dCommand::SetResultAnimation(set_result_animation::SetResultAnimation { phase: number("phase"), playing: flag("playing"), reverse: flag("reverse"), speed: number("speed"), loop_mode: text("loopMode"), waveform: text("waveform"), field: text("field"), value: scalar_text("value"), window_id: text("windowId") })),
            "resultAnimationTick" => Ok(Fem3dCommand::ResultAnimationTick(result_animation_tick::ResultAnimationTick { window_id: text("windowId").unwrap_or_default() })),
            "focusEntity" => Ok(Fem3dCommand::FocusEntity(focus_entity::FocusEntity { id: text("id").unwrap_or_default() })),
            "translateSelection" => Ok(Fem3dCommand::TranslateSelection(translate_selection::TranslateSelection {
                ids: list("ids").unwrap_or_default(),
                dx: number("dx").unwrap_or_default(),
                dy: number("dy").unwrap_or_default(),
                dz: number("dz").unwrap_or_default(),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "rotateSelection" => Ok(Fem3dCommand::RotateSelection(rotate_selection::RotateSelection {
                ids: list("ids").unwrap_or_default(),
                ax: number("ax").unwrap_or_default(),
                ay: number("ay").unwrap_or_default(),
                az: number("az").unwrap_or(1.0),
                angle: number("angle").unwrap_or_default(),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "scaleSelection" => Ok(Fem3dCommand::ScaleSelection(scale_selection::ScaleSelection {
                ids: list("ids").unwrap_or_default(),
                sx: number("sx").unwrap_or(1.0),
                sy: number("sy").unwrap_or(1.0),
                sz: number("sz").unwrap_or(1.0),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "setTransformGumballFlag" => Ok(Fem3dCommand::SetTransformGumballFlag(set_transform_gumball_flag::SetTransformGumballFlag { flag: text("flag").unwrap_or_default(), pressed: flag("pressed") })),
            other => Err(Fault::from(format!("action '{other}' is not a declared fem3d action — every app action is dispatched through the typed command channel (see `dispatch_typed_command`)"))),
        }
    }

    fn handle(
        command: &Fem3dCommand,
        doc: &ArtifactView<'_, Fem3dSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Fem3dMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        fem3d_route(command, doc, cfg, || interaction.selection(FEM3D_INTERACTION_DOMAIN).ids.clone(), view_state)
    }

    fn pending_effects(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view: Option<&ViewModel>) -> Vec<semio_framework::kernel::Effect> {
        semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::reconcile(doc)
    }
    /// 🕹️ Interaction-less twin of [`Self::render_with_request_context`] — an empty `"fem3d"` domain,
    /// so nothing paints selected and the inspector shows the document summary.
    fn render(body_key: &str, doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, None, cfg, view_state, Fem3dInteractionSnapshot::default(), None, None)
    }

    /// 🕹️ Reads the framework-owned `"fem3d"` selection/hover once per render and threads it through
    /// every body — the windows paint it, the artifact tree marks it, the inspector edits it — plus the
    /// open gumball gestures' preview from the FEM gumball transient.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Fem3dSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let clock_window = if body_key == results_panel::BODY_KEY {
            doc.linked_window_transient().or_else(|| transient.window.filter(|window| Some(window.window_id()) == results_window_instance_id(view_state)))
        } else {
            transient.window
        };
        let clock = clock_window.and_then(|window| window.get::<window_results::transient::Fem3dResultsWindowTransientOwner>()).and_then(|window| window.clock);
        let draft = transient.window::<draw_solid::transient::DraftOwner>();
        let interaction = Fem3dInteractionSnapshot::from_interaction(interaction);
        let tree = match doc.render_operation_ref().filter(|_| matches!(body_key, window_model::FEM3D_BODY_MODEL | window_results::FEM3D_BODY_RESULTS)) {
            Some(operation) => PARKED_PREVIEWS.with_borrow_mut(|parked| {
                let build = || transient.snapshot.preview::<Fem3dSnapshot, semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue, Fem3dMutation>(doc.snapshot, Fem3dSnapshot::to_reference, |value| Fem3dSnapshot::from_reference(value).ok());
                parked.paint(operation.app_instance_id, transient.snapshot.preview_key(&operation.canonical_base_revision), build, |preview| Self::render_body(body_key, doc, preview, cfg, view_state, interaction, clock, draft), cx)
            }),
            None => Self::render_body(body_key, doc, None, cfg, view_state, interaction, clock, draft),
        };
        tree.map(Some).map_err(Into::into)
        }

    /// 🎛️ The model window's utility options — the transform gumball's handle flags, read from the
    /// captured model-window config (defaults when another pane is focused).
    fn window_measures(_doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = fem3d_labels(view_state);
        let gumball = window_model::config::captured(cfg).map(|window| window.gumball).unwrap_or_default();
        HashMap::from([(window_model::FEM3D_WINDOW_MODEL.into(), crate::editor::fem3d::window_measures::fem3d_window_measures(&gumball, labels))])
    }
}

impl Fem3dPlayApp {
    /// 🔢️ The deterministic cost counters of preview retirement on this thread: the funded steps run so far, and how many host maintenance or close turns drove them, the rest ran inside render turns.
    #[doc(hidden)]
    pub fn parked_preview_counts() -> (usize, usize) {
        PARKED_PREVIEWS.with_borrow(|parked| (parked.steps(), parked.turns()))
    }

    /// 🖼️ Body-key routing table shared by both render entry points: two World3d windows and the
    /// three dock panels. While a gumball gesture is open both world windows paint its `preview` (the committed
    /// document with the open transaction applied, never history): the model window from its own meshes rather than
    /// the committed revision's live visual pages, the results window re-solved uncached; the panels keep the
    /// committed document.
    pub(super) fn render_body(
        body_key: &str,
        doc: &ArtifactView<'_, Fem3dSnapshot>,
        preview: Option<&Fem3dSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &ViewModel,
        interaction: Fem3dInteractionSnapshot,
        clock: Option<semio_s_artifact_fem_2d_results_state::transient::FemPlaybackClock>,
        draft: Option<&draw_solid::transient::DraftWindow>,
    ) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = fem3d_labels(view_state);
        match body_key {
            window_model::FEM3D_BODY_MODEL => {
                let window = window_model::config::current(cfg);
                let active_utility = semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_active_utility(view_state);
                let resources = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
                if active_utility == draw_solid::UTILITY {
                    match preview {
                        Some(preview) => {
                            let scene = window_model::scene_with_progress(preview, &window, &interaction, active_utility, None, view_state.locale)?;
                            draw_solid::render::render(scene, draft, view_state.window_id.as_deref(), view_state.locale, resources.as_ref())
                        }
                        None => semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::with_live_visual(doc.render_operation(), |visual| {
                            let scene = window_model::scene_with_progress(doc.snapshot, &window, &interaction, active_utility, visual, view_state.locale)?;
                            draw_solid::render::render(scene, draft, view_state.window_id.as_deref(), view_state.locale, resources.as_ref())
                        }),
                    }
                } else {
                    match preview {
                        Some(preview) => window_model::render_with_progress(preview, &window, &interaction, active_utility, None, view_state.locale, resources.as_ref()),
                        None => semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::with_live_visual(doc.render_operation(), |visual| window_model::render_with_progress(doc.snapshot, &window, &interaction, active_utility, visual, view_state.locale, resources.as_ref())),
                    }
                }
            }
            window_results::FEM3D_BODY_RESULTS => {
                let window = window_results::config::current(cfg);
                let animation = window_results::config::effective(&window, clock.as_ref());
                let resources = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
                match preview {
                    Some(preview) => window_results::render_pending(preview, &window, &interaction, doc.render_operation(), cfg.window.map(|window| window.authority()), &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, labels, view_state.locale, resources.as_ref()),
                    None => window_results::render(doc.snapshot, &window, &animation, &interaction, doc.render_operation(), cfg.window.map(|window| window.authority()), &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, labels, view_state.locale, resources.as_ref()),
                }
            }
            artifact_panel::BODY_KEY => artifact_panel::render(doc.snapshot, &interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::BODY_KEY)),
            inspection_panel::BODY_KEY => inspection_panel::render(doc.snapshot, &interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BODY_KEY)),
            results_panel::BODY_KEY => {
                let window_id = results_window_instance_id(view_state).unwrap_or_default();
                let window = doc.linked_window_config().or(cfg.window)
                    .filter(|window| window.window_id() == window_id)
                    .and_then(|window| window.get::<window_results::config::Fem3dResultsWindowConfigOwner>());
                results_panel::render(doc.snapshot, window, clock.as_ref(), window_id, labels, &semio_plugin::TreeWindows::for_body(view_state, results_panel::BODY_KEY))
            }
            _ => built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "fem3d unknown-body label admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Fem3dPlayApp
