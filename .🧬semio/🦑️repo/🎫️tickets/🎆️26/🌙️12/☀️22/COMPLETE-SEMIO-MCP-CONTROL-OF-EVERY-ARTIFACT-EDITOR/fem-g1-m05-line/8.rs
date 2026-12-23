//! 🎛️ Play app editor: the fem2d play app and its `ArtifactEditor` implementation. See [`super`].

use super::*;
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture as polygon_gesture;
use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::FEM2D_PLAY_CONTROLLER_ID;

//#region 🔖️Fem2dPlayApp
/// 🪟️ FEM application commands and rendering use the concrete Model and Results window owners.
#[derive(Default)]
pub struct Fem2dPlayApp;

thread_local! {
    /// 🅿️ Gumball preview owners whose retirement the mounted maintenance and close turns finish, because it waits on owners that only advance between turns.
    static PARKED_PREVIEWS: std::cell::RefCell<semio_s_fem_app_surface::ParkedPreviews<Fem2dSnapshot>> = const { std::cell::RefCell::new(semio_s_fem_app_surface::ParkedPreviews::new()) };
}

/// 🫧️ The one transient mutation replaces the whole gumball transient, so its admitted payload moves into the new transient.
fn fem2d_transient_footprint(_: &<Fem2dPlayApp as ArtifactEditor>::TransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<<Fem2dPlayApp as ArtifactEditor>::TransientMutation>()))
}

fn fem2d_transient_transfer(mutation: <Fem2dPlayApp as ArtifactEditor>::TransientMutation) -> <Fem2dPlayApp as ArtifactEditor>::Transient {
    let semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation::Snapshot { transient } = mutation;
    transient
}

/// 📣️ The EN/DE notices of every refusal the FEM 2D editor raises: the gumball and canvas table it shares with FEM 3D, the `patch*`, `focusEntity`, `setCamera` and results refusals, then the `addCombination` terms and `addRegion` refusals.
fn fem2d_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let notice = LocalizedLabel::native;
        let mut table = crate::editor::fem2d::commands::gumball::fem_fault_notices().to_vec();
        table.extend(crate::editor::fem2d::commands::gumball::fem_editor_fault_notices("fem2d", &[("node", "node", "Knoten"), ("element", "element", "Element"), ("material", "material", "Material"), ("section", "section", "Querschnitt"), ("support", "support", "Lager"), ("region", "region", "Bereich"), ("load", "load", "Last"), ("load-case", "load case", "Lastfall"), ("combination", "combination", "Kombination")]));
        table.extend([
            ("fem2d.boundary.stale", notice("The document changed before the boundary edit completed. Try again.", "Das Dokument wurde vor Abschluss der Umrissbearbeitung geändert. Versuche es erneut.")),
            ("fem2d.boundary.capacity", notice("Too many boundary gestures are still being released. Try again shortly.", "Zu viele Umrissbearbeitungen werden noch freigegeben. Versuche es gleich erneut.")),
            ("fem2d.draw-region.capacity", notice("Too many region drafts are still being released. Try again shortly.", "Zu viele Bereichsentwürfe werden noch freigegeben. Versuche es gleich erneut.")),
            ("fem2d.combination.terms-unreadable", notice("The terms '{terms}' could not be read. Write load case ids with factors, for example dead:1.35, live:1.5 or dead=1.35, live=1.5 or 1.35 dead + 1.5 live or JSON [[\"dead\", 1.35], [\"live\", 1.5]].", "Die Terme '{terms}' konnten nicht gelesen werden. Gib Lastfall-Kennungen mit Faktoren an, zum Beispiel dead:1.35, live:1.5 oder dead=1.35, live=1.5 oder 1.35 dead + 1.5 live oder JSON [[\"dead\", 1.35], [\"live\", 1.5]].")),
            ("fem2d.combination.terms-empty", notice("A combination needs at least one term, for example dead:1.35.", "Eine Kombination braucht mindestens einen Term, zum Beispiel dead:1.35.")),
            ("fem2d.combination.terms-case-unknown", notice("'{case}' is not a load case of this document.", "'{case}' ist kein Lastfall dieses Dokuments.")),
            ("fem2d.combination.terms-case-repeated", notice("The load case '{case}' appears more than once.", "Der Lastfall '{case}' kommt mehrfach vor.")),
            ("fem2d.combination.terms-factor-invalid", notice("The factor of '{case}' is not a finite number.", "Der Faktor von '{case}' ist keine endliche Zahl.")),
            ("fem2d.region.material-unknown", notice("'{material}' is not a material of this document. Add a material first or use the id of an existing one.", "'{material}' ist kein Material dieses Dokuments. Füge zuerst ein Material hinzu oder nutze die Kennung eines vorhandenen.")),
            ("fem2d.region.extent", notice("A region needs a positive width and height.", "Ein Bereich braucht positive Breite und Höhe.")),
            ("fem2d.region.mesh-size-capacity", notice("A mesh size of {size} is too fine for this region: a session meshes at most 80 points and 40 triangles per region. Use {smallest} or larger.", "Eine Netzweite von {size} ist für diesen Bereich zu fein: Eine Sitzung vernetzt höchstens 80 Punkte und 40 Dreiecke je Bereich. Nutze {smallest} oder größer.")),
            ("fem2d.interaction.identity", notice("The selection no longer matches the document. Select again.", "Die Auswahl passt nicht mehr zum Dokument. Wähle erneut.")),
            ("fem2d.remove-selection.combination-cycle", notice("Nothing was removed: a combination would refer to itself.", "Nichts wurde entfernt: Eine Kombination würde auf sich selbst verweisen.")),
            ("fem2d.self-weight.case-unknown", notice("'{case}' is not a load case of this document.", "'{case}' ist kein Lastfall dieses Dokuments.")),
            ("fem2d.analysis.nothing", notice("Give at least one analysis setting to change: modal count, buckling count or deformation scale.", "Gib mindestens eine zu ändernde Analyseeinstellung an: Anzahl Moden, Anzahl Beulmoden oder Verformungsmaßstab.")),
            ("fem2d.results.contour-unknown", notice("This contour quantity does not exist.", "Diese Konturgröße gibt es nicht.")),
            ("fem2d.analysis.value", notice("'{value}' is not a number.", "'{value}' ist keine Zahl.")),
            ("fem2d.settings.count-invalid", notice("'{field}' must be an unsigned 32-bit whole number.", "'{field}' muss eine vorzeichenlose 32-Bit-Ganzzahl sein.")),
            ("fem2d.analysis.field", notice("'{field}' is not an analysis setting.", "'{field}' ist keine Analyseeinstellung.")),
            ("fem2d.remove-selection.material-referenced", notice("Nothing was removed: the material '{id}' is still used by {referrers}. Remove or change those first.", "Nichts wurde entfernt: Das Material '{id}' wird noch von {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem2d.remove-selection.section-referenced", notice("Nothing was removed: the section '{id}' is still used by {referrers}. Remove or change those first.", "Nichts wurde entfernt: Der Querschnitt '{id}' wird noch von {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem2d.remove-selection.load-case-referenced", notice("Nothing was removed: the load case '{id}' is still used by the combinations {referrers}. Remove or change those first.", "Nichts wurde entfernt: Der Lastfall '{id}' wird noch von den Kombinationen {referrers} verwendet. Entferne oder ändere diese zuerst.")),
            ("fem2d.remove-selection.empty", notice("Nothing is selected to remove. Select something in the model first.", "Es ist nichts zum Entfernen ausgewählt. Wähle zuerst etwas im Modell aus.")),
            ("fem2d.camera.invalid", notice("This camera is not valid.", "Diese Kamera ist nicht gültig.")),
            ("fem2d.edge-load.edge-invalid", notice("An edge is a whole number counted from 0.", "Eine Kante ist eine ganze Zahl ab 0.")),
            ("fem2d.edge-load.edge-unknown", notice("Region '{region}' has {count} edges, so it has no edge {edge}.", "Der Bereich '{region}' hat {count} Kanten, also keine Kante {edge}.")),
            ("fem2d.load.invalid", notice("This load is not valid: {reason}.", "Diese Last ist nicht gültig: {reason}.")),
            ("fem2d.support.invalid", notice("This support is not valid: {reason}.", "Dieses Lager ist nicht gültig: {reason}.")),
            ("fem2d.point-load.outside", notice("The point ({x}, {y}) lies outside region '{region}'.", "Der Punkt ({x}, {y}) liegt außerhalb des Bereichs '{region}'.")),
            ("fem2d.prescribed.unrestrained", notice("No support of node '{node}' restrains {dof}. Add the support first.", "Kein Lager am Knoten '{node}' hält {dof} fest. Füge zuerst das Lager hinzu.")),
            ("fem2d.thermal.target", notice("A temperature change needs exactly one region or one element.", "Eine Temperaturänderung braucht genau einen Bereich oder ein Element.")),
            ("fem2d.thermal.alpha-zero", notice("The material '{material}' has no thermal expansion coefficient. Set it first.", "Das Material '{material}' hat keinen Wärmeausdehnungskoeffizienten. Lege ihn zuerst fest.")),
        ]);
        table.extend(semio_s_fem_app_surface::window_reset_fault_notices());
        table
    });
    &NOTICES
}

impl ArtifactEditor for Fem2dPlayApp {
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        use semio_s_artifact_fem_2d_editor_session::editor::fem2d::session;
        if request.tool_id != session::FEM2D_ANALYSIS_TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run { return Ok(None); }
        Ok(Some(Box::new(session::Fem2dAnalysisToolJob::new(request.identity, request.port))))
    }

    fn admit_tool_run_shared_work(request: semio_plugin::ToolRunSharedWorkAdmission<'_, EditorApp<Self>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_fem_2d_editor_session::editor::fem2d::session;
        if request.tool_id != session::FEM2D_ANALYSIS_TOOL_ID { return Ok(true); }
        let window = request.window.ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM analysis requires its exact Results window"))?;
        if window.get::<semio_s_artifact_fem_2d_results_state::config::Fem2dResultsWindowConfigOwner>().is_none() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM analysis requires a Results window").into()); }
        session::admit_tool_run_subscription(request.identity, window.authority, request.port, cx)
    }

    fn release_tool_run_shared_work(request: semio_plugin::ToolRunSharedWorkRelease<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_fem_2d_editor_session::editor::fem2d::session;
        if request.tool_id != session::FEM2D_ANALYSIS_TOOL_ID { return Ok(true); }
        session::release_tool_run_subscription(request.identity, cx)
    }

    fn tool_run_shared_work_release_demand(request: semio_plugin::ToolRunSharedWorkRelease<'_>, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_s_artifact_fem_2d_editor_session::editor::fem2d::session;
        if request.tool_id != session::FEM2D_ANALYSIS_TOOL_ID { return Ok(Default::default()); }
        session::tool_run_subscription_close_demand(request.identity, body)
    }

    /// 📢️ The localized notices of every FEM 2D refusal (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        fem2d_fault_notices()
    }

    /// 🎯️ A pick repaints the two canvases and the two panels that render the selection; Results and History read none. See [`semio_s_fem_app_surface::fem_interaction_scope`].
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        semio_s_fem_app_surface::fem_interaction_scope(verb, domains, FEM2D_INTERACTION_DOMAIN, &[model_window::BODY_KEY, results_window::BODY_KEY], &[inspection_panel::BODY_KEY, artifact_panel::BODY_KEY])
    }

    type Snapshot = Fem2dSnapshot;
    type Mutation = Fem2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransient;
    type TransientMutation = semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation;

    type Command = Fem2dCommand;

    const DIALECT: Dialect = semio_s_artifact_fem_2d_io::standards::v1::subsets::any::io::FEM2D_DIALECT;

    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA;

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
        Some(fem2d_envelope_decode_owner_bundle())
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
            fem2d_transient_footprint,
            fem2d_transient_transfer,
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::Transient>::default()),
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::TransientMutation>::default()),
        )))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<model_window::config::Fem2dModelWindowConfigOwner>()?;
        registry.register::<results_window::config::Fem2dResultsWindowConfigOwner>()
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<results_window::transient::Fem2dResultsWindowTransientOwner>()
    }

    /// 🎯️ The playback chain publishes into ONE results window's transient: the tick names it off its PAYLOAD (the shell
    /// redispatches a self-armed `DispatchAction` under whichever pane is current), and a panel-tagged transport gesture
    /// names it the same way so a pause can rest where the running clock is. The runtime validates the id against the
    /// trusted roster and captures that exact window's mutation authority.
    fn retained_typed_window_config_target<'a>(verb: &str, command: &'a Fem2dCommand, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let Some(view) = view else { return Ok(None) };
        let requested = match command {
            Fem2dCommand::SetResultDisplay(payload) => payload.window_id.as_deref(),
            Fem2dCommand::SetResultAnimation(payload) => payload.window_id.as_deref(),
            Fem2dCommand::ResultAnimationTick(payload) => Some(payload.window_id.as_str()),
            Fem2dCommand::ResetWindowSettings(payload) => return payload.target(Some(view), model_window::WINDOW_KIND_ID, results_window::WINDOW_KIND_ID).map(Some),
            Fem2dCommand::FocusEntity(_) => {
                let (id, kind) = focus_entity::addressed_window(view)?;
                let kind = match kind {
                    model_window::WINDOW_KIND_ID => model_window::WINDOW_KIND_ID,
                    results_window::WINDOW_KIND_ID => results_window::WINDOW_KIND_ID,
                    _ => return Err(Fault::from("focusEntity requires a FEM model or results window")),
                };
                return Ok(Some((id, kind)));
            }
            _ => return Self::retained_window_config_target(verb, Some(view)),
        };
        let target = requested.filter(|id| !id.is_empty()).or_else(|| results_window_instance_id(view));
        Ok(target.map(|id| (id, results_window::WINDOW_KIND_ID)))
    }

    fn linked_render_window<'a>(body_key: &str, view: &'a ViewModel) -> Option<&'a str> {
        (body_key == results_panel::BODY_KEY).then(|| results_window_instance_id(view)).flatten()
    }

    fn retained_window_transient_target<'a>(command: &'a Fem2dCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let kind = results_window::transient::WINDOW_KIND_ID;
        Ok(match command {
            Fem2dCommand::ResultAnimationTick(payload) if !payload.window_id.is_empty() => set_result_animation::playback_transient_target(payload.window_id.as_str(), view, kind),
            Fem2dCommand::SetResultAnimation(payload) => payload.window_id.as_deref().filter(|id| !id.is_empty()).or_else(|| view.and_then(results_window_instance_id)).and_then(|id| set_result_animation::playback_transient_target(id, view, kind)),
            _ => None,
        })
    }



    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Fem2dArtifactPreparationFactory))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Fem2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🦀️.rs",
        controller: FEM2D_PLAY_CONTROLLER_ID,
        artifact_schema: "fem.2d",
        factory: "Fem2dRetainedCommandJobFactory",
        factory_type: Fem2dRetainedCommandJobFactory,
        tools: {
            "addNode" => fem2d_tool_contract("addNode"),
            "addBar" => fem2d_tool_contract("addBar"),
            "addBeam" => fem2d_tool_contract("addBeam"),
            "addMaterial" => fem2d_tool_contract("addMaterial"),
            "addSection" => fem2d_tool_contract("addSection"),
            "addSupport" => fem2d_tool_contract("addSupport"),
            "addNodalLoad" => fem2d_tool_contract("addNodalLoad"),
            "addMemberUdl" => fem2d_tool_contract("addMemberUdl"),
            "addAreaLoad" => fem2d_tool_contract("addAreaLoad"),
            "addRegion" => fem2d_tool_contract("addRegion"),
            "addLoadCase" => fem2d_tool_contract("addLoadCase"),
            "addCombination" => fem2d_tool_contract("addCombination"),
            "setSelfWeight" => fem2d_tool_contract("setSelfWeight"),
            "setAnalysisSettings" => fem2d_tool_contract("setAnalysisSettings"),
            "removeSelection" => fem2d_tool_contract("removeSelection"),
            "setActiveExample" => fem2d_tool_contract("setActiveExample"),
            "setCamera" => fem2d_tool_contract("setCamera"),
            "setResultDisplay" => fem2d_tool_contract("setResultDisplay"),
            "setSupportNodePair" => fem2d_tool_contract("setSupportNodePair"),
            "requestSupportNodePair" => fem2d_tool_contract("requestSupportNodePair"),
            "requestEdgeLoad" => fem2d_tool_contract("requestEdgeLoad"),
            "requestEntityLoad" => fem2d_tool_contract("requestEntityLoad"),
            "setMeshSettings" => fem2d_tool_contract("setMeshSettings"),
            "addMeshSize" => fem2d_tool_contract("addMeshSize"),
            "patchMeshSize" => fem2d_tool_contract("patchMeshSize"),
            "removeMeshSize" => fem2d_tool_contract("removeMeshSize"),
            "addEdgeLoad" => fem2d_tool_contract("addEdgeLoad"),
            "addPointLoad" => fem2d_tool_contract("addPointLoad"),
            "addThermalLoad" => fem2d_tool_contract("addThermalLoad"),
            "addPrescribedDisplacement" => fem2d_tool_contract("addPrescribedDisplacement"),
            "addEdgeSupport" => fem2d_tool_contract("addEdgeSupport"),
            "resetWindowSettings" => fem2d_tool_contract("resetWindowSettings"),
            "requestNodeSupport" => fem2d_tool_contract("requestNodeSupport"),
            "requestEdgeSupport" => fem2d_tool_contract("requestEdgeSupport"),
            "canvasPointerDown" => fem2d_tool_contract("canvasPointerDown"),
            "canvasPointerMove" => fem2d_tool_contract("canvasPointerMove"),
            "canvasPointerUp" => fem2d_tool_contract("canvasPointerUp"),
            "commitCanvasBoundary" => fem2d_tool_contract("commitCanvasBoundary"),
            "patchNode" => fem2d_tool_contract("patchNode"),
            "patchElement" => fem2d_tool_contract("patchElement"),
            "patchMaterial" => fem2d_tool_contract("patchMaterial"),
            "patchSection" => fem2d_tool_contract("patchSection"),
            "patchSupport" => fem2d_tool_contract("patchSupport"),
            "patchRegion" => fem2d_tool_contract("patchRegion"),
            "patchLoad" => fem2d_tool_contract("patchLoad"),
            "patchLoadCase" => fem2d_tool_contract("patchLoadCase"),
            "patchCombination" => fem2d_tool_contract("patchCombination"),
            "setResultAnimation" => fem2d_tool_contract("setResultAnimation"),
            "resultAnimationTick" => fem2d_tool_contract("resultAnimationTick"),
            "focusEntity" => fem2d_tool_contract("focusEntity"),
            "translateSelection" => fem2d_tool_contract("translateSelection"),
            "rotateSelection" => fem2d_tool_contract("rotateSelection"),
            "scaleSelection" => fem2d_tool_contract("scaleSelection"),
            "setTransformGumballFlag" => fem2d_tool_contract("setTransformGumballFlag")
        }
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Fem2dRetainedCommandJobFactory::new(&controller))
    }

    /// 🎯️ The one reducer pass of the tools declared `ToolExecutionShape::BoundedOneShot`.
    fn bounded_one_shot_reduce(input: &semio_plugin::ArtifactBoundedOneShotInputs<'_, EditorApp<Self>>) -> Result<Emit<Fem2dMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        fem2d_one_shot_reduce(input)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_framework_job::OriginalConstructionAdmission,cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original FEM request is absent"))?;
        if !FEM2D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("app.command.tool-mismatch"), "fem2d retained command does not match its exact registered tool").into());
        }

        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Fem2dCommand::command_id, FEM2D_RETAINED_RAW_BYTES, FEM2D_RETAINED_WORK_ITEMS, false, |_original| Fem2dRetainedWork { tool_id, consumed: false })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        None
    }

    /// 🌱️ Boots on the bundled `📚️examples/🎬️demo` document so the playground paints a real structure
    /// at first frame instead of an empty canvas — the same snapshot `Fem2dViewer` already booted on.
    fn reference_birth()->Option<fn()->Result<Fem2dSnapshot,semio_plugin::Fault>>{Some(||{
        semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().map_err(|error|semio_plugin::reference_birth_fault("fem2d bundled boot document",error))
    })}

    fn io() -> Option<AppIo> {
        Some(fem2d_io())
    }

    fn interaction_topology(doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_framework::InteractionTopology, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::fem2d_interaction_topology(doc.snapshot))
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(fem2d_clipboard_media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        fem2d_copy_fragment(doc.snapshot, &interaction.selection(FEM2D_INTERACTION_DOMAIN).ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Vec<Fem2dMutation> {
        fem2d_cut_operations(doc, &interaction.selection(FEM2D_INTERACTION_DOMAIN).ids)
    }

    fn paste_operations(doc: &ArtifactView<'_, Fem2dSnapshot>, fragment: &semio_framework::kernel::ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Vec<Fem2dMutation>, semio_framework::kernel::ClipboardError> {
        fem2d_paste_operations(doc, fragment, placement)
    }

    fn mounted_job_maintenance_phase(instance_id: u32) -> Option<semio_plugin::MountedOwnerPhaseV1> {
        (polygon_gesture::boundary_retirement_pending(instance_id, false) || polygon_gesture::polygon_retirement_pending(instance_id, false) || PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) || semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::maintenance_pending(instance_id)).then_some(semio_plugin::MountedOwnerPhaseV1::Maintenance)
    }

    fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if polygon_gesture::boundary_retirement_pending(instance_id, false) { return polygon_gesture::boundary_retirement_demands(instance_id, false, body); }
        if polygon_gesture::polygon_retirement_pending(instance_id, false) { return polygon_gesture::polygon_retirement_demands(instance_id, false, body); }

        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, false, body));
        }
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::maintenance_demands(instance_id)
    }

    fn mounted_job_close_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if polygon_gesture::boundary_retirement_pending(instance_id, true) { return polygon_gesture::boundary_retirement_demands(instance_id, true, body); }
        if polygon_gesture::polygon_retirement_pending(instance_id, true) { return polygon_gesture::polygon_retirement_demands(instance_id, true, body); }

        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, true, body));
        }
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::close_demands(instance_id)
    }

    fn mounted_job_maintenance_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if polygon_gesture::boundary_retirement_pending(instance_id, false) { return polygon_gesture::boundary_retirement_step(instance_id, false, cx, grant); }
        if polygon_gesture::polygon_retirement_pending(instance_id, false) { return polygon_gesture::polygon_retirement_step(instance_id, false, cx, grant); }

        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, false, cx, grant));
        }
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::maintenance_step(instance_id, cx, grant)
    }

    fn take_mounted_pending_effects_retry(instance_id: u32) -> bool {
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::take_pending_effects_retry(instance_id)
    }

    fn mounted_ui_refresh_pending(instance_id: u32) -> bool {
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::mounted_ui_refresh_pending(instance_id)
    }

    fn take_mounted_ui_refresh(instance_id: u32) -> bool {
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::take_mounted_ui_refresh(instance_id)
    }

    fn mounted_deferred_retirement_pending(instance_id: u32) -> bool {
        polygon_gesture::boundary_retirement_pending(instance_id, false) || polygon_gesture::polygon_retirement_pending(instance_id, false) || PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) || semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::deferred_retirement_pending(instance_id)
    }

    fn mounted_job_close_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if polygon_gesture::boundary_retirement_pending(instance_id, true) { return polygon_gesture::boundary_retirement_step(instance_id, true, cx, grant); }
        if polygon_gesture::polygon_retirement_pending(instance_id, true) { return polygon_gesture::polygon_retirement_step(instance_id, true, cx, grant); }

        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, true, cx, grant));
        }
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::close_step(instance_id, cx, grant)
    }

    fn mounted_jobs_terminal_is_empty(instance_id: u32) -> bool {
        !polygon_gesture::boundary_retirement_pending(instance_id, true) && !polygon_gesture::polygon_retirement_pending(instance_id, true) && !PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) && semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::terminal_is_empty(instance_id)
    }

    fn mounted_job_prepare_snapshot_read(operation: semio_plugin::AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &semio_plugin::WindowConfigOwnerRegistry, view: Option<&ViewModel>, grant: semio_framework_value::RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::prepare_snapshot_read(operation, snapshot, windows, view, grant)
    }

    /// 🎞️ `"artifact:out"` reproduces the trait's default whole-document pack (overriding `export_media`
    /// shadows the trait's provided body for every port on this app, not just the new one). `"results:out"`
    /// runs every load case/combination's analysis fresh and returns them as plain JSON text in a
    /// `Structured` payload — `MediaPayload::Structured.json` doesn't require a `pack`-encoded value. A
    /// document with no load cases, or a solve failure, is reported as `MediaError::Payload` rather than
    /// an empty/panicking export.
    fn export_media(port: &str, doc: &ArtifactView<'_, Fem2dSnapshot>) -> Result<Media, MediaError> {
        match port {
            "artifact:out" => {
                let media_type = fem2d_io().artifact_media_type;
                let bytes = <Fem2dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(doc.snapshot);
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            "results:out" => {
                if doc.snapshot.load_cases.is_empty() {
                    return Err(MediaError::Payload("results:out".into(), "no load cases defined".into()));
                }
                let results = semio_s_artifact_fem_2d_engine::fem2d_engine::fem2d_solve_all(doc.snapshot).map_err(|error| MediaError::Payload("results:out".into(), error.to_string()))?;
                let json = results_map_json(&results).to_string();
                Ok(Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Structured { schema: "computation.fem2d".into(), json } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🎞️ `"artifact:in"` swaps the whole live document via `reset_document_effect` (a
    /// `Effect::LoadDocument`, the sanctioned non-history whole-doc-replace path — see
    /// `reset_document_effect`'s own doc comment).
    /// `"geometry:in"` decodes a minimal, app-owned `{"outline": [[f64;2]...], "holes": [[[f64;2]...]...]}`
    /// polygon-with-holes contract into a new `FemRegion` via `create-region`, defaulted to the
    /// document's first existing material if any, else an `"unassigned"` placeholder id.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, Fem2dSnapshot>) -> Result<Emit<Fem2dMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "artifact:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
                };
                let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let snapshot = <Fem2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let effect = reset_document_effect(&snapshot);
                <Fem2dSnapshot as semio_framework_value::FromValue>::retire_decoded(snapshot);
                Ok(Emit { effects: vec![effect], ..Default::default() })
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
                let material_id = (*doc.snapshot.materials).get(0).map_or_else(|| "unassigned".into(), |material| material.id.as_str().to_owned());
                let id = doc.operation().and_then(|operation| operation.entity_id("r", "regions")).map_err(|fault| MediaError::Payload(port.into(), format!("{fault:?}")))?;
                let region = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion { id, name: "Imported Geometry".into(), outline, holes, thickness: 0.02, material_id, mesh_size: 0.25 };
                Ok(Emit::mutations(vec![Fem2dMutation::CreateRegion(semio_s_artifact_fem_2d_mesh_regions::standards::v1::subsets::any::schema::mutations::create_region::CreateRegion { region, index: None })]))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &Fem2dCommand) -> &'static str {
        command.command_id()
    }

    fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
        if !matches!(event, semio_plugin::HostEvent::UtilityChanged { from: Some(from), to, .. } if (from == "drawRegion" || from == "editBoundary") && to.as_deref() != Some(from.as_str())) { return None; }
        let header = std::mem::size_of::<Self::Command>();
        Some(semio_framework_value::RetirementDemand { copy_bytes: header.saturating_mul(2), capacity_bytes: header, depth: 1, ..Default::default() })
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<Self::Command> {
        Self::host_event_demands(event)?;
        Some(Fem2dCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { x: 0.0, y: 0.0, width: 0.0, height: 0.0, shift: false, ctrl: false, meta: false, alt: false, cancelled: true, path: Vec::new() }))
    }

    /// 🎯️ Maps host action id + staged args onto `Fem2dCommand` — the React/wgpu shells still speak the
    /// stringly `{action, args}` wire (`ShellHost`'s action pane and its example switcher both do), and
    /// the trait's default rejects every app action outright, so without this bridge none of fem2d's
    /// nineteen declared actions can reach `dispatch`. Every key here is the `ActionArgDef.id` declared
    /// for that action in `🔖️Manifest` below.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let lookup = |key: &str| args.and_then(|value| value.get(key).or_else(|| value.get(&key.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['_', c.to_ascii_lowercase()] } else { vec![c] }).collect::<String>())));
        let text = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let number = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_f64);
        let flag = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_bool);
        let list = |key: &str| lookup(key).and_then(semio_framework_value::DslValue::as_array).map(|items| items.iter().filter_map(semio_framework_value::DslValue::as_str).map(str::to_string).collect::<Vec<_>>());
        let point_list = |key: &str| {
            lookup(key)
                .and_then(semio_framework_value::DslValue::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            let pair = item.as_array()?;
                            Some([pair.first()?.as_f64()?, pair.get(1)?.as_f64()?])
                        })
                        .collect::<Vec<[f64; 2]>>()
                })
                .unwrap_or_default()
        };
        let count = |key: &str| -> Result<Option<u32>, Fault> {
            lookup(key).map(|value| {
                value.as_f64().and_then(semio_s_fem_app_surface::mesh_panel_spec::exact_u32).ok_or_else(|| {
                    if key == "edge" {
                        Fault::from("fem2d.edge-load.edge-invalid")
                    } else {
                        Fault::from("fem2d.settings.count-invalid").with_param("field", key)
                    }
                })
            }).transpose()
        };
        let scalar_text = |key: &str| {
            lookup(key).and_then(|value| match value {
                semio_framework_value::DslValue::String(text) => Some(text.clone()),
                semio_framework_value::DslValue::Bool(flag) => Some(flag.to_string()),
                other => other.as_f64().map(|number| number.to_string()),
            })
        };
        match action {
            "setSupportNodePair" => Ok(Fem2dCommand::SetSupportNodePair(set_support_node_pair::SetSupportNodePair { support_id: text("supportId").unwrap_or_default(), start_node_id: text("startNodeId").unwrap_or_default(), end_node_id: text("endNodeId").unwrap_or_default() })),
            "requestSupportNodePair" => Ok(Fem2dCommand::RequestSupportNodePair(request_support_node_pair::RequestSupportNodePair { support_id: text("supportId").unwrap_or_default() })),
            "requestEdgeLoad" => Ok(Fem2dCommand::RequestEdgeLoad(request_edge_load::RequestEdgeLoad { region_id: text("regionId").unwrap_or_default(), edge: count("edge")?.ok_or_else(|| Fault::from("fem2d.edge-load.edge-invalid"))?, case_id: text("caseId").unwrap_or_default() })),
            "requestEntityLoad" => Ok(Fem2dCommand::RequestEntityLoad(entity_load_dialog::RequestEntityLoad { target_kind: text("targetKind").unwrap_or_default(), target_id: text("targetId").unwrap_or_default(), case_id: text("caseId").unwrap_or_default() })),
            "setMeshSettings" => Ok(Fem2dCommand::SetMeshSettings(set_mesh_settings::SetMeshSettings { order: text("order").filter(|value| !value.is_empty()), size: number("size"), clear_size: flag("clearSize"), min_size: number("minSize"), max_size: number("maxSize"), growth_rate: number("growthRate"), min_angle: number("minAngle"), max_elements: count("maxElements")?, smoothing_iterations: count("smoothingIterations")?, singularity_mode: text("singularityMode").filter(|value| !value.is_empty()), corner_angle: number("cornerAngle"), size_ratio: number("sizeRatio"), singularity_radius: number("singularityRadius"), clear_singularity_radius: flag("clearSingularityRadius"), point_loads: flag("pointLoads"), point_supports: flag("pointSupports"), adaptive_enabled: flag("adaptiveEnabled"), target_error: number("targetError"), adaptive_iterations: count("adaptiveIterations")?, singular_reach: number("singularReach"), pass_growth: number("passGrowth"), field: text("field").filter(|value| !value.is_empty()), value: scalar_text("value"), window_id: text("windowId") })),
            "addMeshSize" => Ok(Fem2dCommand::AddMeshSize(add_mesh_size::AddMeshSize { id: text("id").filter(|value| !value.is_empty()), target_kind: text("targetKind").unwrap_or_default(), target_id: text("targetId").filter(|value| !value.is_empty()), value: text("value").filter(|value| !value.is_empty()), x: number("x"), y: number("y"), size: number("size").unwrap_or_default(), radius: number("radius") })),
            "patchMeshSize" => Ok(Fem2dCommand::PatchMeshSize(patch_mesh_size::PatchMeshSize { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "removeMeshSize" => Ok(Fem2dCommand::RemoveMeshSize(remove_mesh_size::RemoveMeshSize { id: text("id").unwrap_or_default() })),
            "addEdgeLoad" => Ok(Fem2dCommand::AddEdgeLoad(add_edge_load::AddEdgeLoad { region_id: text("regionId").unwrap_or_default(), edge: count("edge")?.ok_or_else(|| Fault::from("fem2d.edge-load.edge-invalid"))?, fx0: number("fx0").unwrap_or_default(), fy0: number("fy0").unwrap_or_default(), fx1: number("fx1"), fy1: number("fy1"), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addPointLoad" => Ok(Fem2dCommand::AddPointLoad(add_point_load::AddPointLoad { region_id: text("regionId").unwrap_or_default(), x: number("x").unwrap_or_default(), y: number("y").unwrap_or_default(), fx: number("fx").unwrap_or_default(), fy: number("fy").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addThermalLoad" => Ok(Fem2dCommand::AddThermalLoad(add_thermal_load::AddThermalLoad { region_id: text("regionId").filter(|value| !value.is_empty()), element_id: text("elementId").filter(|value| !value.is_empty()), delta_t: number("deltaT").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addPrescribedDisplacement" => Ok(Fem2dCommand::AddPrescribedDisplacement(add_prescribed_displacement::AddPrescribedDisplacement { node_id: text("nodeId").unwrap_or_default(), dof: fem2d_dof(text("dof").as_deref()).unwrap_or(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Ty), value: number("value").unwrap_or_default(), case_id: text("caseId").filter(|value| !value.is_empty()) })),
            "addEdgeSupport" => Ok(Fem2dCommand::AddEdgeSupport(add_edge_support::AddEdgeSupport { region_id: text("regionId").filter(|value| !value.is_empty()), edge: count("edge")?, start_node_id: text("startNodeId").filter(|value| !value.is_empty()), end_node_id: text("endNodeId").filter(|value| !value.is_empty()), fixed: fem2d_dofs(text("fixed").as_deref().or(Some("tx,ty"))), spring_tx: number("springTx"), spring_ty: number("springTy") })),
            "resetWindowSettings" => Ok(Fem2dCommand::ResetWindowSettings(reset_window_settings::ResetWindowSettings { window_id: text("windowId").filter(|value| !value.is_empty()) })),
            "requestNodeSupport" => Ok(Fem2dCommand::RequestNodeSupport(node_support_dialog::RequestNodeSupport { node_id: text("nodeId").unwrap_or_default() })),
            "requestEdgeSupport" => Ok(Fem2dCommand::RequestEdgeSupport(edge_support_dialog::RequestEdgeSupport { region_id: text("regionId").unwrap_or_default(), edge: count("edge")?.ok_or_else(|| Fault::from("fem2d.edge-load.edge-invalid"))? })),
            "addNode" => Ok(Fem2dCommand::AddNode(add_node::AddNode { x: number("x").unwrap_or_default(), y: number("y").unwrap_or_default() })),
            "addBar" => {
                Ok(Fem2dCommand::AddBar(add_bar::AddBar { start: text("start").unwrap_or_default(), end: text("end").unwrap_or_default(), material_id: text("materialId").unwrap_or_default(), section_id: text("sectionId").unwrap_or_default() }))
            }
            "addBeam" => {
                Ok(Fem2dCommand::AddBeam(add_beam::AddBeam { start: text("start").unwrap_or_default(), end: text("end").unwrap_or_default(), material_id: text("materialId").unwrap_or_default(), section_id: text("sectionId").unwrap_or_default() }))
            }
            "addMaterial" => Ok(Fem2dCommand::AddMaterial(add_material::AddMaterial { name: text("name").unwrap_or_default(), e: number("e").unwrap_or(2.1e11), nu: number("nu"), rho: number("rho"), alpha: number("alpha") })),
            "addSection" => Ok(Fem2dCommand::AddSection(add_section::AddSection { name: text("name").unwrap_or_default(), area: number("area").unwrap_or_default(), iy: number("iy").unwrap_or_default() })),
            "addSupport" => Ok(Fem2dCommand::AddSupport(add_support::AddSupport { node_id: text("nodeId").unwrap_or_default(), fixed: fem2d_dofs(text("fixed").as_deref()), spring_tx: number("springTx"), spring_ty: number("springTy"), spring_rz: number("springRz") })),
            "addNodalLoad" => Ok(Fem2dCommand::AddNodalLoad(add_nodal_load::AddNodalLoad {
                node_id: text("nodeId").unwrap_or_default(),
                dof: fem2d_dof(text("dof").as_deref()).unwrap_or(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Ty),
                value: number("value").unwrap_or_default(),
                case_id: text("caseId").filter(|id| !id.is_empty()),
            })),
            "addMemberUdl" => Ok(Fem2dCommand::AddMemberUdl(add_member_udl::AddMemberUdl {
                element_id: text("elementId").unwrap_or_default(),
                wx: number("wx").unwrap_or_default(),
                wy: number("wy").unwrap_or_default(),
                case_id: text("caseId").filter(|id| !id.is_empty()),
            })),
            "addAreaLoad" => Ok(Fem2dCommand::AddAreaLoad(add_area_load::AddAreaLoad { region_id: text("regionId").unwrap_or_default(), pressure: number("pressure").unwrap_or_default(), case_id: text("caseId").filter(|id| !id.is_empty()) })),
            "addRegion" => Ok(Fem2dCommand::AddRegion(add_region::AddRegion {
                name: text("name"),
                outline: lookup("outline").cloned().map(semio_framework_value::FromValue::from_value).transpose().map_err(|_| Fault::from("fem2d.region.outline"))?,
                holes: lookup("holes").cloned().map(semio_framework_value::FromValue::from_value).transpose().map_err(|_| Fault::from("fem2d.region.holes"))?,
                x: number("x").unwrap_or_default(),
                y: number("y").unwrap_or_default(),
                width: number("width").unwrap_or_default(),
                height: number("height").unwrap_or_default(),
                material_id: text("materialId").unwrap_or_default(),
                thickness: number("thickness"),
                mesh_size: number("meshSize"),
            })),
            "addLoadCase" => Ok(Fem2dCommand::AddLoadCase(add_load_case::AddLoadCase { name: text("name").unwrap_or_default(), self_weight: flag("selfWeight").unwrap_or(false) })),
            "addCombination" => Ok(Fem2dCommand::AddCombination(add_combination::AddCombination { name: text("name").unwrap_or_default(), terms: text("terms").unwrap_or_default() })),
            "setSelfWeight" => Ok(Fem2dCommand::SetSelfWeight(set_self_weight::SetSelfWeight { case_id: text("caseId").unwrap_or_default(), enabled: flag("enabled").unwrap_or(false) })),
            "setAnalysisSettings" => Ok(Fem2dCommand::SetAnalysisSettings(set_analysis_settings::SetAnalysisSettings {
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
                formulation: text("formulation"),
                field: text("field"),
                value: scalar_text("value"),
                window_id: text("windowId"),
            })),
            "removeSelection" => Ok(Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: list("ids").unwrap_or_default() })),
            "setActiveExample" => Ok(Fem2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text("exampleId").or_else(|| text("id")).unwrap_or_default() })),
            "setCamera" => {
                let camera = lookup("camera").cloned().ok_or_else(|| Fault::from("fem2d.camera.invalid"))?;
                let camera = semio_framework_value::FromValue::from_value(camera).map_err(|_| Fault::from("fem2d.camera.invalid"))?;
                Ok(Fem2dCommand::SetCamera(camera))
            }
            "setResultDisplay" => Ok(Fem2dCommand::SetResultDisplay(set_result_display::SetResultDisplay {
                source_id: text("sourceId").filter(|id| !id.is_empty()),
                mode: text("mode").unwrap_or_else(|| "static".into()),
                mode_index: number("modeIndex").map(semio_s_fem_app_surface::mode_index_of_number).unwrap_or_default(),
                contour_scalar: text("contourScalar"),
                field: text("field"),
                value: scalar_text("value"),
                window_id: text("windowId"),
            })),
            "canvasPointerDown" => Ok(Fem2dCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown {
                x: number("x").unwrap_or_default(),
                y: number("y").unwrap_or_default(),
                width: number("width").unwrap_or_default(),
                height: number("height").unwrap_or_default(),
                button: number("button").map(|value| value.max(0.0) as u32).unwrap_or_default(),
                shift: flag("shift").unwrap_or(false),
                ctrl: flag("ctrl").unwrap_or(false),
                meta: flag("meta").unwrap_or(false),
                alt: flag("alt").unwrap_or(false),
            })),
            "canvasPointerMove" => {
                let x = number("x").unwrap_or_default();
                let y = number("y").unwrap_or_default();
                let mut samples = point_list("samples");
                if samples.is_empty() {
                    samples.push([x, y]);
                }
                Ok(Fem2dCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { x, y, width: number("width").unwrap_or_default(), height: number("height").unwrap_or_default(), samples }))
            }
            "commitCanvasBoundary" => {
                let value = args.cloned().ok_or_else(|| Fault::from("fem2d.boundary.stale"))?;
                let payload = semio_framework_value::FromValue::from_value(value).map_err(|_| Fault::from("fem2d.boundary.stale"))?;
                Ok(Fem2dCommand::CanvasBoundaryCommit(payload))
            }
            "canvasPointerUp" => Ok(Fem2dCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp {
                x: number("x").unwrap_or_default(),
                y: number("y").unwrap_or_default(),
                width: number("width").unwrap_or_default(),
                height: number("height").unwrap_or_default(),
                shift: flag("shift").unwrap_or(false),
                ctrl: flag("ctrl").unwrap_or(false),
                meta: flag("meta").unwrap_or(false),
                alt: flag("alt").unwrap_or(false),
                cancelled: flag("cancelled").unwrap_or(false),
                path: point_list("path"),
            })),
            "patchNode" => Ok(Fem2dCommand::PatchNode(patch_node::PatchNode { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchElement" => Ok(Fem2dCommand::PatchElement(patch_element::PatchElement { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchMaterial" => Ok(Fem2dCommand::PatchMaterial(patch_material::PatchMaterial { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchSection" => Ok(Fem2dCommand::PatchSection(patch_section::PatchSection { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchSupport" => Ok(Fem2dCommand::PatchSupport(patch_support::PatchSupport { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchRegion" => Ok(Fem2dCommand::PatchRegion(patch_region::PatchRegion { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchLoad" => Ok(Fem2dCommand::PatchLoad(patch_load::PatchLoad { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchLoadCase" => Ok(Fem2dCommand::PatchLoadCase(patch_load_case::PatchLoadCase { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "patchCombination" => Ok(Fem2dCommand::PatchCombination(patch_combination::PatchCombination { id: text("id").unwrap_or_default(), field: text("field").unwrap_or_default(), value: scalar_text("value").unwrap_or_default() })),
            "setResultAnimation" => Ok(Fem2dCommand::SetResultAnimation(set_result_animation::SetResultAnimation { phase: number("phase"), playing: flag("playing"), reverse: flag("reverse"), speed: number("speed"), loop_mode: text("loopMode"), waveform: text("waveform"), field: text("field"), value: scalar_text("value"), window_id: text("windowId") })),
            "resultAnimationTick" => Ok(Fem2dCommand::ResultAnimationTick(result_animation_tick::ResultAnimationTick { window_id: text("windowId").unwrap_or_default() })),
            "focusEntity" => Ok(Fem2dCommand::FocusEntity(focus_entity::FocusEntity { id: text("id").unwrap_or_default() })),
            "translateSelection" => Ok(Fem2dCommand::TranslateSelection(translate_selection::TranslateSelection {
                ids: list("ids").unwrap_or_default(),
                dx: number("dx").unwrap_or_default(),
                dy: number("dy").unwrap_or_default(),
                dz: number("dz").unwrap_or_default(),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "rotateSelection" => Ok(Fem2dCommand::RotateSelection(rotate_selection::RotateSelection {
                ids: list("ids").unwrap_or_default(),
                ax: number("ax").unwrap_or_default(),
                ay: number("ay").unwrap_or_default(),
                az: number("az").unwrap_or(1.0),
                angle: number("angle").unwrap_or_default(),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "scaleSelection" => Ok(Fem2dCommand::ScaleSelection(scale_selection::ScaleSelection {
                ids: list("ids").unwrap_or_default(),
                sx: number("sx").unwrap_or(1.0),
                sy: number("sy").unwrap_or(1.0),
                sz: number("sz").unwrap_or(1.0),
                phase: text("phase"),
                reason: text("reason"),
            })),
            "setTransformGumballFlag" => Ok(Fem2dCommand::SetTransformGumballFlag(set_transform_gumball_flag::SetTransformGumballFlag { flag: text("flag").unwrap_or_default(), pressed: flag("pressed") })),
            other => Err(Fault::from(format!("action '{other}' is not a declared fem2d action — every app action is dispatched through the typed command channel (see `dispatch_typed_command`)"))),
        }
    }

    fn handle(
        command: &Fem2dCommand,
        doc: &ArtifactView<'_, Fem2dSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Fem2dMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            Fem2dCommand::RemoveSelection(payload) => remove_selection::handle(&remove_selection::with_selection(payload, &interaction.selection(FEM2D_INTERACTION_DOMAIN).ids), doc, cfg),
            Fem2dCommand::TranslateSelection(payload) => {
                let payload = if payload.ids.is_empty() {
                    translate_selection::TranslateSelection { ids: interaction.selection(FEM2D_INTERACTION_DOMAIN).ids.clone(), ..payload.clone() }
                } else {
                    payload.clone()
                };
                translate_selection::handle(&payload, doc, cfg)
            }
            Fem2dCommand::RotateSelection(payload) => {
                let payload = if payload.ids.is_empty() {
                    rotate_selection::RotateSelection { ids: interaction.selection(FEM2D_INTERACTION_DOMAIN).ids.clone(), ..payload.clone() }
                } else {
                    payload.clone()
                };
                rotate_selection::handle(&payload, doc, cfg)
            }
            Fem2dCommand::ScaleSelection(payload) => {
                let payload = if payload.ids.is_empty() {
                    scale_selection::ScaleSelection { ids: interaction.selection(FEM2D_INTERACTION_DOMAIN).ids.clone(), ..payload.clone() }
                } else {
                    payload.clone()
                };
                scale_selection::handle(&payload, doc, cfg)
            }
            Fem2dCommand::SetTransformGumballFlag(payload) => set_transform_gumball_flag::handle_window(payload, cfg, view_state.ok_or_else(|| Fault::from("fem2d.gumball-flag.window-context-required"))?),
            Fem2dCommand::SetCamera(payload) => set_camera::handle_window(payload, cfg, view_state.ok_or_else(|| Fault::from("fem2d.camera.window-context-required"))?),
            Fem2dCommand::SetResultDisplay(payload) => {
                set_result_display::handle_window(&set_result_display::resolved(payload, doc), cfg, view_state.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?)
            },
            Fem2dCommand::CanvasPointerDown(payload) => canvas_pointer_down::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
            Fem2dCommand::CanvasPointerMove(payload) => canvas_pointer_move::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
            Fem2dCommand::CanvasPointerUp(payload) => canvas_pointer_up::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
            Fem2dCommand::SetResultAnimation(payload) => set_result_animation::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?),
            Fem2dCommand::ResultAnimationTick(payload) => result_animation_tick::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?),
            Fem2dCommand::FocusEntity(payload) => focus_entity::handle_window(payload, doc, cfg, view_state.ok_or_else(|| Fault::from("fem2d.camera.window-context-required"))?),
            _ => command.dispatch(doc, cfg),
        }
    }

    fn pending_effects(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view: Option<&ViewModel>) -> Vec<semio_framework::kernel::Effect> {
        semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::reconcile(doc)
    }

    /// 🎯️ Fem2d has no user-visible config defaults to expose (all of `addRegion`'s
    /// `thickness`/`meshSize` defaults are baked directly into its handler, not user-configurable
    /// settings) — declaring `ConfigSpec::empty()` explicitly keeps the typed channel surface
    /// consistent with the sibling apps' convention.
    fn config_spec() -> ConfigSpec {
        ConfigSpec::default()
    }

    /// 🕹️ Interaction-less twin of [`Self::render_with_request_context`] — an empty `"fem2d"` domain,
    /// so nothing paints selected and the inspector shows the document summary.
    fn render(body_key: &str, doc: &ArtifactView<'_, Fem2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, None, cfg, view_state, Fem2dInteractionSnapshot::default(), None)
    }

    /// 🕹️ Reads the framework-owned `"fem2d"` selection/hover once per render and threads it through
    /// every body — the windows paint it, the artifact tree marks it, the inspector edits it.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Fem2dSnapshot>,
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
        let clock = clock_window.and_then(|window| window.get::<results_window::transient::Fem2dResultsWindowTransientOwner>()).and_then(|window| window.clock);
        let interaction = Fem2dInteractionSnapshot::from_interaction(interaction);
        let tree = match doc.render_operation_ref().filter(|_| matches!(body_key, model_window::BODY_KEY | results_window::BODY_KEY)) {
            Some(operation) => PARKED_PREVIEWS.with_borrow_mut(|parked| {
                let build = || transient.snapshot.preview::<Fem2dSnapshot, semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue, Fem2dMutation>(doc.snapshot, Fem2dSnapshot::to_reference, |value| Fem2dSnapshot::from_reference(value).ok());
                parked.paint(operation.app_instance_id, transient.snapshot.preview_key(&operation.canonical_base_revision), build, |preview| Self::render_body(body_key, doc, preview, cfg, view_state, interaction, clock), cx)
            }),
            None => Self::render_body(body_key, doc, None, cfg, view_state, interaction, clock),
        };
        tree.map(Some).map_err(Into::into)
        }

    /// 🎛️ The model window's utility options: the transform gumball's handle flags, read from the captured model-window config.
    fn window_measures(_doc: &ArtifactView<'_, Fem2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = fem2d_labels(view_state);
        let gumball = model_window::config::captured(cfg).map(|window| window.gumball).unwrap_or_default();
        HashMap::from([(model_window::WINDOW_KIND_ID.into(), crate::editor::fem2d::window_measures::fem2d_window_measures(&gumball, labels))])
    }
}

impl Fem2dPlayApp {
    /// 🔢️ The deterministic cost counters of preview retirement on this thread: the funded steps run so far, and how many of them the host's own maintenance or close turns drove, the rest ran inside render turns.
    #[doc(hidden)]
    pub fn parked_preview_counts() -> (usize, usize) {
        PARKED_PREVIEWS.with_borrow(|parked| (parked.steps(), parked.turns()))
    }

    /// 🖼️ Body-key routing table shared by both render entry points: two Canvas2d windows and the
    /// three dock panels. While a gumball gesture is open both canvas windows paint its `preview` (the committed
    /// document with the open transaction applied, never history); the panels keep the committed document. The results
    /// window draws its transport with the running playback `clock` folded in while it plays.
    fn render_body(body_key: &str, doc: &ArtifactView<'_, Fem2dSnapshot>, preview: Option<&Fem2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel, interaction: Fem2dInteractionSnapshot, clock: Option<results_window::transient::FemPlaybackClock>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = fem2d_labels(view_state);
        let canvas = preview.unwrap_or(doc.snapshot);
        match body_key {
            model_window::BODY_KEY => {
                let window = model_window::config::current(cfg);
                let window_id = semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::fem2d_gesture_window_id_for_render(view_state, model_window::WINDOW_KIND_ID);
                let active_utility = semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::fem2d_active_utility(view_state);
                semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::with_live_visual(doc.render_operation(), |visual| {
                    model_window::render_with_progress(canvas, &window.camera, visual, &interaction, window_id.as_deref(), doc.render_operation().zip(doc.parent_document_id()).map(|(operation, document)| (operation.app_instance_id, document)), active_utility, &window.gumball, view_state.locale)
                })
            }
            results_window::BODY_KEY => {
                let window = results_window::config::current(cfg);
                let animation = results_window::config::effective(&window, clock.as_ref());
                let window_id = semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::fem2d_gesture_window_id_for_render(view_state, results_window::WINDOW_KIND_ID);
                let active_utility = semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::fem2d_active_utility(view_state);
                results_window::render(
                    canvas,
                    &config_result_display(&window, canvas),
                    &window.camera,
                    &animation,
                    &interaction,
                    doc.render_operation(),
                    window_id.as_deref(),
                    cfg.window.map(|window|window.authority()),
                    active_utility,
                    labels,
                    view_state.locale,
                )
            }
            artifact_panel::BODY_KEY => artifact_panel::render(doc.snapshot, &interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::BODY_KEY)),
            inspection_panel::BODY_KEY => inspection_panel::render(doc.snapshot, &interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BODY_KEY)),
            mesh_panel::BODY_KEY => {
                mesh_panel::render_with_adaptive(doc.snapshot, Vec::new(), None, semio_s_fem_app_surface::fem_mesh_labels(labels.locale()), &semio_plugin::TreeWindows::for_body(view_state, mesh_panel::BODY_KEY))
            }
            results_panel::BODY_KEY => {
                let window_id = results_window_instance_id(view_state).unwrap_or_default();
                let window = doc.linked_window_config().or(cfg.window)
                    .filter(|window| window.window_id() == window_id)
                    .and_then(|window| window.get::<results_window::config::Fem2dResultsWindowConfigOwner>());
                results_panel::render(doc.snapshot, window, clock.as_ref(), window_id, labels, &semio_plugin::TreeWindows::for_body(view_state, results_panel::BODY_KEY))
            }
            _ => built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "fem2d unknown-body label admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Fem2dPlayApp

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
