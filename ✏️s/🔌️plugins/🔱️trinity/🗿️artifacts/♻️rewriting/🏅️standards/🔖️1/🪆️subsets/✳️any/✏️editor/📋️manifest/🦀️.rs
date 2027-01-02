//! 📋️ Rewriting manifest: the app manifest stitch of `create_rewriting_app`.

use super::*;
use crate::editor::rewriting::modes::edit;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::preview::run;
use crate::editor::rewriting::retained_document_commands::{REWRITING_BOARD_SELECTION_TOOL_IDS, REWRITING_CHILD_EDIT_TOOL_IDS, REWRITING_DOCUMENT_TOOL_IDS, REWRITING_IMPORT_TOOL_IDS, REWRITING_ORDINAL_SELECTION_TOOL_IDS};
use crate::editor::rewriting::commands::graph_files::{graph_file_extensions, REWRITING_GRAPH_FILE_RAW_BYTES};
use semio_plugin::{CommandDefinition, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, FRAMEWORK_PANEL_TAB_CATALOGUE_ID, FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_s_artifact_stdio_exchange_graph::{GraphFormat, Language};

//#region 🔖️Manifest
/// 🎯️ `create_rewriting_app` → `Editor::builder(TRINITY_REWRITING_DIALECT)…build_definition()` (contract
/// §2.4). The old `.example("label-core", …)`/`.workflow("trinity-rewriting", …)` calls are DROPPED,
/// not ported — same SDK gap `jack`'s `create_trinity_jack_app` doc comment records.
///
/// 🎲️ The Rewriting editor and its shared board input bindings.
pub fn create_rewriting_app() -> semio_plugin::AppDefinition {
    let editor = Editor::builder(TRINITY_REWRITING_DIALECT).document(["semio", "trinity", "rewriting"])
            .artifact_kind(crate::standards::v1::subsets::any::schema::model::artifact_kind())
            .icon_id("trinity-rewriting")
            .mode_def(edit::definition())
            .default_mode_id(edit::TRINITY_REWRITING_MODE_EDIT)
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_BEFORE, LocalizedLabel::native("Before", "Vorher"), TRINITY_REWRITING_PLAY_BODY_BEFORE, SemanticSurfaceKind::Board2d, "git-branch")
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_AFTER, LocalizedLabel::native("After", "Nachher"), TRINITY_REWRITING_PLAY_BODY_AFTER, SemanticSurfaceKind::Board2d, "arrow-right")
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_LHS, LocalizedLabel::native("Rule: find", "Regel: suchen"), TRINITY_REWRITING_PLAY_BODY_LHS, SemanticSurfaceKind::Board2d, "trinity-lhs")
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_RHS, LocalizedLabel::native("Rule: replace", "Regel: ersetzen"), TRINITY_REWRITING_PLAY_BODY_RHS, SemanticSurfaceKind::Board2d, "trinity-rhs")
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_JACK, LocalizedLabel::native("Rule text", "Regeltext"), TRINITY_REWRITING_PLAY_BODY_JACK, SemanticSurfaceKind::TextEditor, "document-jack")
            .window_kind(TRINITY_REWRITING_PLAY_WINDOW_EXPRESSION, LocalizedLabel::native("Expression", "Ausdruck"), TRINITY_REWRITING_PLAY_BODY_EXPRESSION, SemanticSurfaceKind::TextEditor, "pencil")
            .window_kind(
                TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS,
                LocalizedLabel::native("Parameters", "Parameter"),
                TRINITY_REWRITING_PLAY_BODY_PARAMETERS,
                SemanticSurfaceKind::Canvas2d,
                "settings-2",
            )
            .default_layout(edit::layout())
            .panel_tab(
                FRAMEWORK_PANEL_TAB_ARTIFACT_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
                PanelGroup::Workbench,
                TRINITY_REWRITING_PLAY_BODY_ARTIFACT,
            )
            .panel_tab(
                FRAMEWORK_PANEL_TAB_CATALOGUE_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
                PanelGroup::Workbench,
                TRINITY_REWRITING_PLAY_BODY_CATALOGUE,
            )
            .panel_tab(
                FRAMEWORK_PANEL_TAB_INSPECTION_ID,
                LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
                PanelGroup::Details,
                TRINITY_REWRITING_PLAY_BODY_INSPECTION,
            )
            .tool(run::tool_definition())
            .mutation_command("resetRule", LocalizedLabel::native("Reset Rule", "Regel zurücksetzen"), "document")
            .action_destructive("resetRule")
            .mutation_command("setActiveExample", Message::Examples.label(), "document")
            .action_destructive("setActiveExample")
            .mutation_command("patchNodes", LocalizedLabel::native("Patch Nodes", "Knoten aktualisieren"), "document")
            .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("addNode", LocalizedLabel::native("Place Node", "Knoten platzieren"), ActionKind::Mutation).with_category("create") })
            .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("applyBoardEvents", LocalizedLabel::native("Edit Graph", "Graph bearbeiten"), ActionKind::Mutation).with_category("transform") })
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("applyBoardSelection", LocalizedLabel::native("Select Board items", "Board-Elemente auswählen"), ActionKind::View).with_category("selection").with_in_palette(false))
            .action_args("applyBoardSelection", vec![
                ActionArgDef::text("surfaceId", LocalizedLabel::native("Board surface", "Board-Fläche")).hidden().required(),
                ActionArgDef::text("windowId", LocalizedLabel::native("Board window", "Board-Fenster")).hidden().required(),
                ActionArgDef::text("mode", LocalizedLabel::native("Selection mode", "Auswahlmodus")).hidden(),
                ActionArgDef::text_list("ids", LocalizedLabel::native("Selected identifiers", "Ausgewählte Kennungen")).hidden(),
                ActionArgDef::text_list("removedIds", LocalizedLabel::native("Removed identifiers", "Entfernte Kennungen")).hidden(),
                ActionArgDef::any("anchorOrdinals", LocalizedLabel::native("Anchor positions", "Ankerpositionen")).hidden(),
                ActionArgDef::json_text("selectionJson", LocalizedLabel::native("Selection receipt", "Auswahlbeleg")).hidden(),
            ])
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("deleteWorkingSelection", Message::Delete.label(), ActionKind::Mutation).with_category("transform").with_in_palette(false))
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("deleteRuleSelection", Message::Delete.label(), ActionKind::Mutation).with_category("transform").with_in_palette(false))
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("setCamera", LocalizedLabel::native("Set Graph Viewport", "Graph-Ansicht festlegen"), ActionKind::View).with_category("view"))
            .mutation_command("reorganize", LocalizedLabel::native("Reorganize", "Neu anordnen"), "document")
            .action_destructive("reorganize")
            .action_with(semio_plugin::ActionDefinition::new("setLodMode", LocalizedLabel::native("Set LOD Mode", "LOD-Modus festlegen"), ActionKind::View, "layers").with_category("mode"))
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("addWorkingNode", LocalizedLabel::native("Add Node", "Knoten hinzufügen"), ActionKind::Mutation).with_category("create"))
            .command(CommandDefinition::new("exportGraph", LocalizedLabel::native("Export Graph…", "Graph exportieren…"), "transfer", "download", ActionKind::Shell))
            .command(CommandDefinition::new("importGraphRequest", LocalizedLabel::native("Import Graph…", "Graph importieren…"), "transfer", "upload", ActionKind::Shell))
            .command(CommandDefinition::bounded_catalog("importGraph", LocalizedLabel::native("Import Graph File", "Graphdatei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .action_destructive("importGraph");
    let editor = VERBS.iter().fold(editor, |editor, verb| editor.action_with(semio_plugin::ActionDefinition::bounded_catalog(verb.id, verb.message.label(), if verb.mutation { ActionKind::Mutation } else { ActionKind::View }).with_category(verb.category).with_in_palette(!INTERNAL.contains(&verb.id))));
    let editor = REWRITING_DOCUMENT_TOOL_IDS.iter().chain(REWRITING_CHILD_EDIT_TOOL_IDS).chain(REWRITING_IMPORT_TOOL_IDS).chain(REWRITING_ORDINAL_SELECTION_TOOL_IDS).chain(REWRITING_BOARD_SELECTION_TOOL_IDS).chain(&["setCamera", "setLodMode"]).fold(editor, |editor, id| editor.action_interactive_job(*id, semio_plugin::InteractiveJobClassification::Migrated));
    let editor = VERBS.iter().filter_map(|verb| verb.key.map(|key| (key, verb.id))).fold(editor, |editor, (key, id)| editor.keybinding(key, id));
    let editor = SHORTCUTS.iter().fold(editor, |editor, (key, action, name, value)| editor.keybinding_with_args(*key, *action, semio_framework_value::DslValue::object([((*name).to_owned(), semio_framework_value::DslValue::String((*value).to_owned()))])));
    editor
            .interaction(graph_interaction(GRAPH_DOMAIN, LocalizedLabel::native("Graph", "Graph")))
            .interaction(graph_interaction(RULE_DOMAIN, LocalizedLabel::native("Rule", "Regel")))
            .window_kind_interactions(TRINITY_REWRITING_PLAY_WINDOW_BEFORE, vec![InteractionRef::new(GRAPH_DOMAIN)])
            .window_kind_interactions(TRINITY_REWRITING_PLAY_WINDOW_AFTER, vec![InteractionRef::new(GRAPH_DOMAIN)])
            .window_kind_interactions(TRINITY_REWRITING_PLAY_WINDOW_LHS, vec![InteractionRef::new(RULE_DOMAIN)])
            .window_kind_interactions(TRINITY_REWRITING_PLAY_WINDOW_RHS, vec![InteractionRef::new(RULE_DOMAIN)])
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_LHS, ["addRuleNode", "addConnectedNode", "connectSelected", "setRole", "deleteRuleElements", "deleteRuleSelection", "changeKind", "renameVariable", "toggleDirected", "toggleEnsure", "addPort", "applyBoardEvents", "applyBoardSelection", "addNode", "setCamera", "setLodMode"].map(Into::into).into())
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_RHS, ["addRuleNode", "addConnectedNode", "connectSelected", "setRole", "deleteRuleElements", "deleteRuleSelection", "changeKind", "renameVariable", "toggleDirected", "toggleEnsure", "addPort", "applyBoardEvents", "applyBoardSelection", "addNode", "setCamera", "setLodMode"].map(Into::into).into())
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_BEFORE, ["selectMatch", "ruleFromSelection", "applyRewrite", "addWorkingNode", "applyBoardEvents", "applyBoardSelection", "deleteWorkingSelection", "addNode", "setCamera", "setLodMode"].map(Into::into).into())
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_AFTER, ["scrubStep", "cancelPreview", "restartPreview", "applyRewrite", "applyBoardEvents", "setCamera", "setLodMode"].map(Into::into).into())
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_EXPRESSION, ["textEdit", "textSelect", "submit", "revertExpression"].map(Into::into).into())
            .window_kind_action_refs(TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS, ["setStrategy", "setCondition", "editExpression", "setParameter", "addParameter", "removeParameter"].map(Into::into).into())
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", Message::Examples.label(), crate::editor::rewriting::examples::all().into_iter().map(|example| ActionArgOption::new(example.id, example.label)).collect()).required(),
            ])
            .command_args("patchNodes", vec![
                ActionArgDef::entity_ids("nodeIds", LocalizedLabel::native("Nodes (empty: selection)", "Knoten (leer: Auswahl)"), GRAPH_DOMAIN, "node"),
                ActionArgDef::select("field", LocalizedLabel::native("Field", "Feld"), vec![
                    ActionArgOption::new("name", Message::Name.label()),
                    ActionArgOption::new("kind", Message::Kind.label()),
                ]).required(),
                ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required(),
            ])
            .action_args("addWorkingNode", vec![
                ActionArgDef::text("kind", LocalizedLabel::native("Kind (empty: the graph's first node kind)", "Art (leer: erste Knotenart des Graphen)")),
                ActionArgDef::text("name", LocalizedLabel::native("Name (empty: the new id)", "Name (leer: die neue Id)")),
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
            ])
            .command_args("exportGraph", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), GraphFormat::ALL.into_iter().map(|format| ActionArgOption::new(format.id(), LocalizedLabel::native(format.label(Language::En), format.label(Language::De)))).collect()).required().default_value(&"json"),
            ])
            .command_args("importGraph", ActionArgDef::file_drop(&graph_file_extensions().each_ref().map(String::as_str), REWRITING_GRAPH_FILE_RAW_BYTES))
            .action_describe("exportGraph", LocalizedLabel::native("Writes the example graph as a file in the chosen format to a download; JSON, text and GraphML also hold the rule.", "Schreibt den Beispielgraphen als Datei im gewählten Format in einen Download; JSON, Text und GraphML enthalten auch die Regel."))
            .action_describe("importGraphRequest", LocalizedLabel::native("Opens the host's file picker for a graph file whose graph then replaces the example graph.", "Öffnet die Dateiauswahl des Hosts für eine Graphdatei, deren Graph dann den Beispielgraphen ersetzt."))
            .action_describe("importGraph", LocalizedLabel::native("Replaces the rule's example graph with the graph of an imported JSON, text or GraphML file, as one undoable edit.", "Ersetzt den Beispielgraphen der Regel durch den einer importierten JSON-, Text- oder GraphML-Datei, als eine rückgängig machbare Änderung."))
            .action_args("addRuleNode", vec![ActionArgDef::text("kind", Message::Kind.label()), side_argument()])
            .action_args("addConnectedNode", vec![ActionArgDef::text("kind", Message::Kind.label()), side_argument()])
            .action_args("connectSelected", vec![side_argument()])
            .action_args("setRole", vec![options("role", Message::Role, &[("preserve", Message::Preserve), ("delete", Message::Delete), ("create", Message::Create), ("forbid", Message::Forbid)]).required()])
            .action_args("renameVariable", vec![ActionArgDef::text("name", Message::Name.label()).required()])
            .action_args("changeKind", vec![ActionArgDef::text("kind", Message::Kind.label()), options("after", Message::Side, &[("false", Message::KindMatched), ("true", Message::NewKind)])])
            .action_args("addPort", vec![ActionArgDef::text("name", Message::Name.label()).required(), options("direction", Message::Direction, &[("in", Message::PortIn), ("out", Message::PortOut), ("undirected", Message::PortUndirected)])])
            .action_args("removePort", vec![ActionArgDef::text("port", Message::Name.label()).required()])
            .action_args("setPort", vec![
                ActionArgDef::text("port", Message::Name.label()).required(),
                options("field", Message::ChangePort, &[("kind", Message::PortKind), ("newKind", Message::PortNewKind), ("role", Message::Role), ("any", Message::AnyPort), ("free", Message::FreePort)]).required(),
                ActionArgDef::text("value", LocalizedLabel::native("Value (role: preserve, delete or create; any and free: true or false)", "Wert (Rolle: preserve, delete oder create; beliebig und frei: true oder false)")),
            ])
            .action_args("setAssignment", vec![ActionArgDef::text("value", Message::AddAssignment.label()).required()])
            .action_args("removeAssignment", vec![ActionArgDef::text("property", Message::Name.label()).required()])
            .action_args("setCondition", vec![ActionArgDef::text("value", Message::Condition.label()), ActionArgDef::text("group", Message::Forbid.label())])
            .action_args("setStrategy", vec![
                options("field", Message::Strategy, &[("mode", Message::Strategy), ("steps", Message::StepLimitField), ("elements", Message::ElementLimitField), ("matches", Message::MatchLimitField), ("times", Message::TimesField)]).required(),
                ActionArgDef::text("value", LocalizedLabel::native("Value (mode: once, all or exhaustive; repetitions: empty for no limit)", "Wert (Strategie: once, all oder exhaustive; Wiederholungen: leer für unbegrenzt)")),
            ])
            .action_args("setParameter", vec![ActionArgDef::text("name", Message::Name.label()).required(), ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required()])
            .action_args("addParameter", vec![ActionArgDef::text("name", Message::Name.label()).required(), options("kind", Message::Kind, &[("string", Message::TextValue), ("number", Message::NumberValue), ("boolean", Message::SwitchValue)])])
            .action_args("removeParameter", vec![ActionArgDef::text("name", Message::Name.label()).required()])
            .action_args("selectMatch", vec![options("to", Message::Match, &[("next", Message::NextMatch), ("previous", Message::PreviousMatch), ("all", Message::EveryMatch)]).required()])
            .action_args("scrubStep", vec![options("to", Message::NextStep, &[("next", Message::NextStep), ("previous", Message::PreviousStep), ("latest", Message::LatestStep)]).required()])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("mod+alt+s", "commitCheckpoint")
            .io(rewriting_io())
            .action_describe("setLodMode", LocalizedLabel::native("Sets the level of detail the rule's graph window draws with; only that window's view changes.", "Legt die Detailstufe fest, mit der das Graphfenster der Regel zeichnet; nur die Ansicht dieses Fensters ändert sich."))
            .action_describe("patchNodes", LocalizedLabel::native("Sets the name or kind of the given nodes in the rule's example graph.", "Setzt Name oder Art der angegebenen Knoten im Beispielgraphen der Regel."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole rewriting rule with a shipped example, by example id.", "Ersetzt die gesamte Umschreiberegel durch ein mitgeliefertes Beispiel, anhand der Beispiel-Id."))
            .action_describe("resetRule", LocalizedLabel::native("Resets the rewriting rule to the blank default rule.", "Setzt die Umschreiberegel auf die leere Standardregel zurück."))
            .action_describe("reorganize", LocalizedLabel::native("Drops every manual node position of the rule graph so it is laid out automatically again.", "Verwirft alle manuellen Knotenpositionen des Regelgraphen, sodass er wieder automatisch angeordnet wird."))
            .action_describe("addWorkingNode", LocalizedLabel::native("Adds one node to the rule's example graph at x, y, named with the first free id unless a name is given.", "Fügt dem Beispielgraphen der Regel einen Knoten an x, y hinzu, benannt mit der ersten freien Id, sofern kein Name angegeben ist."))
            .action_audience("addNode", semio_plugin::CapabilityAudience::Input)
            .action_audience("applyBoardEvents", semio_plugin::CapabilityAudience::Input)
            .action_audience("applyBoardSelection", semio_plugin::CapabilityAudience::Input)
            .action_audience("deleteWorkingSelection", semio_plugin::CapabilityAudience::Input)
            .action_audience("deleteRuleSelection", semio_plugin::CapabilityAudience::Input)
            .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
            .build_definition()
}

/// 🎚️ An argument chosen from named values.
fn options(id: &str, name: Message, values: &[(&str, Message)]) -> ActionArgDef {
    ActionArgDef::select(id, name.label(), values.iter().map(|(value, message)| ActionArgOption::new(*value, message.label())).collect())
}

/// ↔️ The rule side a drawing verb draws on.
fn side_argument() -> ActionArgDef {
    options("side", Message::Side, &[("left", Message::LeftSide), ("right", Message::RightSide)])
}

/// 🕹️ One flat pick domain.
fn graph_interaction(id: &str, label: LocalizedLabel) -> InteractionDefinition {
    InteractionDefinition {
        id: id.into(),
        label,
        granularities: vec![
            GranularityDefinition { id: "node".into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "circle".into() },
            GranularityDefinition { id: "edge".into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "minus".into() },
            GranularityDefinition { id: "handle".into(), label: LocalizedLabel::native("Port", "Port"), icon_id: "circle".into() },
        ],
        hierarchy: HierarchyProvider::Topology,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: true },
    }
}

/// 🔣️ One rewriting verb of the palette, with its key.
pub struct Verb {
    pub id: &'static str,
    pub message: Message,
    pub mutation: bool,
    pub category: &'static str,
    pub key: Option<&'static str>,
}

const fn verb(id: &'static str, message: Message, mutation: bool, category: &'static str, key: Option<&'static str>) -> Verb {
    Verb { id, message, mutation, category, key }
}

/// 🗂️ Every rewriting verb. Verbs with arguments keep their argument forms; keys cover the gestures without arguments.
pub const VERBS: &[Verb] = &[
    verb("addRuleNode", Message::AddNode, true, "create", Some("shift+n")),
    verb("addConnectedNode", Message::AddConnected, true, "create", Some("shift+e")),
    verb("connectSelected", Message::ConnectSelected, true, "create", Some("shift+w")),
    verb("setRole", Message::Role, true, "transform", None),
    verb("deleteRuleElements", Message::Delete, true, "transform", None),
    verb("renameVariable", Message::Name, true, "transform", None),
    verb("changeKind", Message::Kind, true, "transform", None),
    verb("toggleDirected", Message::Directed, true, "transform", None),
    verb("toggleEnsure", Message::Ensure, true, "transform", None),
    verb("addPort", Message::AddPort, true, "transform", None),
    verb("removePort", Message::RemovePort, true, "transform", None),
    verb("setPort", Message::ChangePort, true, "transform", None),
    verb("setAssignment", Message::AddAssignment, true, "transform", None),
    verb("removeAssignment", Message::RemoveAssignment, true, "transform", None),
    verb("setCondition", Message::Condition, true, "transform", None),
    verb("editExpression", Message::EditExpression, false, "view", None),
    verb("textEdit", Message::Condition, false, "view", None),
    verb("textSelect", Message::Condition, false, "view", None),
    verb("submit", Message::SaveExpression, true, "transform", None),
    verb("revertExpression", Message::RevertExpression, false, "view", None),
    verb("setStrategy", Message::Strategy, true, "settings", None),
    verb("setParameter", Message::Parameters, true, "settings", None),
    verb("addParameter", Message::NewParameter, true, "settings", None),
    verb("removeParameter", Message::RemoveParameter, true, "settings", None),
    verb("ruleFromSelection", Message::RuleFromSelection, true, "create", Some("shift+r")),
    verb("selectMatch", Message::NextMatch, false, "view", None),
    verb("scrubStep", Message::NextStep, false, "view", None),
    verb("cancelPreview", Message::Cancel, false, "view", Some("shift+x")),
    verb("restartPreview", Message::Restart, false, "view", None),
    verb("applyRewrite", Message::Apply, true, "transform", Some("mod+enter")),
];

/// 🙈️ Verbs that only a surface or a panel row can send, because they carry offsets or the ids of what is pointed at.
const INTERNAL: &[&str] = &["textEdit", "textSelect", "editExpression", "deleteRuleElements"];

/// ⌨️ Keys of the verbs that carry one fixed argument: the four roles, the match and the step.
pub const SHORTCUTS: &[(&str, &str, &str, &str)] = &[
    ("shift+p", "setRole", "role", "preserve"),
    ("shift+d", "setRole", "role", "delete"),
    ("shift+c", "setRole", "role", "create"),
    ("shift+f", "setRole", "role", "forbid"),
    ("alt+left", "selectMatch", "to", "previous"),
    ("alt+right", "selectMatch", "to", "next"),
    ("alt+up", "scrubStep", "to", "next"),
    ("alt+down", "scrubStep", "to", "previous"),
];
//#endregion 🔖️Manifest
