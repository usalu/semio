//! 🎛️ Play app editor and constructor: the equation play app with its artifact editor implementation and the equation app constructor with its manifest stitch. See [`super`].

use super::*;

//#region 🔖️EquationPlayApp
/// 🧪️ B1: unit struct — the former `MathPlayRuntime`/`self.runtime` field now lives in
/// the registered graph-window configuration owner.
#[derive(Default)]
pub struct EquationPlayApp;

impl ArtifactEditor for EquationPlayApp {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children (`text`/`table`/`value`), so every bundle of this
    /// surface opens them through the same roster. The react shell's `loadDocumentPair` sends
    /// `members: []`, so an undeclared-but-derivable child makes the archive closure `Incomplete`.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = EquationSnapshot;
    type Mutation = EquationMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = EquationCommand;

    const DIALECT: Dialect = EQUATION_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::equation_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::equation_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = MATH_DOCUMENT_SCHEMA;

    fn build_artifact_store_one_item_preparation_factory() -> Option<Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = store::os_store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest().with_original_encoded_binary_receiving().with_original_target(store::os_store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> ArtifactDisposal<store::ConfigStore<Self::Config, Self::ConfigMutation>> {
        Some(semio_plugin::no_config_store_disposer())
    }

    fn build_draft_store_disposer() -> ArtifactDisposal<store::DraftStore<Self::Draft, Self::DraftMutation>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_presence_store_disposer() -> ArtifactDisposal<store::PresenceStore<Self::Presence, Self::PresenceMutation>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn build_transient_store_disposer() -> ArtifactDisposal<store::TransientStore<Self::Transient, Self::TransientMutation>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<EquationGraphWindowConfigOwner>()
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<EditorApp<EquationPlayApp>>(
            "✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs", "s.mathematical.equation@1/*#editor", factory, tool, "semio.equation/v1", contract);
        let mut proofs: Vec<_> = EQUATION_TOOL_IDS.iter().map(|tool| proof("EquationCommandJobFactory", *tool, equation_contract()).with_factory_type::<EditorApp<EquationPlayApp>, EquationCommandJobFactory>()).collect();
        proofs.extend(EQUATION_IMPORT_TOOL_IDS.iter().map(|tool| proof("EquationImportJobFactory", *tool, equation_import_contract()).with_factory_type::<EditorApp<EquationPlayApp>, EquationImportJobFactory>()));
        proofs
    }

    /// 📏️ A file arrives as one base64 payload, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {
        if EQUATION_IMPORT_TOOL_IDS.contains(&action) { EQUATION_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<EquationCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, equation_command_maximum_raw_bytes))
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(EquationCommandJobFactory::new(&controller))?;
        registry.register(EquationImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !EQUATION_TOOL_IDS.contains(&original.tool_id.as_str()) && !EQUATION_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Equation command does not match its exact retained tool registration").into());
        }
        let extent = equation_command_extent(&original.command, &original.snapshot).ok_or_else(|| Fault::from("equation-command-capacity"))?;
        let tool_id = original.command.command_id();
        let maximum_raw_bytes = equation_command_maximum_raw_bytes(&original.command);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, EquationCommand::command_id, maximum_raw_bytes, EQUATION_RETAINED_WORK_ITEMS, false, |request| { let operation_context = AppOperationContext {
            app_instance_id: request.app_instance_id,
            parent_document_id: request.parent_document_id.clone(),
            operation_id: request.operation.operation.0,
            generation: request.operation.generation.0,
            canonical_base_revision: request.canonical_base_revision,
            retained: request.retained,
            authoring_seed: request.authoring_seed.clone(),
        }; EquationRetainedCommandWork::new(tool_id, equation_operation_identity(tool_id, &operation_context), extent) })
    }

    /// 🌱️ The derivable `notation`/`results`/`computed` members — see
    /// `crate::genesis_equation_child_pack`.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_equation_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<EquationSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(EquationSnapshot::default())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(equation_io())
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// not a user-facing action).
    fn command_id(command: &EquationCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps a host action id + its staged args onto `EquationCommand`. The React/wgpu shells
    /// still dispatch `{action, args}` while the guest channel is typed-only, and the trait default
    /// refuses EVERY id (`app.command.unsupported`) — without this bridge every Actions-pane row and
    /// every graph gesture died before reaching `handle`. The three block-shaped payloads
    /// (`graph`/`geometry`/`viewport`) are decoded through `semio_framework_value::FromValue::from_value`, the same codec the
    /// typed channel uses, so the shell needs no staging shim.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<EquationCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let text_arg = |keys: &[&str]| keys.iter().find_map(|key| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string));
        fn decode<T: semio_framework_value::FromValue>(action: &str, args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<T, Fault> {
            let value = args.and_then(|value| value.get(key)).cloned().ok_or_else(|| Fault::from(format!("equation {action} requires a '{key}' block")))?;
            semio_framework_value::FromValue::from_value(value).map_err(|error| Fault::from(format!("invalid equation {action} '{key}': {error}")))
        }
        match action {
            "editEquation" => Ok(EquationCommand::EditEquation(edit_equation::EditEquation { graph: decode(action, args, "graph")?, geometry: decode(action, args, "geometry")? })),
            "setAlgorithm" => Ok(EquationCommand::SetAlgorithm(set_algorithm::SetAlgorithm { algorithm: text_arg(&["algorithm", "value"]).unwrap_or_default(), seed: text_arg(&["seed"]) })),
            "setDirected" => Ok(EquationCommand::SetDirected(set_directed::SetDirected {
                directed: args.and_then(|value| value.get("directed").or_else(|| value.get("value"))).and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false),
            })),
            "nodeGraphEdit" => Ok(EquationCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit {
                operations_json: args.and_then(|value| value.get("operations")).map_or_else(|| "[]".into(), |value| value.as_str().map_or_else(|| semio_framework_pack_json::to_json_string(value), str::to_string)),
            })),
            "addNode" => {
                let coordinate = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_f64).ok_or_else(|| Fault::from(format!("equation addNode requires a numeric '{key}'")));
                Ok(EquationCommand::AddNode(add_node::AddNode { x: coordinate("x")?, y: coordinate("y")? }))
            }
            "nodeGraphViewport" => Ok(EquationCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: decode(action, args, "viewport")? })),
            "editPoints" => Ok(EquationCommand::EditPoints(edit_points::EditPoints { geometry: decode(action, args, "geometry")? })),
            "setActiveExample" => Ok(EquationCommand::SetActiveExample(set_active_example::SetActiveExample {
                example_id: text_arg(&["exampleId", "example_id", "id", "value"]).unwrap_or_else(|| crate::examples::demo::ID.into()),
            })),
            "exportDocument" => Ok(EquationCommand::ExportDocument(export_document::ExportDocument { format: text_arg(&["format", "value"]).unwrap_or_else(|| Format::Md.id().into()) })),
            "loadDocumentRequest" => Ok(EquationCommand::LoadDocumentRequest(load_document_request::LoadDocumentRequest {})),
            "importDocumentFile" => Ok(EquationCommand::ImportDocumentFile(import_document_file::ImportDocumentFile {
                name: text_arg(&["name", "filename"]).ok_or_else(|| Fault::from("equation importDocumentFile requires a 'name'"))?,
                payload: text_arg(&["payload", "contents"]).ok_or_else(|| Fault::from("equation importDocumentFile requires a 'payload'"))?,
            })),
            other => Err(Fault::from(format!("equation: unhandled action id {other}"))),
        }
    }

    fn handle(
        command: &EquationCommand,
        doc: &ArtifactView<'_, EquationSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<EquationMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        if let EquationCommand::NodeGraphViewport(payload) = command {
            let view = view_state.ok_or_else(|| Fault::from("equation-graph-window-context-required"))?;
            let mut emit = Emit::default();
            emit.window_config_mutations.push(graph_window::config::addressed(view, EquationGraphWindowConfigMutation::SetCamera(graph_window::config::SetCamera {
                camera: EquationCamera { x: payload.viewport.x, y: payload.viewport.y, zoom: payload.viewport.zoom },
            }))?);
            return Ok(emit);
        }
        match command {
            EquationCommand::ExportDocument(payload) => export_document::handle_in_view(payload, doc.snapshot, view_state),
            EquationCommand::ImportDocumentFile(payload) => import_document_file::handle_in_view(payload, doc.snapshot, view_state),
            _ => command.dispatch(doc, cfg),
        }
    }

    fn interaction_topology(doc: &ArtifactView<'_, EquationSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(artifact_panel::interaction_topology(&doc.snapshot.graph, &doc.snapshot.geometry))
    }

    /// 🎞️ `"result:out"` exports the active algorithm's per-node overlay (topo order/connected
    /// components/SCC group/BFS distance — the port recipe's `computation.equation`-kinded output);
    /// `"artifact:out"` replicates `ArtifactApp::export_media`'s default whole-document-pack behavior
    /// (unreachable once this override exists).
    fn export_media(port: &str, doc: &ArtifactView<'_, EquationSnapshot>) -> Result<Media, MediaError> {
        match port {
            "result:out" => {
                let graph = doc.snapshot.graph.clone();
                let overlay = algorithm_overlay(&graph);
                let overlay_json = semio_framework_pack_json::object(overlay.iter().map(|(id, suffix)| (id.clone(), Value::from(suffix.as_str()))));
                let json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("algorithm".to_string(), Value::from(graph.algorithm.as_str())), ("overlay".to_string(), overlay_json)]));
                Ok(Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Structured { schema: "computation.equation".into(), json } })
            }
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, EquationSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            MATH_PLAY_BODY_ARTIFACT => artifact_panel::render(&doc.snapshot.graph, &doc.snapshot.geometry, artifact_panel::labels(view_state), &semio_plugin::TreeWindows::for_body(view_state, MATH_PLAY_BODY_ARTIFACT)),
            MATH_PLAY_BODY_GRAPH => graph_window::render(&doc.snapshot.graph.clone(), &graph_window::config::current(cfg).cloned().unwrap_or_default().camera, view_state.locale),
            MATH_PLAY_BODY_GEOMETRY => geometry_window::render(&doc.snapshot.geometry.clone(), view_state.locale),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️EquationPlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
///
/// 🚧️ SDK GAP (contract §2.4): `EditorBuilder` has no `.example(...)`/`.workflow(...)` —
/// `PluginBuilder::editor::<E>(def: AppDefinition)` only takes the bare definition, so the old
/// `.example_source(crate::examples::demo::source())` and
/// `.workflow("equation", "Equation", "graph")` calls are dropped here (not silently: noted
/// in the migration report). The subset's own `📚️examples/🎬️demo` facet
/// (`crate::examples::...`, real content, pre-existing) is the modern,
/// role-agnostic replacement surface for example registration.
pub fn create_equation_app() -> semio_plugin::AppDefinition {
    Editor::builder(EQUATION_DIALECT)
        .document(["semio", "equation"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("math-app")
        .mode_def(edit::definition())
        .default_mode_id(edit::MATH_PLAY_MODE_EDIT)
        .window_kind_def(graph_window::definition())
        .window_kind_def(geometry_window::definition())
        .default_layout(edit::layout())
        .panel_tab_def(artifact_panel::definition())
        .interaction(artifact_panel::interaction_definition())
        .window_kind_interactions(graph_window::MATH_PLAY_WINDOW_GRAPH, vec![semio_plugin::InteractionRef::new(artifact_panel::MATH_PLAY_INTERACTION_DOMAIN)])
        .window_kind_interactions(geometry_window::MATH_PLAY_WINDOW_GEOMETRY, vec![semio_plugin::InteractionRef::new(artifact_panel::MATH_PLAY_INTERACTION_DOMAIN)])
        .mutation_command("editEquation", LocalizedLabel::native("Edit Equation", "Gleichung bearbeiten"), "document")
        .mutation_command("setAlgorithm", LocalizedLabel::native("Set Algorithm", "Algorithmus festlegen"), "document")
        .mutation_command("setDirected", LocalizedLabel::native("Set Directed", "Gerichtet festlegen"), "document")
        .mutation("nodeGraphEdit", LocalizedLabel::native("Node Graph Edit", "Knotengraph bearbeiten"))
        .mutation_command("addNode", LocalizedLabel::native("Add Node", "Knoten hinzufügen"), "document")
        .action_with(semio_plugin::ActionDefinition::new("nodeGraphViewport", LocalizedLabel::native("Node Graph Viewport", "Knotengraph-Ansicht"), semio_plugin::ActionKind::View, "camera"))
        .mutation_command("editPoints", LocalizedLabel::native("Edit Points", "Punkte bearbeiten"), "document")
        .app_command("exportDocument", LocalizedLabel::native("Export…", "Exportieren…"), "transfer", semio_plugin::ActionKind::Shell)
        .app_command("loadDocumentRequest", LocalizedLabel::native("Import…", "Importieren…"), "transfer", semio_plugin::ActionKind::Shell)
        .command(semio_plugin::CommandDefinition::bounded_catalog("importDocumentFile", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
        .action_interactive_job("exportDocument", InteractiveJobClassification::Migrated)
        .action_interactive_job("loadDocumentRequest", InteractiveJobClassification::Migrated)
        .action_interactive_job("importDocumentFile", InteractiveJobClassification::Migrated)
        .action_interactive_job("editEquation", InteractiveJobClassification::Migrated)
        .action_interactive_job("setAlgorithm", InteractiveJobClassification::Migrated)
        .action_interactive_job("setDirected", InteractiveJobClassification::Migrated)
        .action_interactive_job("nodeGraphEdit", InteractiveJobClassification::Migrated)
        .action_interactive_job("addNode", InteractiveJobClassification::Migrated)
        .action_interactive_job("nodeGraphViewport", InteractiveJobClassification::Migrated)
        .action_interactive_job("editPoints", InteractiveJobClassification::Migrated)
        .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", semio_plugin::ActionKind::Mutation))
        .action_destructive("setActiveExample")
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .command_args("setActiveExample", vec![
            ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![ActionArgOption::new(crate::examples::demo::ID, crate::examples::demo::label())])
                .required()
                .default_value(&crate::examples::demo::ID),
        ])
        .command_args("exportDocument", vec![
            ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), Format::ALL.into_iter().map(|format| {
                let (english, german) = format.label();
                ActionArgOption::new(format.id(), LocalizedLabel::native(english, german))
            }).collect()).required().default_value(&Format::Md.id()),
        ])
        .command_args("importDocumentFile", ActionArgDef::file_drop(&EQUATION_IMPORT_EXTENSIONS, EQUATION_FILE_RAW_BYTES))
        .command_args("setAlgorithm", vec![
            ActionArgDef::select("algorithm", LocalizedLabel::native("Algorithm", "Algorithmus"), vec![
                ActionArgOption::new("topo", LocalizedLabel::native("Topological Order", "Topologische Ordnung")),
                ActionArgOption::new("components", LocalizedLabel::native("Connected Components", "Zusammenhangskomponenten")),
                ActionArgOption::new("scc", LocalizedLabel::native("Strongly Connected Components", "Starke Zusammenhangskomponenten")),
                ActionArgOption::new("bfs", LocalizedLabel::native("Breadth-First Distances", "Breitensuche-Distanzen")),
            ]).required(),
        ])
        .command_args("setDirected", vec![
            ActionArgDef::toggle("directed", LocalizedLabel::native("Directed", "Gerichtet")).default_value(&true),
        ])
        .command_args("addNode", vec![
            ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&120.0),
            ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&80.0),
        ])
        .action_args("nodeGraphEdit", vec![
            ActionArgDef::json_text("operations", LocalizedLabel::native("Operations", "Operationen"))
                .required()
                .default_value(&EQUATION_DEFAULT_EDIT_OPERATIONS),
        ])
        // WORKFLOWS-END-TO-END-TYPED-PORTS) — `equation_io()` (this file's own `🔖️Io` region) is
        .io(equation_io())
        .action_describe("exportDocument", LocalizedLabel::native("Writes the equation to a downloaded file in the chosen format and names what that format cannot hold.", "Schreibt die Gleichung im gewählten Format in eine heruntergeladene Datei und nennt, was das Format nicht enthalten kann."))
        .action_describe("loadDocumentRequest", LocalizedLabel::native("Opens the host's file picker for a Markdown, Word, HTML, text, LaTeX, MathML, JSON or CSV file to import.", "Öffnet die Dateiauswahl des Hosts für eine Markdown-, Word-, HTML-, Text-, LaTeX-, MathML-, JSON- oder CSV-Datei zum Importieren."))
        .action_describe("importDocumentFile", LocalizedLabel::native("Replaces the parts of the equation a file holds with the file's, as one undoable edit.", "Ersetzt die Teile der Gleichung, die eine Datei enthält, durch die der Datei, als eine rückgängig machbare Bearbeitung."))
        .action_describe("editEquation", LocalizedLabel::native("Applies the supplied graph and point geometry as the concrete node, edge and point changes that differ from the equation; nothing else is touched.", "Wendet den übergebenen Graphen und die Punktgeometrie als die konkreten Knoten-, Kanten- und Punktänderungen an, die von der Gleichung abweichen; sonst wird nichts angefasst."))
        .action_describe("setAlgorithm", LocalizedLabel::native("Chooses the graph algorithm the equation evaluates: topological order, connected components, strongly connected components or breadth-first distances.", "Wählt den Graphalgorithmus, den die Gleichung auswertet: topologische Ordnung, Zusammenhangskomponenten, starke Zusammenhangskomponenten oder Breitensuche-Distanzen."))
        .action_describe("setDirected", LocalizedLabel::native("Sets whether the equation's graph is treated as directed or undirected, which changes every algorithm result.", "Legt fest, ob der Graph der Gleichung gerichtet oder ungerichtet behandelt wird, was jedes Algorithmusergebnis ändert."))
        .action_describe("nodeGraphEdit", LocalizedLabel::native("Applies a JSON list of node-graph rows (move; connect; disconnect; delete) to the equation's graph in one step.", "Wendet eine JSON-Liste von Knotengraph-Zeilen (move; connect; disconnect; delete) in einem Schritt auf den Graphen der Gleichung an."))
        .action_describe("addNode", LocalizedLabel::native("Adds one node to the equation's graph at x, y, named with the first free id.", "Fügt dem Graphen der Gleichung einen Knoten an x, y hinzu, benannt mit der ersten freien Id."))
        .action_describe("editPoints", LocalizedLabel::native("Applies the supplied points as the point repositionings, insertions and removals that differ from the equation's geometry.", "Wendet die übergebenen Punkte als die Punktverschiebungen, -einfügungen und -entfernungen an, die von der Geometrie der Gleichung abweichen."))
        .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole equation document with the bundled demo example; any other example id changes nothing.", "Ersetzt das gesamte Gleichungsdokument durch das mitgelieferte Demo-Beispiel; jede andere Beispiel-Id ändert nichts."))
        .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest
