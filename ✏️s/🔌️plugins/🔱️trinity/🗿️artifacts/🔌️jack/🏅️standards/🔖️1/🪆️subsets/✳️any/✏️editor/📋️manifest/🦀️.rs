//! 📋️ Jack manifest: the app manifest stitch of `create_trinity_jack_app`.

use super::*;
use crate::standards::v1::subsets::any::io::exchange::{GraphFormat, Language};

//#region 🔖️Manifest
/// 🎯️ `create_trinity_jack_app` → `Editor::builder(TRINITY_JACK_DIALECT)…build_definition()`
/// (contract §2.4). The old `.example("nakagin", …)`/`.workflow("trinity", …)` calls are DROPPED,
/// not ported — `EditorBuilder::build_definition()` returns a bare `AppDefinition`, discarding
/// `App.examples` entirely (SDK gap, see this packet's notes file; the subset's own
/// `📚️examples/🎬️demo` facet is the likely intended replacement mechanism).
///
/// ⌨️ `textEdit`/`textSelect` are the query editor's own gesture verbs — the text host sends each
/// keystroke's buffer and caret range — so they stay out of the palette and the Actions rail, where a
/// press carries neither (`textSelect` was refused `missing start`, `textEdit` would have emptied the
/// query). `patchNodes`' `nodeIds` is optional: left empty, the verb renames the selected nodes.
pub fn create_trinity_jack_app() -> semio_plugin::AppDefinition {
    Editor::builder(TRINITY_JACK_DIALECT).document(["semio", "trinity", "jack"])
            .artifact_kind(ArtifactKindSpec {
                id: "graph.trinity".into(),
                label: LocalizedLabel::native("Trinity Graph", "Trinity-Graph"),
                source_format: "trinity.graph".into(),
                component_kind: "trinity".into(),
                dimension: "graph".into(),
                media_capability: semio_plugin::OsMediaCapability::MeshOnly,
                media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Trinity },
                schema: "trinity.graph".into(),
                export_formats: vec![],
                import_formats: vec![],
                    export_stdio_kinds: crate::standards::v1::subsets::any::io::exchange::export_stdio_kinds(),
        import_stdio_kinds: crate::standards::v1::subsets::any::io::exchange::import_stdio_kinds(),
    })
            .icon_id("trinity")
            .mode_def(edit::definition())
            .tool(edit::tools::reorganize::definition())
            .default_mode_id(edit::TRINITY_JACK_MODE_EDIT)
            .window_kind(TRINITY_JACK_PLAY_WINDOW_GRAPH, LocalizedLabel::native("Nakagin Graph", "Nakagin-Graph"), TRINITY_JACK_PLAY_BODY_GRAPH, SemanticSurfaceKind::NodeGraph, "graph-dag")
            .window_kind(TRINITY_JACK_PLAY_WINDOW_EDITOR, LocalizedLabel::native("Jack Query", "Jack-Abfrage"), TRINITY_JACK_PLAY_BODY_EDITOR, SemanticSurfaceKind::TextEditor, "document-jack")
            .window_kind(TRINITY_JACK_PLAY_WINDOW_RESULTS, LocalizedLabel::native("Results", "Ergebnisse"), TRINITY_JACK_PLAY_BODY_RESULTS, SemanticSurfaceKind::Table, "table-2")
            .default_layout(edit::layout())
            .panel_tab(
                FRAMEWORK_PANEL_TAB_ARTIFACT_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
                PanelGroup::Workbench,
                TRINITY_JACK_PLAY_BODY_ARTIFACT,
            )
            .panel_tab(
                FRAMEWORK_PANEL_TAB_CATALOGUE_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
                PanelGroup::Workbench,
                TRINITY_JACK_PLAY_BODY_CATALOGUE,
            )
            .panel_tab(
                FRAMEWORK_PANEL_TAB_INSPECTION_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
                PanelGroup::Details,
                TRINITY_JACK_PLAY_BODY_INSPECTION,
            )
            .mutation_command("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document")
            .action_destructive("deleteSelection")
            .mutation_command("patchNodes", LocalizedLabel::native("Patch Nodes", "Knoten aktualisieren"), "document")
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("runQuery", LocalizedLabel::native("Run Jack Query", "Jack-Abfrage ausführen"), ActionKind::Mutation).with_category("methods"))
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("loadExampleQuery", LocalizedLabel::native("Load Example Query", "Beispielabfrage laden"), ActionKind::Mutation).with_category("open"))
            .mutation_command("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document")
            .action_destructive("setActiveExample")
            .command(semio_plugin::CommandDefinition::bounded_catalog("loadDocumentJson", LocalizedLabel::native("Load Document JSON", "Dokument-JSON laden"), "document", ActionKind::Mutation).with_in_palette(false))
            .action_destructive("loadDocumentJson")
            .view_action("nodeGraphViewport", LocalizedLabel::native("Set Graph Viewport", "Graph-Ansicht festlegen"))
            .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::new("textEdit", LocalizedLabel::native("Edit Jack Query", "Jack-Abfrage bearbeiten"), ActionKind::Mutation, "typography") })
            .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::new("textSelect", LocalizedLabel::native("Select Jack Query Text", "Jack-Abfragetext auswählen"), ActionKind::View, "text-cursor") })
            .command(semio_plugin::CommandDefinition::new("formatDocument", LocalizedLabel::native("Format Jack Query", "Jack-Abfrage formatieren"), "document", "typography", ActionKind::Mutation))
            .action_with(semio_plugin::ActionDefinition::new("setLodMode", LocalizedLabel::native("Set LOD Mode", "LOD-Modus festlegen"), ActionKind::View, "layers"))
            .command(semio_plugin::CommandDefinition::new("exportGraph", LocalizedLabel::native("Export Graph…", "Graph exportieren…"), "transfer", "download", ActionKind::Shell))
            .command_args("exportGraph", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), GraphFormat::ALL.into_iter().map(|format| ActionArgOption::new(format.id(), LocalizedLabel::native(format.label(Language::En), format.label(Language::De)))).collect()).required().default_value(&"json"),
            ])
            .command(semio_plugin::CommandDefinition::new("importGraphRequest", LocalizedLabel::native("Import Graph…", "Graph importieren…"), "transfer", "upload", ActionKind::Shell))
            .command(semio_plugin::CommandDefinition::bounded_catalog("importGraph", LocalizedLabel::native("Import Graph File", "Graphdatei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .command_args("importGraph", ActionArgDef::file_drop(&crate::editor::jack::commands::graph_files::graph_file_extensions().each_ref().map(String::as_str), crate::editor::jack::commands::graph_files::JACK_GRAPH_FILE_RAW_BYTES))
            .action_destructive("importGraph")
            .action_interactive_job("exportGraph", InteractiveJobClassification::Migrated)
            .action_interactive_job("importGraphRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("importGraph", InteractiveJobClassification::Migrated)
            .action_interactive_job("runQuery", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadExampleQuery", InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphViewport", InteractiveJobClassification::Migrated)
            .action_interactive_job("textEdit", InteractiveJobClassification::Migrated)
            .action_interactive_job("textSelect", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLodMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchNodes", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadDocumentJson", InteractiveJobClassification::Migrated)
            .action_interactive_job("formatDocument", InteractiveJobClassification::Migrated)
            .interaction(InteractionDefinition {
                id: "ast".into(),
                label: LocalizedLabel::native("Nodes", "Knoten"),
                granularities: vec![GranularityDefinition { id: "node".into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "circle".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: true, broadcast: true },
            })
            .window_kind_interactions(TRINITY_JACK_PLAY_WINDOW_GRAPH, vec![InteractionRef::new("ast")])
            .window_kind_action_refs(TRINITY_JACK_PLAY_WINDOW_EDITOR, vec!["textEdit".into(), "textSelect".into()])
            .window_kind_action_refs(TRINITY_JACK_PLAY_WINDOW_GRAPH, vec!["nodeGraphViewport".into(), "setLodMode".into()])
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Fixture", "Fixtur"), vec![
                    ActionArgOption::new(crate::examples::demo::ID, crate::examples::demo::label()),
                ]).required(),
            ])
            .command_args("patchNodes", vec![
                ActionArgDef::entity_ids("nodeIds", LocalizedLabel::native("Nodes (empty: selection)", "Knoten (leer: Auswahl)"), "ast", "node"),
                ActionArgDef::select("field", LocalizedLabel::native("Field", "Feld"), vec![ActionArgOption::new("name", LocalizedLabel::native("Name", "Name"))]).required(),
                ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required(),
            ])
            .action_args("runQuery", vec![
                ActionArgDef::text("query", LocalizedLabel::native("Query", "Abfrage")),
                ActionArgDef::text("resultsWindowId", LocalizedLabel::native("Results window ID", "Ergebnisfenster-ID")),
            ])
            .action_args("loadExampleQuery", vec![
                ActionArgDef::select("query", LocalizedLabel::native("Example", "Beispiel"), vec![
                    ActionArgOption::new("MATCH (a:Piece) WHERE a.name = 't_f0_b_c0' OR a.name = 't_f0_b_c1' RETURN a.name", LocalizedLabel::native("Where Or", "Wo-Oder")),
                    ActionArgOption::new("MATCH (a:Piece)-[r:Connection]->(b:Piece) WHERE a.name = 'b' RETURN a, r, b", LocalizedLabel::native("Return Graph", "Graph zurückgeben")),
                    ActionArgOption::new("MATCH (a:Piece) WHERE a.name = 'b' SET a.label = 'demo-label'", LocalizedLabel::native("Set Label", "Label setzen")),
                    ActionArgOption::new("MATCH (a:Piece) WHERE a.name = 'b' SET a.x = 300, a.y = 120", LocalizedLabel::native("Set Position", "Position setzen")),
                    ActionArgOption::new("CREATE (n:Piece)", LocalizedLabel::native("Create Node", "Knoten erstellen")),
                    ActionArgOption::new("MATCH (a:Piece), (b:Piece) WHERE a.name = 'b' AND b.name != 'b' CREATE (a)-[:Connection]->(b)", LocalizedLabel::native("Create Edge", "Kante erstellen")),
                    ActionArgOption::new("MATCH (n:Piece) WHERE n.name = 'b' DELETE n", LocalizedLabel::native("Delete Leaf", "Blatt löschen")),
                    ActionArgOption::new("MERGE (x:Piece)-[:Connection]->(y:Piece)", LocalizedLabel::native("Merge Edge", "Kante zusammenführen")),
                ]).required(),
                ActionArgDef::text("resultsWindowId", LocalizedLabel::native("Results window ID", "Ergebnisfenster-ID")),
            ])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("mod+alt+s", "commitCheckpoint")
            .io(jack_io())
            .action_describe("setLodMode", LocalizedLabel::native("Sets the level of detail the graph window draws the component graph with; only that window's view changes.", "Legt die Detailstufe fest, mit der das Graphfenster den Bauteilgraphen zeichnet; nur die Ansicht dieses Fensters ändert sich."))
            .action_describe("formatDocument", LocalizedLabel::native("Reformats the document's Jack query as one undoable edit; the graph is not changed, and a query that does not parse is left as it is.", "Formatiert die Jack-Abfrage des Dokuments als ein rückgängig machbarer Schritt neu; der Graph ändert sich nicht, eine nicht lesbare Abfrage bleibt wie sie ist."))
            .action_describe("deleteSelection", LocalizedLabel::native("Deletes every selected node of the component graph together with every edge attached to them.", "Löscht alle ausgewählten Knoten des Bauteilgraphen samt aller daran angeschlossenen Kanten."))
            .action_describe("patchNodes", LocalizedLabel::native("Renames the given nodes, or the selected ones when no ids are given; name is the only field a Jack node allows.", "Benennt die angegebenen Knoten um, ohne Ids die ausgewählten; der Name ist das einzige Feld, das ein Jack-Knoten erlaubt."))
            .action_describe("runQuery", LocalizedLabel::native("Runs a Jack graph query (or the document's own query) against the component graph and shows the matches in the given results window; CREATE, SET or DELETE clauses change the graph.", "Führt eine Jack-Graphabfrage (oder die eigene Abfrage des Dokuments) auf dem Bauteilgraphen aus und zeigt die Treffer im angegebenen Ergebnisfenster; CREATE-, SET- oder DELETE-Klauseln ändern den Graphen."))
            .action_describe("loadExampleQuery", LocalizedLabel::native("Makes one of the bundled example queries the document's query, runs it and shows its matches in the given results window.", "Macht eine der mitgelieferten Beispielabfragen zur Abfrage des Dokuments, führt sie aus und zeigt ihre Treffer im angegebenen Ergebnisfenster."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole document with a bundled fixture (the Nakagin capsule tower or the branch chain) and its example query, by example id.", "Ersetzt das gesamte Dokument durch eine mitgelieferte Fixture (den Nakagin Capsule Tower oder die Astkette) samt Beispielabfrage, anhand der Beispiel-Id."))
            .action_describe("loadDocumentJson", LocalizedLabel::native("Replaces the whole component graph with one parsed from the given document JSON; invalid JSON changes nothing.", "Ersetzt den gesamten Bauteilgraphen durch einen, der aus dem angegebenen Dokument-JSON gelesen wird; ungültiges JSON ändert nichts."))
            .action_describe("exportGraph", LocalizedLabel::native("Writes the document as a graph file in the chosen format to a download; JSON, text and GraphML hold the whole document.", "Schreibt das Dokument als Graphdatei im gewählten Format in einen Download; JSON, Text und GraphML enthalten das ganze Dokument."))
            .action_describe("importGraphRequest", LocalizedLabel::native("Opens the host's file picker for a graph file whose graph then replaces the component graph.", "Öffnet die Dateiauswahl des Hosts für eine Graphdatei, deren Graph dann den Bauteilgraphen ersetzt."))
            .action_describe("importGraph", LocalizedLabel::native("Replaces the component graph with the graph of an imported JSON, text or GraphML file, as one undoable edit; a Jack file also sets the query and the root.", "Ersetzt den Bauteilgraphen durch den Graphen einer importierten JSON-, Text- oder GraphML-Datei, als eine rückgängig machbare Änderung; eine Jack-Datei setzt auch Abfrage und Wurzel."))
            .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
            .action_destructive("runQuery")
            .build_definition()
}
//#endregion 🔖️Manifest
