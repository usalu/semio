//! 🎲️ Generation2d editor surface — the `ArtifactEditor` impl (dispatch-only), the aggregated command
//! enum and the manifest stitch (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1).
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, window renders in
//! `🎭️modes/*/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`, view state in
//! `🦀️config.rs`, shared compute in the artifact's own inferences. This file is a routing table: `handle`
//! → `Generation2dCommand::dispatch`, `render` → body-key → node, and a `🔖️Manifest` region that calls
//! one passthrough per node.
#![allow(clippy::result_large_err)]
use semio_s_artifact_procedural_retained_source::export_input;
use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_procedural_2d_editor_commands::add_generation;
use semio_s_artifact_procedural_2d_editor_commands::add_widget;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_down;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_move;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_up;
use semio_s_artifact_procedural_2d_editor_commands::canvas_wheel;
use semio_s_artifact_procedural_2d_editor_commands::connect_media_ports;
use semio_s_artifact_procedural_2d_editor_commands::enter_generate;
use semio_s_artifact_procedural_2d_editor_commands::export_document;
#[cfg(test)]
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_resolve;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick;
use semio_s_artifact_procedural_2d_editor_commands::generation;
use semio_s_artifact_procedural_2d_editor_commands::{import_drawing, import_drawing_request};
use semio_s_artifact_procedural_2d_editor_commands::move_media_node;
use semio_s_artifact_procedural_2d_node_graph_edit as node_graph_edit;
use semio_s_artifact_procedural_2d_editor_commands::node_graph_viewport;
use semio_s_artifact_procedural_2d_editor_commands::remove_generation;
use semio_s_artifact_procedural_2d_editor_commands::remove_widget;
use semio_s_artifact_procedural_2d_editor_commands::rename_generation;
use semio_s_artifact_procedural_2d_editor_commands::reorganize;
use semio_s_artifact_procedural_2d_editor_commands::select_generation;
use semio_s_artifact_procedural_2d_editor_commands::set_active_example;
use semio_s_artifact_procedural_2d_editor_commands::set_contributions;
use semio_s_artifact_procedural_2d_editor_commands::set_eval_outputs;
use semio_s_artifact_procedural_2d_editor_commands::set_show_mode;
use semio_s_artifact_procedural_2d_editor_commands::update_generation_values;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
#[cfg(test)]
use semio_s_artifact_procedural_2d_editor_config::SetShowModeSetting;
use semio_s_artifact_procedural_2d_mode_edit::windows::flow as flow_window;
use semio_s_artifact_procedural_2d_mode_edit::windows::preview as edit_preview;
use semio_s_artifact_procedural_2d_mode_generate::windows::form;
use semio_s_artifact_procedural_2d_mode_generate::windows::generations;
use semio_s_artifact_procedural_2d_mode_generate::windows::preview as generate_preview;
use semio_s_artifact_procedural_2d_mode_edit as edit;
use semio_s_artifact_procedural_2d_mode_generate as generate;
use semio_s_artifact_procedural_2d_editor_panels::catalogue as catalogue_panel;
use semio_s_artifact_procedural_2d_editor_panels::document as document_panel;
use semio_s_artifact_procedural_2d_editor_panels::inspection as inspection_panel;
use semio_s_artifact_procedural_2d_terminology::generation2d_labels;
use semio_s_artifact_procedural_2d_terminology::Generation2dLabels;
use semio_s_artifact_procedural_2d_editor_transient::Generation2dTransient;
use semio_s_artifact_procedural_2d_editor_transient::Generation2dTransientMutation;
use semio_s_artifact_procedural_2d_editor_transient::SetGenerationPreview;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_model::artifact_kind;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_model::GENERATION2D_DIALECT;
use semio_s_artifact_procedural_2d_model::GENERATION_2D_SCHEMA;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_framework_job::{InteractiveJob, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
use semio_os_flow::FlowEvalSession;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::app::InteractionView;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactReservedJob;
use semio_plugin::ArtifactReservedToolInput;
use semio_plugin::ArtifactReservedToolJob;
use semio_plugin::ArtifactReservedToolJobRequest;
use semio_plugin::ArtifactView;
use semio_plugin::CommandDefinition;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DomainTopology;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Effect;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_plugin::InteractionTopology;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::ToolRunJob;
use semio_plugin::ToolRunJobPurpose;
use semio_plugin::ToolRunJobRequest;
use semio_plugin::TopologyNode;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalRunOwner;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick::generation2d_preview_target;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick::generation2d_preview_windows;
use semio_framework_2d_compute::EngineHandles;

pub use semio_s_artifact_procedural_2d_editor_dispatch::*;

#[path = "🧵️retained-commands/🦀️.rs"]
mod retained_commands;
pub use retained_commands::*;

#[path = "🎁️contributions-route/🦀️.rs"]
mod contributions_route;
pub use contributions_route::*;

use semio_s_artifact_procedural_2d_store_preparation::{Generation2dArtifactStorePreparationFactory, Generation2dConfigPreparationFactory};

#[path = "🎞️reserved-import/🦀️.rs"]
mod reserved_import;
use reserved_import::*;

#[path = "🕹️play-app-editor/🦀️.rs"]
mod play_app_editor;
pub use play_app_editor::*;

#[path = "🖱️graph-interaction-and-render/🦀️.rs"]
mod graph_interaction_and_render;
pub use graph_interaction_and_render::*;

#[path = "📤️svg-file/🦀️.rs"]
mod svg_file;
#[path = "📥️drawing-import/🦀️.rs"]
mod drawing_import;
pub use drawing_import::Generation2dDrawingImportJobFactory;
use drawing_import::*;
pub use svg_file::GENERATION2D_SVG_FORMAT;

//#endregion 🔖️Constants

//#region 🔖️Manifest
pub fn create_generation2d_app() -> semio_plugin::AppDefinition {
    let mut definition = Editor::builder(GENERATION2D_DIALECT)
        .document(["semio", "procedural", "2d"])
        .artifact_kind(artifact_kind())
        .icon_id("generation2d")
        .mode_def(edit::definition())
        .mode_def(generate::definition())
        .mode_layout(generate::GENERATION2D_PLAY_MODE_GENERATE, generate::GENERATION2D_PLAY_LAYOUT_GENERATE)
        .default_mode_id(edit::GENERATION2D_PLAY_MODE_EDIT)
        .window_kind_def(flow_window::definition())
        .window_kind_def(edit_preview::definition())
        .window_kind_def(generations::definition())
        .window_kind_def(form::definition())
        .window_kind_def(generate_preview::definition())
        .tool(semio_s_artifact_procedural_2d_preview_eval::preview_eval_tool_definition())
        .default_layout(edit::layout())
        .named_layout(generate::layout())
        .panel_tab_def(document_panel::definition())
        .panel_tab_def(catalogue_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .action_with(categorized_action("nodeGraphEdit", LocalizedLabel::native("Edit Graph", "Graph bearbeiten"), ActionKind::Mutation, "selection"))
        .mutation("moveMediaNode", LocalizedLabel::native("Move Node", "Knoten verschieben"))
        .action_with(categorized_action("addWidget", LocalizedLabel::native("Add Widget", "Element hinzufügen"), ActionKind::Mutation, "create"))
        .mutation_command("removeWidget", LocalizedLabel::native("Remove Widget", "Element entfernen"), "document")
        .action_destructive("removeWidget")
        .mutation_command("connectMediaPorts", LocalizedLabel::native("Connect Ports", "Ports verbinden"), "document")
        .mutation_command("reorganize", LocalizedLabel::native("Reorganize", "Neu anordnen"), "document")
        .mutation_command("addGeneration", LocalizedLabel::native("Add Generation", "Generation hinzufügen"), "document")
        .mutation_command("removeGeneration", LocalizedLabel::native("Remove Generation", "Generation entfernen"), "document")
        .action_destructive("removeGeneration")
        .mutation_command("renameGeneration", LocalizedLabel::native("Rename Generation", "Generation umbenennen"), "document")
        .mutation_command("updateGenerationValues", LocalizedLabel::native("Update Generation Values", "Generationswerte aktualisieren"), "document")
        .action_with(ActionDefinition::new("nodeGraphViewport", LocalizedLabel::native("Set Viewport", "Ansicht festlegen"), ActionKind::View, "camera"))
        .action_with(categorized_action("setShowMode", LocalizedLabel::native("Set Show Mode", "Anzeigemodus festlegen"), ActionKind::View, "mode"))
        .mutation_command("setActiveExample", LocalizedLabel::native("Set Active Example", "Beispiel setzen"), "document")
        .action_with(categorized_action("generate", LocalizedLabel::native("Generate", "Generieren"), ActionKind::View, "actions"))
        .view_action("setEvalOutputs", LocalizedLabel::native("Set Eval Outputs", "Auswertungsausgaben festlegen"))
        .action_with(ActionDefinition::new("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Canvas-Zeiger gedrückt"), ActionKind::View, "mouse-pointer"))
        .action_audience("canvasPointerDown", semio_plugin::CapabilityAudience::Input)
        .action_with(ActionDefinition::new("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Canvas-Zeiger bewegt"), ActionKind::View, "mouse-pointer"))
        .action_audience("canvasPointerMove", semio_plugin::CapabilityAudience::Input)
        .action_with(ActionDefinition::new("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Canvas-Zeiger losgelassen"), ActionKind::View, "mouse-pointer"))
        .action_audience("canvasPointerUp", semio_plugin::CapabilityAudience::Input)
        .view_action("canvasWheel", LocalizedLabel::native("Canvas Wheel", "Canvas-Mausrad"))
        .action_audience("canvasWheel", semio_plugin::CapabilityAudience::Input)
        .view_command("selectGeneration", LocalizedLabel::native("Select Generation", "Generation auswählen"), "document")
        .shell_command("exportDocument", LocalizedLabel::native("Export Drawing", "Zeichnung exportieren"), "transfer")
        .action_interactive_job("exportDocument", InteractiveJobClassification::Migrated)
        .action_destructive("exportDocument")
        .command_args("exportDocument", vec![
            ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), svg_file::export_format_options()).required().default_value(&GENERATION2D_SVG_FORMAT),
        ])
        .keybinding("mod+shift+e", "exportDocument")
        .shell_command("importDrawingRequest", LocalizedLabel::native("Import File…", "Datei importieren…"), "transfer")
        .action_interactive_job("importDrawingRequest", InteractiveJobClassification::Migrated)
        .action_describe("importDrawingRequest", LocalizedLabel::native("Asks for a file: an SVG, DXF, DWG or PDF drawing is added to the generator graph, a JSON or text document replaces the generator.", "Fragt nach einer Datei: eine SVG-, DXF-, DWG- oder PDF-Zeichnung wird in den Generatorgraphen eingefügt, ein JSON- oder Textdokument ersetzt den Generator."))
        .command(migrated_command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("importDrawing", LocalizedLabel::native("Import Picked File", "Gewählte Datei importieren"), "transfer", ActionKind::Mutation).with_args([
            ActionArgDef::text("name", LocalizedLabel::native("File name", "Dateiname")),
            ActionArgDef::text("payload", LocalizedLabel::native("File content", "Dateiinhalt")),
        ]) }))
        .action_interactive_job("importDrawing", InteractiveJobClassification::Migrated)
        .action_describe("importDrawing", LocalizedLabel::native("Adds the drawing of the given SVG, DXF, DWG or PDF file to the generator graph as a new source, or replaces the generator with the given JSON or text document.", "Fügt die Zeichnung der angegebenen SVG-, DXF-, DWG- oder PDF-Datei als neue Quelle in den Generatorgraphen ein oder ersetzt den Generator durch das angegebene JSON- oder Textdokument."))
        .action_describe("exportDocument", LocalizedLabel::native("Writes the drawing the generator evaluates to a downloaded file of the chosen format on the user's machine.", "Schreibt die vom Generator ausgewertete Zeichnung im gewählten Format in eine heruntergeladene Datei auf dem Rechner des Nutzers."))
        .action_interactive_job("nodeGraphEdit", InteractiveJobClassification::Migrated)
        .action_interactive_job("moveMediaNode", InteractiveJobClassification::Migrated)
        .action_interactive_job("addWidget", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeWidget", InteractiveJobClassification::Migrated)
        .action_interactive_job("connectMediaPorts", InteractiveJobClassification::Migrated)
        .action_interactive_job("reorganize", InteractiveJobClassification::Migrated)
        .action_interactive_job("addGeneration", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeGeneration", InteractiveJobClassification::Migrated)
        .action_interactive_job("renameGeneration", InteractiveJobClassification::Migrated)
        .action_interactive_job("updateGenerationValues", InteractiveJobClassification::Migrated)
        .action_interactive_job("nodeGraphViewport", InteractiveJobClassification::Migrated)
        .action_interactive_job("setShowMode", InteractiveJobClassification::Migrated)
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .action_destructive("setActiveExample")
        .action_interactive_job("generate", InteractiveJobClassification::Migrated)
        .action_interactive_job("setEvalOutputs", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasPointerDown", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasPointerMove", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasPointerUp", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasWheel", InteractiveJobClassification::Migrated)
        .action_interactive_job("selectGeneration", InteractiveJobClassification::Migrated)
        .command(migrated_command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("flowEvalTick", LocalizedLabel::native("Evaluate Flow Tick", "Flow-Auswertungsschritt"), "runtime", ActionKind::View) }))
        .command(migrated_command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("flowEvalResolve", LocalizedLabel::native("Resolve Flow Evaluation", "Flow-Auswertung aufnehmen"), "runtime", ActionKind::View) }))
        .command(migrated_command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("flowDrawTextResolve", LocalizedLabel::native("Receive Drawing Text", "Zeichnungstext empfangen"), "runtime", ActionKind::View) }))
        .command(migrated_command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("flowDrawTextScan", LocalizedLabel::native("Find Drawing Text", "Zeichnungstext suchen"), "runtime", ActionKind::View) }))
        .action_interactive_job("flowEvalTick", InteractiveJobClassification::Migrated)
        .action_interactive_job("flowEvalResolve", InteractiveJobClassification::Migrated)
        .action_interactive_job("flowDrawTextResolve", InteractiveJobClassification::Migrated)
        .action_interactive_job("flowDrawTextScan", InteractiveJobClassification::Migrated)
        .command(migrated_command(CommandDefinition {
            in_palette: false,
            ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View).with_args([
                ActionArgDef::text("json", LocalizedLabel::native("Contributions Page", "Beiträge-Seite")),
                ActionArgDef::text("page", LocalizedLabel::native("Page", "Seite")),
                ActionArgDef::text("pageCount", LocalizedLabel::native("Page Count", "Seitenanzahl")),
            ])
        }))
        .action_interactive_job("setContributions", InteractiveJobClassification::Migrated)
        .command_args("removeWidget", vec![ActionArgDef::text("widgetId", LocalizedLabel::native("Widget", "Element")).required()])
        .command_args("connectMediaPorts", vec![
            ActionArgDef::text("sourceNodeId", LocalizedLabel::native("Source node", "Quellknoten")).required(),
            ActionArgDef::text("sourcePortId", LocalizedLabel::native("Source port", "Quellausgang")).required(),
            ActionArgDef::text("targetNodeId", LocalizedLabel::native("Target node", "Zielknoten")).required(),
            ActionArgDef::text("targetPortId", LocalizedLabel::native("Target port", "Zieleingang")),
        ])
        .action_args("addWidget", vec![
            ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![
                ActionArgOption::new("inputSlider", LocalizedLabel::native("Slider", "Schieberegler")),
                ActionArgOption::new("inputNote", LocalizedLabel::native("Note", "Notiz")),
                ActionArgOption::new("neuron", LocalizedLabel::native("Component", "Komponente")),
                ActionArgOption::new("outputPreview", LocalizedLabel::native("Preview", "Vorschau")),
                ActionArgOption::new("outputExport", LocalizedLabel::native("Export", "Export")),
            ]).default_value(&"inputSlider"),
            ActionArgDef::text("neuronKind", LocalizedLabel::native("Operator", "Operator")),
            ActionArgDef::text("format", LocalizedLabel::native("Format", "Format")),
            ActionArgDef::text("action", LocalizedLabel::native("Action", "Aktion")),
            ActionArgDef::number("x", LocalizedLabel::native("X", "X")),
            ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")),
        ])
        .action_args("moveMediaNode", vec![
            ActionArgDef::text("nodeId", LocalizedLabel::native("Node", "Knoten")).required(),
            ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required(),
            ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required(),
        ])
        .command_args("removeGeneration", vec![ActionArgDef::text("id", LocalizedLabel::native("Generation", "Generation")).required()])
        .command_args("renameGeneration", vec![
            ActionArgDef::text("id", LocalizedLabel::native("Generation", "Generation")).required(),
            ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).required(),
        ])
        .command_args("updateGenerationValues", vec![
            ActionArgDef::text("questionId", LocalizedLabel::native("Question", "Frage")).required(),
            ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")).required(),
            ActionArgDef::text("generationId", LocalizedLabel::native("Generation", "Generation")),
            ActionArgDef::index("fieldIndex", LocalizedLabel::native("Field", "Feld")),
        ])
        .command_args("selectGeneration", vec![ActionArgDef::text("id", LocalizedLabel::native("Generation", "Generation"))])
        .action_args("setShowMode", vec![
            ActionArgDef::select("value", LocalizedLabel::native("Show Mode", "Anzeigemodus"), vec![
                ActionArgOption::new("preview", LocalizedLabel::native("Preview", "Vorschau")),
                ActionArgOption::new("wire", LocalizedLabel::native("Wireframe", "Drahtgitter")),
                ActionArgOption::new("generate", LocalizedLabel::native("Generate", "Generieren")),
            ]).required().default_value(&"preview"),
        ])
        .command_args("setActiveExample", vec![ActionArgDef::text("exampleId", LocalizedLabel::native("Example", "Beispiel")).default_value(&semio_s_artifact_procedural_2d_examples::demo::ID)])
        .action_args("setEvalOutputs", vec![ActionArgDef::json_text("outputsJson", LocalizedLabel::native("Outputs", "Ausgaben")).required()])
        .interaction(InteractionDefinition {
            id: "graph".into(),
            label: LocalizedLabel::native("Graph", "Graph"),
            granularities: vec![
                GranularityDefinition { id: "node".into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "circle".into() },
                GranularityDefinition { id: "edge".into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "minus".into() },
                GranularityDefinition { id: "handle".into(), label: LocalizedLabel::native("Handle", "Griff"), icon_id: "move".into() },
            ],
            hierarchy: HierarchyProvider::Topology,
            hover: HoverSpec { transitive: true, ..HoverSpec::default() },
            selection: SelectionSpec {
                modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
                merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
                transitive: false,
                broadcast: true,
            },
        })
        .window_kind_interactions(flow_window::GENERATION2D_PLAY_WINDOW_MAIN, vec![InteractionRef::new("graph")])
        .window_kind_interactions(edit_preview::GENERATION2D_PLAY_WINDOW_PREVIEW, vec![InteractionRef::new("graph")])
        .window_kind_interactions(generate_preview::GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW, vec![InteractionRef::new("graph")])
        .window_kind_action_refs(flow_window::GENERATION2D_PLAY_WINDOW_MAIN, vec!["nodeGraphEdit".into(), "nodeGraphViewport".into()])
        .window_kind_action_refs(edit_preview::GENERATION2D_PLAY_WINDOW_PREVIEW, vec!["canvasPointerDown".into(), "canvasPointerMove".into(), "canvasPointerUp".into(), "canvasWheel".into()])
        .window_kind_action_refs(generate_preview::GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW, vec!["canvasPointerDown".into(), "canvasPointerMove".into(), "canvasPointerUp".into(), "canvasWheel".into()])
        .keybinding("mod+z", "undo")
        .keybinding("mod+shift+z", "redo")
        .config(Generation2dPlayApp::config_spec())
        .io(::semio_framework_async::poll::resolve_ready(generation2d_io()))
        .action_describe("addGeneration", LocalizedLabel::native("Adds a new generation, a named set of input values for the 2D generator, to the generation list and selects it.", "Fügt der Generationsliste eine neue Generation hinzu, einen benannten Satz von Eingabewerten für den 2D-Generator, und wählt sie aus."))
        .action_describe("selectGeneration", LocalizedLabel::native("Selects the generation with the given id, whose input values the generator then evaluates and shows.", "Wählt die Generation mit der angegebenen Id aus, deren Eingabewerte der Generator dann auswertet und zeigt."))
        .action_describe("renameGeneration", LocalizedLabel::native("Renames one generation of the generation list.", "Benennt eine Generation der Generationsliste um."))
        .action_describe("removeGeneration", LocalizedLabel::native("Removes one generation by id from the generation list, with its input values.", "Entfernt eine Generation anhand ihrer Id samt ihrer Eingabewerte aus der Generationsliste."))
        .action_describe("updateGenerationValues", LocalizedLabel::native("Sets the value one input question takes in a generation (the selected one when no id is given) and re-evaluates the result.", "Setzt den Wert, den eine Eingabefrage in einer Generation annimmt (ohne Id in der ausgewählten), und wertet das Ergebnis neu aus."))
        .action_describe("addWidget", LocalizedLabel::native("Adds a new widget of the given kind (an input or an operator of the 2D generator graph) to the canvas.", "Fügt der Fläche ein neues Widget der angegebenen Art hinzu (eine Eingabe oder einen Operator des 2D-Generatorgraphen)."))
        .action_describe("removeWidget", LocalizedLabel::native("Removes one widget by id from the generator graph together with its connections.", "Entfernt ein Widget anhand seiner Id samt seiner Verbindungen aus dem Generatorgraphen."))
        .action_describe("reorganize", LocalizedLabel::native("Lays out every widget of the generator graph automatically from left to right, overwriting their manual positions.", "Ordnet alle Widgets des Generatorgraphen automatisch von links nach rechts an und überschreibt ihre manuellen Positionen."))
        .action_describe("setShowMode", LocalizedLabel::native("Sets what the editor shows, such as the generator graph or the generated result; only the view changes.", "Legt fest, was der Editor zeigt, etwa den Generatorgraphen oder das erzeugte Ergebnis; nur die Ansicht ändert sich."))
        .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole 2D generator with one of the plugin's bundled examples, by example id.", "Ersetzt den gesamten 2D-Generator durch eines der mitgelieferten Beispiele, anhand der Beispiel-Id."))
        .action_describe("moveMediaNode", LocalizedLabel::native("Moves one widget to the canvas position x, y.", "Verschiebt ein Widget an die Position x, y der Fläche."))
        .action_describe("connectMediaPorts", LocalizedLabel::native("Connects an output port of one widget to an input port of another; an incompatible connection changes nothing.", "Verbindet einen Ausgangsport eines Widgets mit einem Eingangsport eines anderen; eine unverträgliche Verbindung ändert nichts."))
        .action_describe("generate", LocalizedLabel::native("Switches the editor to its generate view, which shows the generation list and the result of the selected generation.", "Schaltet den Editor in seine Generieren-Ansicht, die die Generationsliste und das Ergebnis der ausgewählten Generation zeigt."))
        .action_describe("setEvalOutputs", LocalizedLabel::native("Hands the editor evaluated generator outputs (JSON) computed elsewhere so it can show them; the document is not changed.", "Übergibt dem Editor anderswo berechnete Generatorausgaben (JSON), damit er sie zeigt; das Dokument ändert sich nicht."))
        .action_audience("nodeGraphEdit", semio_plugin::CapabilityAudience::Input)
        .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
        .action_destructive("reorganize")
        .build_definition();
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests

//#endregion 🧪️UnitTests

#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod demo_session {
        #[path = "📚️examples/🎬️demo-session/🦀️.rs"]
        mod component;
        pub use component::*;
        #[cfg(test)]
        #[path = "📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
        mod tests;
    }
}
#[path = "🌉️wasm/🦀️.rs"]
pub mod wasm;

#[path="../../../../../../../🫀️foundation/🌊️flow-source/🔢️digest/🦀️.rs"]
mod retained_preview_digest;
