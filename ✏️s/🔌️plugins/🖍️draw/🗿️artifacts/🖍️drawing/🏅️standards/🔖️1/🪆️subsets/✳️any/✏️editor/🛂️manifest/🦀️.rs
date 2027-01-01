//! 🛂️ Drawing editor app manifest: the actions, utilities, windows, panels and engagement the drawing editor declares.

use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_GRANULARITY;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_POINT_DOMAIN;
use semio_s_artifact_draw_drawing_editor_interaction::drawing_manifest_action;
use semio_s_artifact_draw_drawing_editor_commands::cycle_selection::{gesture_next, gesture_previous};
use semio_s_artifact_draw_drawing_editor_commands::nudge_selection::{nudge_selection_left, nudge_selection_left_fast, nudge_selection_right, nudge_selection_right_fast, nudge_selection_up, nudge_selection_up_fast, nudge_selection_down, nudge_selection_down_fast};
use semio_s_artifact_draw_drawing_editor_tool::{DrawingGesturePreview, DrawingSession};
use semio_s_artifact_draw_drawing_editor_commands::{import_document, import_image, add_layer, combine_boolean, commit_document, delete_layer, delete_selection, drop_layer_kind, duplicate_layer, engagement_input, engagement_submit, export_document, edit_selection, edit_path, edit_fill, move_layer, patch_layer, patch_layers, set_active_example, set_camera, set_camera_zoom, load_document_json, set_selected_opacity, replace_document, toggle_layer_visible};
use semio_s_artifact_draw_drawing_editor_tool::{canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pointer_move, canvas_pointer_up};
use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas as canvas_window;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::transient::DrawingCanvasWindowTransient;
use semio_s_artifact_draw_drawing_editor_interaction::panels::{catalogue as catalogue_panel, layers as layers_panel, properties as properties_panel};
use semio_s_artifact_draw_drawing_editor_interaction::presence::{DrawingPresence, DrawingPresenceMutation};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework_job_registry::{FixedOperationOwner};
use semio_plugin::app::InteractionView;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::ToolDefinition;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementStatus;
use semio_framework_2d_compute::EngineHandles;
use std::collections::HashMap;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_BODY_COMPOSITE;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_WINDOW_CANVAS;
use semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE;
use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::DRAWING_PLAY_BODY_LAYERS;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::DRAWING_PLAY_BODY_PROPERTIES;
use semio_s_artifact_draw_drawing_editor::{drawing_io};
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_POINT_GRANULARITY;

/// 🛠️ An internal (non-palette) action declaration — the pointer/gesture/inspector-bound vocabulary
/// that is dispatched by the canvas/panels, never surfaced as a standalone command palette entry.
fn drawing_internal_action(id: &str, label: impl Into<LocalizedLabel>, kind: ActionKind) -> semio_plugin::ActionDefinition {
    semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog(id, label, kind) }
}
/// 🎛️ An internal whole-drawing command that the palette never lists.
fn drawing_internal_command(id: &str, label: impl Into<LocalizedLabel>, category: &str, kind: ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog(id, label, category, kind) }
}
/// 🖱️ A raw canvas/engagement input event — the canvas dispatches it, the MCP capability catalog
/// never publishes it (`CapabilityAudience::Input`).
fn drawing_input_event(id: &str, label: impl Into<LocalizedLabel>, kind: ActionKind) -> semio_plugin::ActionDefinition {
    semio_plugin::ActionDefinition::bounded_catalog(id, label, kind).input_event()
}
/// 🗂️ The `kind` argument shared by `addLayer`/`dropLayerKind` — the exact vocabulary
/// `schema::create_layer_by_kind` branches on, so the published JSON Schema enumerates what the
/// guest really accepts instead of leaving an agent to guess "rectangle".
fn drawing_layer_kind_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::select(
        "kind",
        LocalizedLabel::native("Layer Kind", "Ebenenart"),
        vec![
            semio_plugin::ActionArgOption::new("shape:rect", LocalizedLabel::native("Rectangle", "Rechteck")),
            semio_plugin::ActionArgOption::new("shape:ellipse", LocalizedLabel::native("Ellipse", "Ellipse")),
            semio_plugin::ActionArgOption::new("shape:line", LocalizedLabel::native("Line", "Linie")),
            semio_plugin::ActionArgOption::new("shape:polygon", LocalizedLabel::native("Polygon", "Polygon")),
            semio_plugin::ActionArgOption::new("path", LocalizedLabel::native("Path", "Pfad")),
            semio_plugin::ActionArgOption::new("text", LocalizedLabel::native("Text", "Text")),
            semio_plugin::ActionArgOption::new("image", LocalizedLabel::native("Image", "Bild")),
            semio_plugin::ActionArgOption::new("group", LocalizedLabel::native("Group", "Gruppe")),
            semio_plugin::ActionArgOption::new("boolean", LocalizedLabel::native("Boolean", "Boolean")),
            semio_plugin::ActionArgOption::new("trace", LocalizedLabel::native("Trace", "Nachzeichnung")),
        ],
    )
    .default_value(&"path")
}
/// 🆕️ The size and name of a new drawing: a preset of the artboard list, or an own width and height.
fn drawing_new_args() -> Vec<semio_plugin::ActionArgDef> {
    let presets = semio_s_artifact_draw_drawing_geometry::artboards::ARTBOARD_PRESETS
        .iter()
        .map(|preset| semio_plugin::ActionArgOption::new(preset.id, LocalizedLabel::native(preset.en, preset.de)))
        .chain([semio_plugin::ActionArgOption::new("custom", LocalizedLabel::native("Own Size", "Eigene Größe"))])
        .collect();
    vec![
        semio_plugin::ActionArgDef::select("preset", LocalizedLabel::native("Size", "Größe"), presets).default_value(&"square").required(),
        semio_plugin::ActionArgDef::number("width", LocalizedLabel::native("Width (Own Size)", "Breite (eigene Größe)")).default_value(&1024.0),
        semio_plugin::ActionArgDef::number("height", LocalizedLabel::native("Height (Own Size)", "Höhe (eigene Größe)")).default_value(&1024.0),
        semio_plugin::ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")),
    ]
}
/// 🪪️ The `layerId` argument shared by every single-layer verb.
fn drawing_layer_id_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Layer", "Ebene")).required()
}
/// 🪪️ `layerId` of the layer-tree drop union: absent when the drop carries a catalogue `kind`.
fn drawing_optional_layer_id_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Layer", "Ebene"))
}
/// 🗂️ `kind` of the layer-tree drop union: absent when the drop moves a `layerId`.
fn drawing_optional_layer_kind_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::text("kind", LocalizedLabel::native("Layer Kind", "Ebenenart"))
}
/// 🎯️ The layer-tree drop target shared by `moveLayer`/`dropLayerKind`.
fn drawing_target_row_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::text("targetId", LocalizedLabel::native("Target Row", "Zielzeile")).required()
}
/// ↕️ Where a moved/dropped layer lands relative to the target row.
fn drawing_drop_position_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::select(
        "dropPosition",
        LocalizedLabel::native("Drop Position", "Ablageposition"),
        vec![
            semio_plugin::ActionArgOption::new("before", LocalizedLabel::native("Before", "Davor")),
            semio_plugin::ActionArgOption::new("after", LocalizedLabel::native("After", "Danach")),
            semio_plugin::ActionArgOption::new("inside", LocalizedLabel::native("Inside", "Hinein")),
        ],
    )
    .default_value(&"after")
}
/// 🩹️ The patchable layer property vocabulary — the exact `field` arm set of
/// `schema::mutations::drawing_op_for_layer_field`.
fn drawing_layer_field_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::select(
        "field",
        LocalizedLabel::native("Field", "Feld"),
        vec![
            semio_plugin::ActionArgOption::new("name", LocalizedLabel::native("Name", "Name")),
            semio_plugin::ActionArgOption::new("textContent", LocalizedLabel::native("Text Content", "Textinhalt")),
            semio_plugin::ActionArgOption::new("textSize", LocalizedLabel::native("Text Size", "Schriftgröße")),
            semio_plugin::ActionArgOption::new("fontFamily",LocalizedLabel::native("Font Family","Schriftfamilie")),
            semio_plugin::ActionArgOption::new("textAlign",LocalizedLabel::native("Text Alignment","Textausrichtung")),
            semio_plugin::ActionArgOption::new("textBoxWidth",LocalizedLabel::native("Box Width","Rahmenbreite")),
            semio_plugin::ActionArgOption::new("textLineHeight",LocalizedLabel::native("Line Height","Zeilenhöhe")),
            semio_plugin::ActionArgOption::new("textItalic",LocalizedLabel::native("Italic","Kursiv")),
            semio_plugin::ActionArgOption::new("textWeight",LocalizedLabel::native("Weight","Schriftstärke")),
            semio_plugin::ActionArgOption::new("textPathStartOffset",LocalizedLabel::native("Start Offset","Startversatz")),
            semio_plugin::ActionArgOption::new("textPathSide",LocalizedLabel::native("Side of Path","Pfadseite")),
            semio_plugin::ActionArgOption::new("textLetterSpacing",LocalizedLabel::native("Letter Spacing","Zeichenabstand")),
            semio_plugin::ActionArgOption::new("imageKey", LocalizedLabel::native("Image Asset Key", "Bildressourcenschlüssel")),
            semio_plugin::ActionArgOption::new("imageCropX", LocalizedLabel::native("Crop Left", "Zuschnitt links")),
            semio_plugin::ActionArgOption::new("imageCropY", LocalizedLabel::native("Crop Top", "Zuschnitt oben")),
            semio_plugin::ActionArgOption::new("imageCropWidth", LocalizedLabel::native("Crop Width", "Zuschnittbreite")),
            semio_plugin::ActionArgOption::new("imageCropHeight", LocalizedLabel::native("Crop Height", "Zuschnitthöhe")),
            semio_plugin::ActionArgOption::new("imageWidth", LocalizedLabel::native("Image Width", "Bildbreite")),
            semio_plugin::ActionArgOption::new("imageHeight", LocalizedLabel::native("Image Height", "Bildhöhe")),
            semio_plugin::ActionArgOption::new("imageFill", LocalizedLabel::native("Fill Frame", "Rahmen füllen")),
            semio_plugin::ActionArgOption::new("imageReset", LocalizedLabel::native("Reset to Original Size", "Auf Originalgröße zurücksetzen")),
            semio_plugin::ActionArgOption::new("imageProportions", LocalizedLabel::native("Restore Proportions", "Seitenverhältnis wiederherstellen")),
            semio_plugin::ActionArgOption::new("rectX", LocalizedLabel::native("Rectangle X", "Rechteck X")),
            semio_plugin::ActionArgOption::new("rectY", LocalizedLabel::native("Rectangle Y", "Rechteck Y")),
            semio_plugin::ActionArgOption::new("rectWidth", LocalizedLabel::native("Rectangle Width", "Rechteckbreite")),
            semio_plugin::ActionArgOption::new("rectHeight", LocalizedLabel::native("Rectangle Height", "Rechteckhöhe")),
            semio_plugin::ActionArgOption::new("ellipseCx", LocalizedLabel::native("Ellipse Center X", "Ellipsenmittelpunkt X")),
            semio_plugin::ActionArgOption::new("ellipseCy", LocalizedLabel::native("Ellipse Center Y", "Ellipsenmittelpunkt Y")),
            semio_plugin::ActionArgOption::new("ellipseRx", LocalizedLabel::native("Ellipse Radius X", "Ellipsenradius X")),
            semio_plugin::ActionArgOption::new("ellipseRy", LocalizedLabel::native("Ellipse Radius Y", "Ellipsenradius Y")),
            semio_plugin::ActionArgOption::new("circleCx", LocalizedLabel::native("Circle Center X", "Kreismittelpunkt X")),
            semio_plugin::ActionArgOption::new("circleCy", LocalizedLabel::native("Circle Center Y", "Kreismittelpunkt Y")),
            semio_plugin::ActionArgOption::new("circleR", LocalizedLabel::native("Circle Radius", "Kreisradius")),
            semio_plugin::ActionArgOption::new("lineX1", LocalizedLabel::native("Line Start X", "Linienanfang X")),
            semio_plugin::ActionArgOption::new("lineY1", LocalizedLabel::native("Line Start Y", "Linienanfang Y")),
            semio_plugin::ActionArgOption::new("lineX2", LocalizedLabel::native("Line End X", "Linienende X")),
            semio_plugin::ActionArgOption::new("lineY2", LocalizedLabel::native("Line End Y", "Linienende Y")),
            semio_plugin::ActionArgOption::new("polygonX", LocalizedLabel::native("Polygon Point X", "Polygonpunkt X")),
            semio_plugin::ActionArgOption::new("polygonY", LocalizedLabel::native("Polygon Point Y", "Polygonpunkt Y")),
            semio_plugin::ActionArgOption::new("opacity", LocalizedLabel::native("Opacity", "Deckkraft")),
            semio_plugin::ActionArgOption::new("visible", LocalizedLabel::native("Visible", "Sichtbar")),
            semio_plugin::ActionArgOption::new("locked", LocalizedLabel::native("Locked", "Gesperrt")),
            semio_plugin::ActionArgOption::new("blendMode", LocalizedLabel::native("Blend Mode", "Mischmodus")),
            semio_plugin::ActionArgOption::new("booleanOperation", LocalizedLabel::native("Boolean Operation", "Boolean-Operation")),
            semio_plugin::ActionArgOption::new("isolation", LocalizedLabel::native("Isolate Group Blending", "Gruppenmischung isolieren")),
            semio_plugin::ActionArgOption::new("fillRule", LocalizedLabel::native("Fill Rule", "Füllregel")),
            semio_plugin::ActionArgOption::new("fillEnabled", LocalizedLabel::native("Fill Enabled", "Füllung aktiv")),
            semio_plugin::ActionArgOption::new("strokeEnabled", LocalizedLabel::native("Stroke Enabled", "Kontur aktiv")),
            semio_plugin::ActionArgOption::new("strokeColor", LocalizedLabel::native("Stroke Color", "Konturfarbe")),
            semio_plugin::ActionArgOption::new("fillColor", LocalizedLabel::native("Fill Colour", "Füllfarbe")),
            semio_plugin::ActionArgOption::new("strokeCap", LocalizedLabel::native("Line Caps", "Linienenden")),
            semio_plugin::ActionArgOption::new("strokeJoin", LocalizedLabel::native("Line Joins", "Linienverbindungen")),
            semio_plugin::ActionArgOption::new("strokeDash", LocalizedLabel::native("Dash Pattern", "Strichmuster")),
            semio_plugin::ActionArgOption::new("strokeMiterLimit", LocalizedLabel::native("Miter Limit", "Gehrungsgrenze")),
            semio_plugin::ActionArgOption::new("strokeDashOffset", LocalizedLabel::native("Dash Offset", "Strichversatz")),
            semio_plugin::ActionArgOption::new("strokeAlign", LocalizedLabel::native("Stroke Alignment", "Konturausrichtung")),
            semio_plugin::ActionArgOption::new("strokeStartArrow", LocalizedLabel::native("Start Arrowhead", "Pfeilspitze am Anfang")),
            semio_plugin::ActionArgOption::new("strokeEndArrow", LocalizedLabel::native("End Arrowhead", "Pfeilspitze am Ende")),
            semio_plugin::ActionArgOption::new("layerBlur", LocalizedLabel::native("Layer Blur", "Ebenenunschärfe")),
            semio_plugin::ActionArgOption::new("shadowEnabled", LocalizedLabel::native("Drop Shadow", "Schlagschatten")),
            semio_plugin::ActionArgOption::new("shadowColor", LocalizedLabel::native("Shadow Colour", "Schattenfarbe")),
            semio_plugin::ActionArgOption::new("shadowOpacity", LocalizedLabel::native("Shadow Opacity", "Schattendeckkraft")),
            semio_plugin::ActionArgOption::new("shadowOffsetX", LocalizedLabel::native("Shadow Offset X", "Schattenversatz X")),
            semio_plugin::ActionArgOption::new("shadowOffsetY", LocalizedLabel::native("Shadow Offset Y", "Schattenversatz Y")),
            semio_plugin::ActionArgOption::new("shadowBlur", LocalizedLabel::native("Shadow Blur", "Schattenunschärfe")),
            semio_plugin::ActionArgOption::new("maskMode", LocalizedLabel::native("Group Mask", "Gruppenmaske")),
            semio_plugin::ActionArgOption::new("strokeWidth", LocalizedLabel::native("Stroke Width", "Strichstärke")),
            semio_plugin::ActionArgOption::new("transformX", LocalizedLabel::native("Transform X", "Transformation X")),
            semio_plugin::ActionArgOption::new("transformY", LocalizedLabel::native("Transform Y", "Transformation Y")),
            semio_plugin::ActionArgOption::new("transformScaleX", LocalizedLabel::native("Scale X", "Skalierung X")),
            semio_plugin::ActionArgOption::new("transformScaleY", LocalizedLabel::native("Scale Y", "Skalierung Y")),
            semio_plugin::ActionArgOption::new("transformRotation", LocalizedLabel::native("Rotation", "Drehung")),
            semio_plugin::ActionArgOption::new("transformShear", LocalizedLabel::native("Shear", "Scherung")),
            semio_plugin::ActionArgOption::new("rotationDegrees", LocalizedLabel::native("Rotation (°)", "Drehung (°)")),
            semio_plugin::ActionArgOption::new("traceThreshold", LocalizedLabel::native("Trace Threshold", "Schwellenwert")),
            semio_plugin::ActionArgOption::new("traceSimplify", LocalizedLabel::native("Trace Simplify", "Vereinfachung")),
        ],
    )
    .required()
}
/// 🔤️ The patch `value` — one `String` wire field carrying JSON text, so one verb covers bool,
/// number and string properties (see `patch_layer::patch_value_json`).
fn drawing_layer_value_arg() -> semio_plugin::ActionArgDef {
    semio_plugin::ActionArgDef::json_text("value", LocalizedLabel::native("Value", "Wert")).describe(LocalizedLabel::native("JSON text: a quoted string for name/blendMode/fillColor, a number for opacity/strokeWidth/transforms, true/false for visible/locked.", "JSON-Text: eine Zeichenkette in Anführungszeichen für name/blendMode/fillColor, eine Zahl für opacity/strokeWidth/Transformationen, true/false für visible/locked.")).required()
}
/// ⌨️ The arguments a chord passes to `editSelection`.
fn drawing_operation_args(operation: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([("operation".to_string(), semio_framework_value::DslValue::String(operation.to_string()))])
}
/// 🧰️ One canvas utility declaration (id/label/icon reused verbatim from the retired `utilities()` impl).
fn drawing_utility(id: &str, label: impl Into<LocalizedLabel>, icon: &str, group: Option<&str>, category: UtilityCategory) -> UtilityDefinition {
    UtilityDefinition { group: group.map(Into::into), category: Some(category), allows_actions_while_active: true, ..UtilityDefinition::new(id, label, icon) }
}

/// 🖌️ An app-wide authoring tool with its optional shortcut.
fn drawing_tool(id: &str, label: impl Into<LocalizedLabel>, icon: &str, keys: Option<&str>) -> ToolDefinition {
    ToolDefinition { id: id.into(), label: label.into(), icon_id: icon.into(), keys: keys.map(Into::into), run: None }
}
pub fn create_drawing_app() -> semio_plugin::AppDefinition {
    let engagement = WindowEngagement {
        session_active: Some(false),
        options: None,
        input: Some(WindowEngagementInput {
            id: Some("drawing-canvas-engagement".into()),
            value: Some(String::new()),
            placeholder: Some("Layer name".into()),
            on_change: Some(drawing_manifest_action("engagementInput")),
            on_submit: Some(drawing_manifest_action("engagementSubmit")),
            disabled: None,
            on_repeat_last: None,
            on_abort: None,
        }),
        control: None,
        controls: None,
        status: Some(vec![WindowEngagementStatus { id: "drawing-layer-count".into(), text: "0 layers · 0 selected".into() }]),
        possible_engagements: None,
        requested_utility: None,
    };
    let builder = Editor::builder(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT);
    let builder = create_drawing_app_part_1(builder, engagement);
    let builder = create_drawing_app_part_2(builder);
    let builder = create_drawing_app_part_3(builder);
    let builder = create_drawing_app_part_4(builder);
    let builder = create_drawing_app_part_5(builder);
    builder.build_definition()
}

/// 🧱️ The manifest slice 1 of 5 of `create_drawing_app`: its builder calls.
fn create_drawing_app_part_1(builder: semio_plugin::app::EditorBuilder, engagement: WindowEngagement) -> semio_plugin::app::EditorBuilder {
    builder.document(["semio", "drawing"])
            .artifact_kind(semio_s_artifact_draw_drawing_model::artifact_kind())
            .icon_id("drawing")
            .mode("edit", LocalizedLabel::native("Edit", "Bearbeiten"), "pencil")
            .default_mode_id("edit")
            .window_kind_with_engagement(DRAWING_PLAY_WINDOW_CANVAS, LocalizedLabel::native("Canvas", "Leinwand"), DRAWING_PLAY_BODY_COMPOSITE, semio_ui_contract::SurfaceKind::Canvas2d, engagement, "pen-tool")
            .panel_tab_def(layers_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(properties_panel::definition())
            .command(
                semio_plugin::CommandDefinition::bounded_catalog("addLayer", LocalizedLabel::native("Add Layer", "Ebene hinzufügen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native(
                        "Appends a new layer of the given kind (a rectangle, ellipse, line, polygon, freehand path, text, image, group, boolean or trace) to the top of the drawing.",
                        "Fügt der Zeichnung oben eine neue Ebene der angegebenen Art hinzu (Rechteck, Ellipse, Linie, Polygon, Pfad, Text, Bild, Gruppe, Boolean oder Nachzeichnung).",
                    ))
                    .use_when(["draw a rectangle", "add a rectangle", "draw an ellipse or circle", "add a line", "add a polygon", "add a text layer", "add a new layer"])
                    .with_args([drawing_layer_kind_arg()]),
            )
            .action_interactive_job("addLayer", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition { icon_id: "folder-open".into(), ..semio_plugin::CommandDefinition::bounded_catalog("importDocument", LocalizedLabel::native("Import Drawing File", "Zeichnungsdatei importieren"), "transfer", ActionKind::Mutation) }
                    .describe(LocalizedLabel::native(
                        "Replaces the drawing with the contents of an SVG, DXF, DWG, PDF, text or drawing JSON file chosen from disk or dropped on the window; paths, curves, text, layers, colours and line widths stay editable.",
                        "Ersetzt die Zeichnung durch den Inhalt einer von der Festplatte gewählten oder auf das Fenster gezogenen SVG-, DXF-, DWG-, PDF-, Text- oder Zeichnungs-JSON-Datei; Pfade, Kurven, Text, Ebenen, Farben und Linienstärken bleiben bearbeitbar.",
                    ))
                    .use_when(["import a drawing file", "open an svg, dxf, dwg or pdf file", "import a cad drawing", "load a drawing from disk"]),
            )
            .command_args("importDocument", [semio_plugin::ActionArgDef::file_drop(&import_document::IMPORT_EXTENSIONS, import_document::MAX_SOURCE_BYTES as u32), semio_s_artifact_draw_drawing_editor_io_commands::document_stream::file_args()].concat())
            .action_interactive_job("importDocument", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition { in_palette:false, ..semio_plugin::CommandDefinition::bounded_catalog("importImage", LocalizedLabel::native("Import PNG Image","PNG-Bild importieren"), "transfer", ActionKind::Mutation).with_args([semio_plugin::ActionArgDef::media_clipboard(&["image/png","image/jpeg","image/svg+xml"], 33_554_432), semio_s_artifact_draw_drawing_editor_io_commands::image_stream::file_args()].concat()) })
            .action_interactive_job("importImage", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("importImage", LocalizedLabel::native("Adds a PNG, JPEG or SVG file as a new image layer of the drawing; the file comes from the clipboard, a drop or a picker. A photo is stored as its original file without location and camera data.", "Fügt eine PNG-, JPEG- oder SVG-Datei als neue Bildebene in die Zeichnung ein; die Datei kommt aus der Zwischenablage, per Ablegen oder aus einer Dateiauswahl. Ein Foto wird als seine Originaldatei ohne Orts- und Kameradaten gespeichert."))
            .command(
                semio_plugin::CommandDefinition::bounded_catalog("combineBoolean", LocalizedLabel::native("Combine Boolean", "Boolean kombinieren"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native(
                        "Combines two or more existing layers into one boolean layer (union, intersect, subtract or exclude). Defaults to the current selection when no ids are given.",
                        "Verbindet zwei oder mehr vorhandene Ebenen zu einer Boolean-Ebene (Vereinigung, Schnitt, Differenz oder Ausschluss). Ohne Ids wird die aktuelle Auswahl verwendet.",
                    ))
                    .use_when(["union these shapes", "subtract one shape from another", "intersect the selection", "combine shapes"])
                    .with_args([
                        semio_plugin::ActionArgDef::select(
                            "operation",
                            LocalizedLabel::native("Operation", "Operation"),
                            vec![
                                semio_plugin::ActionArgOption::new("union", LocalizedLabel::native("Union", "Vereinigung")),
                                semio_plugin::ActionArgOption::new("intersection", LocalizedLabel::native("Intersect", "Schnitt")),
                                semio_plugin::ActionArgOption::new("difference", LocalizedLabel::native("Subtract", "Differenz")),
                                semio_plugin::ActionArgOption::new("xor", LocalizedLabel::native("Exclude", "Ausschluss")),
                            ],
                        )
                        .default_value(&"union")
                        .required(),
                        semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layer Ids", "Ebenen-Ids")).describe(LocalizedLabel::native("Ids of the layers to combine; empty uses the current selection.", "Ids der zu kombinierenden Ebenen; leer verwendet die aktuelle Auswahl.")),
                    ]),
            )
            .action_interactive_job("combineBoolean", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("editSelection", LocalizedLabel::native("Arrange Selection", "Auswahl anordnen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Arranges the given layers, or the current selection when none are given, in one undoable step: groups or ungroups them, duplicates or deletes them, moves them one step or all the way to the front or back, aligns their edges or centres (two or more layers), or distributes them evenly (three or more), converts shapes to paths, mirrors them or turns them by a quarter, locks or hides them, unlocks or shows every layer, or inverts the selection. Every edited layer must be unlocked; grouping, duplicating, deleting and reordering need layers of one parent group.",
                    "Ordnet die angegebenen Ebenen, oder die aktuelle Auswahl, wenn keine angegeben sind, in einem rückgängig machbaren Schritt an: gruppiert sie oder hebt ihre Gruppierung auf, dupliziert oder löscht sie, verschiebt sie eine Ebene oder ganz nach vorne oder hinten, richtet ihre Kanten oder Mitten aus (ab zwei Ebenen) oder verteilt sie gleichmäßig (ab drei Ebenen), wandelt Formen in Pfade um, spiegelt sie oder dreht sie um eine Vierteldrehung, sperrt oder blendet sie aus, entsperrt oder zeigt alle Ebenen oder kehrt die Auswahl um. Jede bearbeitete Ebene muss entsperrt sein; Gruppieren, Duplizieren, Löschen und Umordnen verlangen Ebenen derselben Gruppe.",
                ))
                .use_when(["group the selected shapes", "ungroup the selection", "duplicate the selection", "delete the selected layers", "bring the selection forward", "send the selection to the back", "align the selected layers", "distribute the selection evenly", "flip the selection", "rotate the selection by 90 degrees", "lock or hide the selection", "unlock or show all layers", "invert the selection", "convert shapes to paths", "make the selected text bold or italic"])
                .with_args(vec![semio_plugin::ActionArgDef::select("operation", LocalizedLabel::native("Operation", "Aktion"), vec![
                    semio_plugin::ActionArgOption::new("group", LocalizedLabel::native("Group", "Gruppieren")),
                    semio_plugin::ActionArgOption::new("duplicate", LocalizedLabel::native("Duplicate", "Duplizieren")),
                    semio_plugin::ActionArgOption::new("delete", LocalizedLabel::native("Delete", "Löschen")),
                    semio_plugin::ActionArgOption::new("ungroup", LocalizedLabel::native("Ungroup", "Gruppierung aufheben")),
                    semio_plugin::ActionArgOption::new("makeClippingMask", LocalizedLabel::native("Make Clipping Mask", "Schnittmaske erstellen")),
                    semio_plugin::ActionArgOption::new("releaseClippingMask", LocalizedLabel::native("Release Clipping Mask", "Schnittmaske zurückwandeln")),
                    semio_plugin::ActionArgOption::new("bringForward", LocalizedLabel::native("Bring Forward", "Eine Ebene nach vorne")),
                    semio_plugin::ActionArgOption::new("sendBackward", LocalizedLabel::native("Send Backward", "Eine Ebene nach hinten")),
                    semio_plugin::ActionArgOption::new("bringToFront", LocalizedLabel::native("Bring to Front", "In den Vordergrund")),
                    semio_plugin::ActionArgOption::new("sendToBack", LocalizedLabel::native("Send to Back", "In den Hintergrund")),
                    semio_plugin::ActionArgOption::new("alignLeft", LocalizedLabel::native("Align Left", "Links ausrichten")),
                    semio_plugin::ActionArgOption::new("alignCenter", LocalizedLabel::native("Align Center", "Horizontal zentrieren")),
                    semio_plugin::ActionArgOption::new("alignRight", LocalizedLabel::native("Align Right", "Rechts ausrichten")),
                    semio_plugin::ActionArgOption::new("alignTop", LocalizedLabel::native("Align Top", "Oben ausrichten")),
                    semio_plugin::ActionArgOption::new("alignMiddle", LocalizedLabel::native("Align Middle", "Vertikal zentrieren")),
                    semio_plugin::ActionArgOption::new("alignBottom", LocalizedLabel::native("Align Bottom", "Unten ausrichten")),
                    semio_plugin::ActionArgOption::new("distributeHorizontal", LocalizedLabel::native("Distribute Horizontally", "Horizontal verteilen")),
                    semio_plugin::ActionArgOption::new("distributeVertical", LocalizedLabel::native("Distribute Vertically", "Vertikal verteilen")),
                    semio_plugin::ActionArgOption::new("toPath", LocalizedLabel::native("Convert to Path", "In Pfad umwandeln")),
                    semio_plugin::ActionArgOption::new("flipHorizontal", LocalizedLabel::native("Flip Horizontal", "Horizontal spiegeln")),
                    semio_plugin::ActionArgOption::new("flipVertical", LocalizedLabel::native("Flip Vertical", "Vertikal spiegeln")),
                    semio_plugin::ActionArgOption::new("rotateLeft90", LocalizedLabel::native("Rotate 90° Left", "90° nach links drehen")),
                    semio_plugin::ActionArgOption::new("rotateRight90", LocalizedLabel::native("Rotate 90° Right", "90° nach rechts drehen")),
                    semio_plugin::ActionArgOption::new("lock", LocalizedLabel::native("Lock", "Sperren")),
                    semio_plugin::ActionArgOption::new("unlockAll", LocalizedLabel::native("Unlock All", "Alle entsperren")),
                    semio_plugin::ActionArgOption::new("hide", LocalizedLabel::native("Hide", "Ausblenden")),
                    semio_plugin::ActionArgOption::new("showAll", LocalizedLabel::native("Show All", "Alle einblenden")),
                    semio_plugin::ActionArgOption::new("invertSelection", LocalizedLabel::native("Invert Selection", "Auswahl umkehren")),
                    semio_plugin::ActionArgOption::new("joinPaths", LocalizedLabel::native("Join Paths", "Pfade verbinden")),
                    semio_plugin::ActionArgOption::new("combinePaths", LocalizedLabel::native("Make Compound Path", "Zusammengesetzten Pfad erstellen")),
                    semio_plugin::ActionArgOption::new("releaseCompound", LocalizedLabel::native("Release Compound Path", "Zusammengesetzten Pfad lösen")),
                    semio_plugin::ActionArgOption::new("attachTextToPath", LocalizedLabel::native("Attach Text to Path", "Text an Pfad binden")),
                    semio_plugin::ActionArgOption::new("detachTextFromPath", LocalizedLabel::native("Detach Text from Path", "Text vom Pfad lösen")),
                    semio_plugin::ActionArgOption::new("toggleBold", LocalizedLabel::native("Bold", "Fett")),
                    semio_plugin::ActionArgOption::new("toggleItalic", LocalizedLabel::native("Italic", "Kursiv")),
                    semio_plugin::ActionArgOption::new("cutPath", LocalizedLabel::native("Cut Path at Anchors", "Pfad an Ankerpunkten schneiden")),
                    semio_plugin::ActionArgOption::new("setX", LocalizedLabel::native("Set X", "X setzen")),
                    semio_plugin::ActionArgOption::new("setY", LocalizedLabel::native("Set Y", "Y setzen")),
                    semio_plugin::ActionArgOption::new("setWidth", LocalizedLabel::native("Set Width", "Breite setzen")),
                    semio_plugin::ActionArgOption::new("setHeight", LocalizedLabel::native("Set Height", "Höhe setzen")),
                    semio_plugin::ActionArgOption::new("setRotation", LocalizedLabel::native("Set Rotation", "Drehung setzen")),
                    semio_plugin::ActionArgOption::new("setSkew", LocalizedLabel::native("Set Skew", "Neigung setzen")),
                    semio_plugin::ActionArgOption::new("spaceHorizontal", LocalizedLabel::native("Space Horizontally", "Horizontal mit Abstand verteilen")),
                    semio_plugin::ActionArgOption::new("spaceVertical", LocalizedLabel::native("Space Vertically", "Vertikal mit Abstand verteilen")),
                    semio_plugin::ActionArgOption::new("alignLeftToArtboard", LocalizedLabel::native("Align Left to Artboard", "Links ausrichten an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignCenterToArtboard", LocalizedLabel::native("Align Center to Artboard", "Horizontal zentrieren an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignRightToArtboard", LocalizedLabel::native("Align Right to Artboard", "Rechts ausrichten an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignTopToArtboard", LocalizedLabel::native("Align Top to Artboard", "Oben ausrichten an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignMiddleToArtboard", LocalizedLabel::native("Align Middle to Artboard", "Vertikal zentrieren an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignBottomToArtboard", LocalizedLabel::native("Align Bottom to Artboard", "Unten ausrichten an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("distributeHorizontalToArtboard", LocalizedLabel::native("Distribute Horizontally to Artboard", "Horizontal verteilen an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("distributeVerticalToArtboard", LocalizedLabel::native("Distribute Vertically to Artboard", "Vertikal verteilen an der Zeichenfläche")),
                    semio_plugin::ActionArgOption::new("alignLeftToKey", LocalizedLabel::native("Align Left to First Selected", "Links ausrichten am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("alignCenterToKey", LocalizedLabel::native("Align Center to First Selected", "Horizontal zentrieren am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("alignRightToKey", LocalizedLabel::native("Align Right to First Selected", "Rechts ausrichten am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("alignTopToKey", LocalizedLabel::native("Align Top to First Selected", "Oben ausrichten am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("alignMiddleToKey", LocalizedLabel::native("Align Middle to First Selected", "Vertikal zentrieren am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("alignBottomToKey", LocalizedLabel::native("Align Bottom to First Selected", "Unten ausrichten am zuerst Gewählten")),
                    semio_plugin::ActionArgOption::new("duplicateAgain", LocalizedLabel::native("Duplicate Again", "Erneut duplizieren")),
                    semio_plugin::ActionArgOption::new("option", LocalizedLabel::native("Change Panel Setting", "Bedienfeldeinstellung ändern")),
                    semio_plugin::ActionArgOption::new("find", LocalizedLabel::native("Select Layers by Name", "Ebenen nach Name wählen")),
                    semio_plugin::ActionArgOption::new("enterGroup", LocalizedLabel::native("Enter Group", "Gruppe betreten")),
                    semio_plugin::ActionArgOption::new("leaveGroup", LocalizedLabel::native("Leave Group", "Gruppe verlassen")),
                    semio_plugin::ActionArgOption::new("searchLayers", LocalizedLabel::native("Search Layers", "Ebenen suchen")),
                    semio_plugin::ActionArgOption::new("renameLayer", LocalizedLabel::native("Rename Layer", "Ebene umbenennen")),
                    semio_plugin::ActionArgOption::new("moveIntoGroup", LocalizedLabel::native("Move into Group", "In Gruppe verschieben")),
                    semio_plugin::ActionArgOption::new("moveOutOfGroup", LocalizedLabel::native("Move out of Group", "Aus Gruppe verschieben")),
                ]).required(), semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")), semio_plugin::ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert"))]))
            .action_interactive_job("editSelection", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("copyStyle", LocalizedLabel::native("Copy Style", "Stil kopieren"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native("Remembers fill, stroke, opacity and blend mode of the first selected layer without changing the document.", "Merkt sich Füllung, Kontur, Deckkraft und Mischmodus der ersten ausgewählten Ebene, ohne das Dokument zu ändern."))
                .use_when(["copy the style", "remember how this layer looks"]))
            .action_interactive_job("copyStyle", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("pasteStyle", LocalizedLabel::native("Paste Style", "Stil einfügen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native("Gives the selected layers the copied fill, stroke, opacity and blend mode in one undoable step.", "Gibt den ausgewählten Ebenen in einem rückgängig machbaren Schritt die kopierte Füllung, Kontur, Deckkraft und den Mischmodus."))
                .use_when(["paste the style", "apply the copied look"]))
            .action_interactive_job("pasteStyle", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("outlineStroke", LocalizedLabel::native("Create Outlines", "In Pfade umwandeln"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Turns the given layers, or the current selection, into paths in one undoable step: text becomes its glyph outlines, a stroke of a path or shape becomes a filled path with the fill kept underneath.",
                    "Wandelt die angegebenen Ebenen, oder die aktuelle Auswahl, in einem rückgängig machbaren Schritt in Pfade um: Text wird zu seinen Zeichenumrissen, die Kontur eines Pfads oder einer Form zu einem gefüllten Pfad mit erhaltener Füllung darunter.",
                ))
                .use_when(["outline the stroke", "convert the stroke to a path", "convert text to outlines"])
                .with_args(vec![semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen"))]))
            .action_interactive_job("outlineStroke", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("flattenBoolean", LocalizedLabel::native("Flatten Boolean", "Boolean reduzieren"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Turns the given Boolean layers, or the selected ones, into ordinary paths with the resolved geometry and removes their operands, in one undoable step.",
                    "Wandelt die angegebenen oder ausgewählten Boolean-Ebenen in einem rückgängig machbaren Schritt in gewöhnliche Pfade mit der berechneten Geometrie um und entfernt ihre Operanden.",
                ))
                .use_when(["flatten the boolean", "expand the boolean shape", "apply the union"])
                .with_args(vec![semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen"))]))
            .action_interactive_job("flattenBoolean", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("offsetPath", LocalizedLabel::native("Offset Path", "Pfad versetzen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Adds a path offset outward (positive distance) or inward (negative distance) from each given or selected path or shape, in one undoable step; open paths only offset outward.",
                    "Fügt zu jedem angegebenen oder ausgewählten Pfad in einem rückgängig machbaren Schritt einen nach außen (positiver Abstand) oder nach innen (negativer Abstand) versetzten Pfad hinzu; offene Pfade lassen sich nur nach außen versetzen.",
                ))
                .use_when(["offset the path", "inset the shape", "grow the outline by a distance"])
                .with_args(vec![
                    semio_plugin::ActionArgDef::number("distance", LocalizedLabel::native("Distance", "Abstand")).default_value(&10.0).required(),
                    semio_plugin::ActionArgDef::select("join", LocalizedLabel::native("Corners", "Ecken"), vec![
                        semio_plugin::ActionArgOption::new("miter", LocalizedLabel::native("Miter", "Gehrung")),
                        semio_plugin::ActionArgOption::new("round", LocalizedLabel::native("Round", "Rund")),
                        semio_plugin::ActionArgOption::new("bevel", LocalizedLabel::native("Bevel", "Fase")),
                    ]).default_value(&"miter").required(),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
                ]))
            .action_interactive_job("offsetPath", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("previewPathOperation", LocalizedLabel::native("Preview Path Operation", "Pfadoperation vorschauen"), "document", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Draws the result of an offset, a Boolean operation or a simplification (distance is its tolerance) over the canvas without editing the document; Escape drops the preview.",
                    "Zeichnet das Ergebnis eines Versatzes, einer Boolean-Operation oder einer Vereinfachung (Abstand ist die Toleranz) über die Zeichenfläche, ohne das Dokument zu ändern; Escape verwirft die Vorschau.",
                ))
                .use_when(["preview the offset", "preview the boolean result", "show the union before applying"])
                .with_args(vec![
                    semio_plugin::ActionArgDef::select("operation", LocalizedLabel::native("Operation", "Operation"), vec![
                        semio_plugin::ActionArgOption::new("offset", LocalizedLabel::native("Offset Path", "Pfad versetzen")),
                        semio_plugin::ActionArgOption::new("union", LocalizedLabel::native("Union", "Vereinigung")),
                        semio_plugin::ActionArgOption::new("difference", LocalizedLabel::native("Subtract", "Abziehen")),
                        semio_plugin::ActionArgOption::new("intersection", LocalizedLabel::native("Intersection", "Schnittmenge")),
                        semio_plugin::ActionArgOption::new("xor", LocalizedLabel::native("Exclude", "Ausschließen")),
                        semio_plugin::ActionArgOption::new("simplify", LocalizedLabel::native("Simplify", "Vereinfachen")),
                    ]).default_value(&"offset").required(),
                    semio_plugin::ActionArgDef::number("distance", LocalizedLabel::native("Distance", "Abstand")),
                    semio_plugin::ActionArgDef::select("join", LocalizedLabel::native("Corners", "Ecken"), vec![
                        semio_plugin::ActionArgOption::new("miter", LocalizedLabel::native("Miter", "Gehrung")),
                        semio_plugin::ActionArgOption::new("round", LocalizedLabel::native("Round", "Rund")),
                        semio_plugin::ActionArgOption::new("bevel", LocalizedLabel::native("Bevel", "Fase")),
                    ]),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
                ]))
            .action_interactive_job("previewPathOperation", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("simplifyPaths", LocalizedLabel::native("Simplify Paths", "Pfade vereinfachen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Refits each given or selected path with fewer segments within the tolerance, keeping corners, in one undoable step.",
                    "Passt jeden angegebenen oder ausgewählten Pfad mit weniger Segmenten innerhalb der Toleranz neu an, erhält Ecken und erfolgt in einem rückgängig machbaren Schritt.",
                ))
                .use_when(["simplify the path", "reduce the number of nodes", "smooth out a freehand line"])
                .with_args(vec![
                    semio_plugin::ActionArgDef::number("tolerance", LocalizedLabel::native("Tolerance", "Toleranz")).default_value(&1.0).required(),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
                ]))
            .action_interactive_job("simplifyPaths", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("editPath", LocalizedLabel::native("Edit Path", "Pfad bearbeiten"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Edits one unlocked path layer's geometry in one undoable step, given as a JSON node edit: moves or deletes chosen anchors and control handles, sets one point's position or coordinate, splits, deletes or converts a segment between line and cubic curve, opens, closes or joins the path at a node, or reverses its direction.",
                    "Bearbeitet die Geometrie einer entsperrten Pfadebene in einem rückgängig machbaren Schritt, angegeben als JSON-Knotenbearbeitung: verschiebt oder löscht gewählte Anker- und Steuerpunkte, setzt die Position oder eine Koordinate eines Punkts, teilt, löscht oder wandelt ein Segment zwischen Linie und kubischer Kurve um, öffnet, schließt oder verbindet den Pfad an einem Knoten oder kehrt seine Richtung um.",
                ))
                .use_when(["move a path node", "drag a bezier handle", "delete path points", "split a path segment", "convert a segment to a curve", "close the path", "reverse the path direction"])
                .with_args([semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Path", "Pfad")).required(), semio_plugin::ActionArgDef::json_text("edit", LocalizedLabel::native("Node Edit", "Knotenbearbeitung")).required()]))
            .action_interactive_job("editPath", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("editFill", LocalizedLabel::native("Edit Fill", "Füllung bearbeiten"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Edits one unlocked layer's fill in one undoable step, given as a JSON fill edit: sets its type (none, solid, linear or radial gradient), a colour or its opacity, a gradient coordinate or stop offset, or adds or removes a gradient stop.",
                    "Bearbeitet die Füllung einer entsperrten Ebene in einem rückgängig machbaren Schritt, angegeben als JSON-Füllungsbearbeitung: setzt ihren Typ (keine, einfarbig, linearer oder radialer Verlauf), eine Farbe oder deren Deckkraft, eine Verlaufskoordinate oder den Versatz eines Farbstopps, oder fügt einen Farbstopp hinzu oder entfernt ihn.",
                ))
                .use_when(["change the fill colour", "make the fill a gradient", "add a gradient stop", "set the fill opacity", "remove the fill"])
                .with_args([semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Layer", "Ebene")).required(), semio_plugin::ActionArgDef::json_text("edit", LocalizedLabel::native("Fill Edit", "Füllungsbearbeitung")).required()]))
            .action_interactive_job("editFill", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("editStrokePaint", LocalizedLabel::native("Edit Stroke Paint", "Konturfarbe bearbeiten"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native("Edits the paint of one unlocked layer's stroke in one undoable step.", "Bearbeitet die Konturfarbe einer entsperrten Ebene in einem rückgängig machbaren Schritt."))
                .use_when(["change the stroke paint", "make the stroke a gradient", "set a stroke pattern"])
                .with_args([semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Layer", "Ebene")).required(), semio_plugin::ActionArgDef::json_text("edit", LocalizedLabel::native("Stroke Paint Edit", "Konturfarbenbearbeitung")).required()]))
            .action_interactive_job("editStrokePaint", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native(
                        "Deletes the selection in one undoable step: the selected layers (a selected group takes its children with it), or, while node editing is armed in the focused canvas window, the selected anchors and handles of the selected paths. Locked or hidden layers refuse the whole deletion.",
                        "Löscht die Auswahl in einem rückgängig machbaren Schritt: die ausgewählten Ebenen (eine ausgewählte Gruppe nimmt ihre Kinder mit) oder, solange im fokussierten Leinwandfenster die Knotenbearbeitung aktiv ist, die ausgewählten Anker und Griffe der ausgewählten Pfade. Gesperrte oder ausgeblendete Ebenen verweigern die ganze Löschung.",
                    ))
                    .use_when(["delete the selected layers", "delete the selected nodes", "remove the selection"]))
            
}

/// 🪵️ The manifest slice 2 of 5 of `create_drawing_app`: its builder calls.
fn create_drawing_app_part_2(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.action_interactive_job("deleteSelection", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionLeft", LocalizedLabel::native("Nudge Left", "Auswahl nach links verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionLeft", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionLeft", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionLeftFast", LocalizedLabel::native("Nudge Left Fast", "Auswahl schnell nach links verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionLeftFast", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionLeftFast", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionRight", LocalizedLabel::native("Nudge Right", "Auswahl nach rechts verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionRight", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionRight", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionRightFast", LocalizedLabel::native("Nudge Right Fast", "Auswahl schnell nach rechts verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionRightFast", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionRightFast", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionUp", LocalizedLabel::native("Nudge Up", "Auswahl nach oben verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionUp", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionUp", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionUpFast", LocalizedLabel::native("Nudge Up Fast", "Auswahl schnell nach oben verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionUpFast", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionUpFast", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionDown", LocalizedLabel::native("Nudge Down", "Auswahl nach unten verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionDown", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionDown", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("nudgeSelectionDownFast", LocalizedLabel::native("Nudge Down Fast", "Auswahl schnell nach unten verschieben"), ActionKind::Mutation).merging_repeats())
            .action_audience("nudgeSelectionDownFast", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("nudgeSelectionDownFast", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("gestureNext", LocalizedLabel::native("Select Next Layer", "Nächste Ebene wählen"), ActionKind::Mutation))
            .action_audience("gestureNext", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("gestureNext", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::bounded_catalog("gesturePrevious", LocalizedLabel::native("Select Previous Layer", "Vorherige Ebene wählen"), ActionKind::Mutation))
            .action_audience("gesturePrevious", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("gesturePrevious", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::bounded_catalog("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native(
                        "Replaces the whole drawing with one of the plugin's declared playground examples, by example id.",
                        "Ersetzt die gesamte Zeichnung durch eines der deklarierten Beispiele des Plugins, anhand der Beispiel-Id.",
                    ))
                    .use_when(["load the demo drawing", "open an example"])
                    .with_args([semio_plugin::ActionArgDef::text("exampleId", LocalizedLabel::native("Example", "Beispiel")).required()]),
            )
            .action_interactive_job("setActiveExample", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition { icon_id: "download".into(), ..semio_plugin::CommandDefinition::bounded_catalog("exportDocument", LocalizedLabel::native("Export Drawing", "Zeichnung exportieren"), "transfer", ActionKind::View) }
                    .describe(LocalizedLabel::native(
                        "Renders the drawing to a downloadable PNG image, vector-painted PDF page, SVG document, DXF or DWG CAD drawing, plain text of its text layers, or the document JSON.",
                        "Rendert die Zeichnung als PNG-Bild, vektorgezeichnete PDF-Seite, SVG-Dokument, DXF- oder DWG-CAD-Zeichnung, Klartext der Textebenen oder das Dokument-JSON in eine herunterladbare Datei.",
                    ))
                    .use_when(["export the document as png", "export the document as pdf", "save this drawing as an svg", "download the drawing"])
                    .with_args([semio_plugin::ActionArgDef::select(
                        "format",
                        LocalizedLabel::native("Format", "Format"),
                        semio_s_artifact_draw_drawing_model::DRAWING_EXPORT_STDIO_KINDS.iter().map(|kind| {
                            let format = kind.trim_start_matches("stdio.");
                            let label = format.to_uppercase();
                            semio_plugin::ActionArgOption::new(format, LocalizedLabel::native(&label, &label))
                        }).collect(),
                    )
                    .default_value(&export_document::DEFAULT_EXPORT_FORMAT),
                    semio_plugin::ActionArgDef {schema:semio_framework::ArgSchema::number(Some(1.0),Some(16384.0),Some(1.0),true),..semio_plugin::ActionArgDef::index("width",LocalizedLabel::native("PNG Width in Pixels","PNG-Breite in Pixeln"))},
                    semio_plugin::ActionArgDef {schema:semio_framework::ArgSchema::number(Some(1.0),Some(16384.0),Some(1.0),true),..semio_plugin::ActionArgDef::index("height",LocalizedLabel::native("PNG Height in Pixels","PNG-Höhe in Pixeln"))},
                    semio_plugin::ActionArgDef {schema:semio_framework::ArgSchema::number(Some(0.01),Some(64.0),None,false),..semio_plugin::ActionArgDef::index("scale",LocalizedLabel::native("PNG Scale (1, 2, 3 or custom)","PNG-Maßstab (1, 2, 3 oder eigener)")).default_value(&1.0)},
                    semio_plugin::ActionArgDef::toggle("transparent",LocalizedLabel::native("Transparent Background (PNG, SVG, PDF)","Transparenter Hintergrund (PNG, SVG, PDF)")).default_value(&true),
                    semio_plugin::ActionArgDef::toggle("selection",LocalizedLabel::native("Selection Only (PNG, SVG, PDF)","Nur Auswahl (PNG, SVG, PDF)")).default_value(&false),
                    semio_plugin::ActionArgDef::toggle("clipboard",LocalizedLabel::native("Copy to Clipboard (SVG, PNG)","In die Zwischenablage kopieren (SVG, PNG)")).default_value(&false)]),
            )
            .action_interactive_job("exportDocument", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("replaceDocument", LocalizedLabel::native("Replace Document", "Dokument ersetzen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Replaces the entire drawing document with a supplied snapshot.", "Ersetzt das gesamte Zeichnungsdokument durch einen übergebenen Snapshot."))
                    .use_when(["replace the whole drawing"]),
            )
            .action_interactive_job("replaceDocument", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("commitDocument", LocalizedLabel::native("Commit Document", "Dokument übernehmen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Commits a supplied snapshot as the drawing's next revision.", "Schreibt einen übergebenen Snapshot als nächste Revision der Zeichnung fest."))
                    .use_when(["commit this document state"]),
            )
            .action_interactive_job("commitDocument", semio_plugin::InteractiveJobClassification::Migrated)
            
}

/// 🔩️ The manifest slice 3 of 5 of `create_drawing_app`: its builder calls.
fn create_drawing_app_part_3(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.command(
                drawing_internal_command("loadDocumentJson", LocalizedLabel::native("Load Document JSON", "Dokument-JSON laden"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Loads a whole drawing document from JSON text.", "Lädt ein vollständiges Zeichnungsdokument aus JSON-Text."))
                    .use_when(["load this drawing from json"])
                    .with_args([semio_plugin::ActionArgDef::json_text("json", LocalizedLabel::native("Document JSON", "Dokument-JSON")).required()]),
            )
            .action_interactive_job("loadDocumentJson", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("setSelectedOpacity", LocalizedLabel::native("Set Selected Opacity", "Deckkraft der Auswahl festlegen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Sets the opacity of every currently selected layer, from 0 (invisible) to 1 (opaque).", "Setzt die Deckkraft aller ausgewählten Ebenen, von 0 (unsichtbar) bis 1 (deckend)."))
                    .use_when(["make the selection half transparent", "change the opacity"])
                    .with_args([semio_plugin::ActionArgDef::slider("value", LocalizedLabel::native("Opacity", "Deckkraft"), 0.0, 1.0).required()]),
            )
            .action_interactive_job("setSelectedOpacity", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("engagementSubmit", LocalizedLabel::native("Engagement Submit", "Eingabe bestätigen"), ActionKind::Mutation))
            .action_interactive_job("engagementSubmit", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("dropLayerKind", LocalizedLabel::native("Drop Layer Kind", "Ebenenart ablegen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Creates a layer of the given kind at a drop target in the layer tree.", "Erzeugt eine Ebene der angegebenen Art an einer Ablagestelle im Ebenenbaum."))
                    .with_args([drawing_layer_kind_arg(), drawing_target_row_arg(), drawing_drop_position_arg()]),
            )
            .action_interactive_job("dropLayerKind", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("moveLayer", LocalizedLabel::native("Move Layer", "Ebene verschieben"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Reorders one layer within the layer tree, before or after a target row or inside a group.", "Ordnet eine Ebene im Ebenenbaum um — vor oder nach einer Zielzeile oder in eine Gruppe hinein."))
                    .use_when(["move a layer up", "reorder the layers", "put this layer in the group"])
                    .with_args([drawing_layer_id_arg(), drawing_target_row_arg(), drawing_drop_position_arg()]),
            )
            .action_interactive_job("moveLayer", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("dropOnLayerTree", LocalizedLabel::native("Drop on Layer Tree", "Auf Ebenenbaum ablegen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("The layer tree's drop: moves the layer named by layerId, or creates a layer of the catalogue kind named by kind, before or after a target row. Exactly one of layerId and kind is given.", "Die Ablage im Ebenenbaum: verschiebt die Ebene layerId oder erzeugt eine Ebene der Katalogart kind vor oder nach einer Zielzeile. Genau eines von layerId und kind wird angegeben."))
                    .with_args([drawing_optional_layer_id_arg(), drawing_optional_layer_kind_arg(), drawing_target_row_arg(), drawing_drop_position_arg()]),
            )
            .action_interactive_job("dropOnLayerTree", semio_plugin::InteractiveJobClassification::Migrated)
            .action_audience("dropOnLayerTree", semio_plugin::CapabilityAudience::Input)
            .command(
                drawing_internal_command("deleteLayer", LocalizedLabel::native("Delete Layer", "Ebene löschen"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Removes one layer from the drawing by id.", "Entfernt eine Ebene anhand ihrer Id aus der Zeichnung."))
                    .use_when(["delete a layer", "remove this shape"])
                    .with_args([drawing_layer_id_arg()]),
            )
            .action_interactive_job("deleteLayer", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("duplicateLayer", LocalizedLabel::native("Duplicate Layer", "Ebene duplizieren"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Copies one layer and inserts the copy next to the original.", "Kopiert eine Ebene und fügt die Kopie neben dem Original ein."))
                    .use_when(["duplicate this layer", "copy the shape"])
                    .with_args([drawing_layer_id_arg()]),
            )
            .action_interactive_job("duplicateLayer", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("toggleLayerVisible", LocalizedLabel::native("Toggle Layer Visible", "Ebenensichtbarkeit umschalten"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Hides or shows the given layers, as the first one is shown or hidden.", "Blendet die angegebenen Ebenen aus oder ein, je nachdem, ob die erste sichtbar oder ausgeblendet ist."))
                    .use_when(["hide this layer", "show the layer again"])
                    .with_args([semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layer Ids", "Ebenen-Ids")).required()]),
            )
            .action_interactive_job("toggleLayerVisible", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("toggleLayerLocked", LocalizedLabel::native("Toggle Layer Lock", "Ebenensperre umschalten"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Locks or unlocks the given layers, as the first one is unlocked or locked.", "Sperrt oder entsperrt die angegebenen Ebenen, je nachdem, ob die erste offen oder gesperrt ist."))
                    .use_when(["lock this layer", "unlock the layer again"])
                    .with_args([semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layer Ids", "Ebenen-Ids")).required()]),
            )
            .action_interactive_job("toggleLayerLocked", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("patchLayer", LocalizedLabel::native("Patch Layer", "Ebene aktualisieren"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native(
                        "Sets one named property of one layer — its name, opacity, visibility, lock, blend mode, boolean operation, fill colour, stroke width, transform or trace parameters.",
                        "Setzt eine benannte Eigenschaft einer Ebene — Name, Deckkraft, Sichtbarkeit, Sperre, Mischmodus, Boolean-Operation, Füllfarbe, Strichstärke, Transformation oder Nachzeichnungsparameter.",
                    ))
                    .use_when(["rename a layer", "change the fill colour", "set the stroke width", "rotate or move a layer", "lock a layer"])
                    .with_args([drawing_layer_id_arg(), drawing_layer_field_arg(), drawing_layer_value_arg()]),
            )
            .action_interactive_job("patchLayer", semio_plugin::InteractiveJobClassification::Migrated)
            .command(
                drawing_internal_command("patchLayers", LocalizedLabel::native("Patch Layers", "Ebenen aktualisieren"), "document", ActionKind::Mutation)
                    .describe(LocalizedLabel::native("Sets the same named property on several layers at once — see Patch Layer for the field vocabulary.", "Setzt dieselbe benannte Eigenschaft auf mehreren Ebenen gleichzeitig — siehe Ebene aktualisieren für die Feldliste."))
                    .use_when(["set the colour of all selected layers", "hide several layers"])
                    .with_args([semio_plugin::ActionArgDef::text_list("layerIds", LocalizedLabel::native("Layer Ids", "Ebenen-Ids")).required(), drawing_layer_field_arg(), drawing_layer_value_arg()]),
            )
            .action_interactive_job("patchLayers", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::new("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand-Zeiger gedrückt"), ActionKind::Mutation, "mouse-pointer").input_event())
            .action_interactive_job("canvasPointerDown", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::new("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand-Zeiger losgelassen"), ActionKind::Mutation, "mouse-pointer").input_event())
            .action_interactive_job("canvasPointerUp", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasDoubleClick", LocalizedLabel::native("Canvas Double Click", "Leinwand-Doppelklick"), ActionKind::Mutation))
            .action_interactive_job("canvasDoubleClick", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasCommitDraft", LocalizedLabel::native("Canvas Commit Draft", "Leinwand-Entwurf übernehmen"), ActionKind::Mutation))
            .action_interactive_job("canvasCommitDraft", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasDraftBackspace", LocalizedLabel::native("Remove Last Anchor or Delete Selection", "Letzten Ankerpunkt entfernen oder Auswahl löschen"), ActionKind::Mutation))
            .action_interactive_job("canvasDraftBackspace", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::new("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand-Zeiger bewegen"), ActionKind::View, "mouse-pointer").input_event())
            .action_interactive_job("canvasPointerMove", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasEscape", LocalizedLabel::native("Canvas Escape", "Leinwand abbrechen"), ActionKind::Mutation))
            
}

/// ⚙️ The manifest slice 4 of 5 of `create_drawing_app`: its builder calls.
fn create_drawing_app_part_4(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.action_interactive_job("canvasEscape", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::new("engagementInput", LocalizedLabel::native("Engagement Input", "Eingabe"), ActionKind::View, "hand").input_event())
            .action_interactive_job("engagementInput", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasViewport", LocalizedLabel::native("Canvas Viewport", "Leinwandansicht"), ActionKind::View))
            .action_interactive_job("canvasViewport", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera") })
            .action_interactive_job("setCamera", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("setCameraZoom", LocalizedLabel::native("Set Camera Zoom", "Kamerazoom festlegen"), ActionKind::View))
            .action_interactive_job("setCameraZoom", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("zoomIn", LocalizedLabel::native("Zoom In", "Vergrößern"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Zooms this canvas window in about its centre.",
                    "Vergrößert dieses Fenster um seine Mitte.",
                ))
                .use_when(["zoom in", "look closer"]))
            .action_interactive_job("zoomIn", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("zoomOut", LocalizedLabel::native("Zoom Out", "Verkleinern"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Zooms this canvas window out about its centre.",
                    "Verkleinert dieses Fenster um seine Mitte.",
                ))
                .use_when(["zoom out"]))
            .action_interactive_job("zoomOut", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("zoomActual", LocalizedLabel::native("Zoom to 100 %", "Auf 100 % zoomen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Shows one document unit per screen pixel.",
                    "Zeigt eine Dokumenteinheit pro Bildschirmpixel.",
                ))
                .use_when(["actual size", "reset zoom"]))
            .action_interactive_job("zoomActual", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("fitArtboard", LocalizedLabel::native("Fit Artboard", "Zeichenfläche einpassen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Frames the whole artboard in this canvas window.",
                    "Passt die ganze Zeichenfläche in dieses Fenster ein.",
                ))
                .use_when(["show the whole page"]))
            .action_interactive_job("fitArtboard", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("fitDrawing", LocalizedLabel::native("Fit Drawing", "Zeichnung einpassen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Frames all visible artwork in this canvas window.",
                    "Passt alle sichtbaren Elemente in dieses Fenster ein.",
                ))
                .use_when(["show everything", "zoom to fit"]))
            .action_interactive_job("fitDrawing", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("fitSelection", LocalizedLabel::native("Fit Selection", "Auswahl einpassen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Frames the selected layers in this canvas window.",
                    "Passt die ausgewählten Ebenen in dieses Fenster ein.",
                ))
                .use_when(["zoom to selection"]))
            .action_interactive_job("fitSelection", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("setGridVisible", LocalizedLabel::native("Show Grid", "Raster anzeigen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Shows or hides the grid in this canvas window.",
                    "Blendet das Raster in diesem Fenster ein oder aus.",
                ))
                .use_when(["show the grid", "hide the grid"]))
            .action_interactive_job("setGridVisible", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("setRulersVisible", LocalizedLabel::native("Show Rulers", "Lineale anzeigen"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Shows or hides the rulers in this canvas window.",
                    "Blendet die Lineale in diesem Fenster ein oder aus.",
                ))
                .use_when(["show rulers", "hide rulers"]))
            .action_interactive_job("setRulersVisible", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("setGridSpacing", LocalizedLabel::native("Set Grid Spacing", "Rasterabstand festlegen"), ActionKind::View))
            .action_interactive_job("setGridSpacing", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("setArtboardSize", LocalizedLabel::native("Set Artboard Size", "Größe der Zeichenfläche festlegen"), ActionKind::Mutation))
            .action_interactive_job("setArtboardSize", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("fitArtboardToDrawing", LocalizedLabel::native("Fit Artboard to Drawing", "Zeichenfläche an Zeichnung anpassen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Sizes the artboard to the visible artwork and moves the artwork to its origin.",
                    "Bemisst die Zeichenfläche nach den sichtbaren Elementen und verschiebt diese an den Ursprung.",
                ))
                .use_when(["trim the artboard", "crop the page to the artwork"]))
            .action_interactive_job("fitArtboardToDrawing", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("newDrawing", LocalizedLabel::native("New Drawing", "Neue Zeichnung"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Creates another drawing of a preset or own size and opens it; the present drawing stays kept.",
                    "Legt eine weitere Zeichnung in einer Vorlagen- oder eigenen Größe an und öffnet sie; die vorhandene Zeichnung bleibt gespeichert.",
                ))
                .use_when(["new drawing", "start another drawing", "open a blank page"])
                .with_args(drawing_new_args()))
            .action_interactive_job("newDrawing", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("newDrawingAnswer", LocalizedLabel::native("New Drawing Answer", "Antwort zur neuen Zeichnung"), ActionKind::Mutation))
            .action_interactive_job("newDrawingAnswer", semio_plugin::InteractiveJobClassification::Migrated)
            .dialog(
                semio_plugin::DialogDefinition::new("newDrawing", LocalizedLabel::native("New Drawing", "Neue Zeichnung"), semio_plugin::ActionRef::new("newDrawing"))
                    .args(drawing_new_args())
                    .submit_label(LocalizedLabel::native("Create", "Erstellen")),
            )
            .command(semio_plugin::CommandDefinition::bounded_catalog("setSnapObjects", LocalizedLabel::native("Snap to Objects", "An Objekten ausrichten"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Turns snapping to object, artboard and path point positions on or off for this canvas window.",
                    "Schaltet das Einrasten an Objekt-, Zeichenflächen- und Pfadpunktpositionen für dieses Fenster ein oder aus.",
                ))
                .use_when(["snap to objects", "turn smart guides off"]))
            .action_interactive_job("setSnapObjects", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("setSnapGrid", LocalizedLabel::native("Snap to Grid", "Am Raster ausrichten"), "view", ActionKind::View)
                .describe(LocalizedLabel::native(
                    "Turns snapping to the grid on or off for this canvas window.",
                    "Schaltet das Einrasten am Raster für dieses Fenster ein oder aus.",
                ))
                .use_when(["snap to the grid"]))
            .action_interactive_job("setSnapGrid", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("editText", LocalizedLabel::native("Edit Text", "Text bearbeiten"), ActionKind::View))
            .action_interactive_job("editText", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("textEditInput", LocalizedLabel::native("Text Input", "Texteingabe"), ActionKind::View))
            .action_interactive_job("textEditInput", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("textEditCommit", LocalizedLabel::native("Commit Text", "Text übernehmen"), ActionKind::Mutation))
            .action_interactive_job("textEditCommit", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("textEditCancel", LocalizedLabel::native("Cancel Text Editing", "Textbearbeitung abbrechen"), ActionKind::View))
            .action_interactive_job("textEditCancel", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("setToolOption", LocalizedLabel::native("Set Shape Option", "Formoption festlegen"), ActionKind::View))
            .action_interactive_job("setToolOption", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("erasePaths", LocalizedLabel::native("Erase Paths", "Pfade radieren"), ActionKind::Mutation))
            .action_interactive_job("erasePaths", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("setKeepToolActive", LocalizedLabel::native("Keep Tool Active", "Werkzeug beibehalten"), ActionKind::View))
            .action_interactive_job("setKeepToolActive", semio_plugin::InteractiveJobClassification::Migrated)
            .action_audience("dropLayerKind", semio_plugin::CapabilityAudience::Agent)
            .action_destructive("deleteLayer")
            .action_destructive("replaceDocument")
            .action_destructive("loadDocumentJson")
            .action_destructive("setActiveExample")
            .action_destructive("commitDocument")
            .action_destructive("exportDocument")
            .action_destructive("importDocument")
            .action_destructive("deleteSelection")
            .utility(drawing_utility("selectLasso", LocalizedLabel::native("Lasso Select", "Lasso-Auswahl"), "lasso", Some("Select"), UtilityCategory::Selection))
            .utility(UtilityDefinition { keys: Some("v".into()), ..drawing_utility("selectDirect", LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer-2", Some("Select"), UtilityCategory::Selection) })
            .utility(UtilityDefinition { keys: Some("a".into()), ..drawing_utility("editNodes", LocalizedLabel::native("Edit Nodes", "Knoten bearbeiten"), "spline", Some("Select"), UtilityCategory::Selection) })
            .tool(drawing_tool("pen", LocalizedLabel::native("Pen", "Stift"), "pen-tool", Some("p")))
            .tool(drawing_tool("pencil", LocalizedLabel::native("Pencil", "Bleistift"), "pencil", Some("b")))
            .tool(drawing_tool("brush", LocalizedLabel::native("Brush", "Pinsel"), "paintbrush", Some("k")))
            .tool(drawing_tool("eraser", LocalizedLabel::native("Eraser", "Radierer"), "eraser", Some("e")))
            .tool(drawing_tool("text", LocalizedLabel::native("Text", "Text"), "type", Some("t")))
            .tool(drawing_tool("shapeRect", LocalizedLabel::native("Rectangle", "Rechteck"), "rectangle-tool", Some("r")))
            .tool(drawing_tool("shapeRoundedRect", LocalizedLabel::native("Rounded Rectangle", "Abgerundetes Rechteck"), "square", None))
            .tool(drawing_tool("shapeEllipse", LocalizedLabel::native("Ellipse", "Ellipse"), "circle", Some("o")))
            .tool(drawing_tool("shapeLine", LocalizedLabel::native("Line", "Linie"), "minus", Some("l")))
            .tool(drawing_tool("shapePolygon", LocalizedLabel::native("Polygon", "Polygon"), "hexagon", None))
            .tool(drawing_tool("shapeRegularPolygon", LocalizedLabel::native("Regular Polygon", "Regelmäßiges Vieleck"), "hexagon", None))
            .tool(drawing_tool("shapeStar", LocalizedLabel::native("Star", "Stern"), "star", None))
            .tool(drawing_tool("shapeArc", LocalizedLabel::native("Arc", "Bogen"), "arc", None))
            .tool(drawing_tool("shapeSpiral", LocalizedLabel::native("Spiral", "Spirale"), "spiral", None))
            .tool(drawing_tool("trace", LocalizedLabel::native("Trace", "Nachzeichnen"), "scan-line", None))
            .utility(UtilityDefinition { keys: Some("i".into()), ..drawing_utility("eyedropper", LocalizedLabel::native("Eyedropper", "Pipette"), "pipette", None, UtilityCategory::Utilities) })
            .utility(drawing_utility("transformMove", LocalizedLabel::native("Pan", "Verschieben"), "move", Some("View"), UtilityCategory::Utilities))
            .utility_group("Select", LocalizedLabel::native("Select", "Auswählen"))
            .utility_group("View", LocalizedLabel::native("View", "Ansicht"))
            .mode_tools("edit", semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.iter().copied().map(Into::into).collect())
            .window_kind_utilities(DRAWING_PLAY_WINDOW_CANVAS, vec!["selectDirect".into(), "selectLasso".into(), "editNodes".into(), "eyedropper".into(), "transformMove".into()])
            .interaction(InteractionDefinition {
                id: DRAWING_INTERACTION_DOMAIN.into(),
                label: LocalizedLabel::native("Strokes", "Striche"),
                granularities: vec![GranularityDefinition { id: DRAWING_INTERACTION_GRANULARITY.into(), label: LocalizedLabel::native("Stroke", "Strich"), icon_id: "pen-tool".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
                    transitive: false,
                    broadcast: true,
                },
            })
            .interaction(InteractionDefinition {
                id:DRAWING_POINT_DOMAIN.into(),
                label:LocalizedLabel::native("Path Points","Pfadpunkte"),
                granularities:vec![GranularityDefinition {id:DRAWING_POINT_GRANULARITY.into(),label:LocalizedLabel::native("Point","Punkt"),icon_id:"spline".into()}],
                hierarchy:HierarchyProvider::Topology,
                hover:HoverSpec::default(),
                selection:SelectionSpec {modes:vec![SelectionMode::Multiple],methods:vec![SelectionMethod::Pick],merges:vec![MergeMode::Replace,MergeMode::Additive,MergeMode::Subtractive,MergeMode::Invertive],transitive:false,broadcast:true},
            })
            .interaction(InteractionDefinition {
                id:semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN.into(),
                label:LocalizedLabel::native("Panel Settings","Bedienfeldeinstellungen"),
                granularities:vec![GranularityDefinition {id:semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_GRANULARITY.into(),label:LocalizedLabel::native("Setting","Einstellung"),icon_id:"settings".into()}],
                hierarchy:HierarchyProvider::Flat,
                hover:HoverSpec::default(),
                selection:SelectionSpec {modes:vec![SelectionMode::Multiple],methods:vec![SelectionMethod::Pick],merges:vec![MergeMode::Replace],transitive:false,broadcast:false},
            })
            .window_kind_interactions(DRAWING_PLAY_WINDOW_CANVAS, vec![InteractionRef::new(DRAWING_INTERACTION_DOMAIN),InteractionRef::new(DRAWING_POINT_DOMAIN),InteractionRef::new(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN)])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("mod+alt+n", "newDrawing")
            .keybinding("escape", "canvasEscape")
            .keybinding("mod+shift+a", "clearSelection")
            .keybinding("mod+alt+a", "clearSelection")
            .keybinding_with_args("mod+alt+]", "editSelection", drawing_operation_args("bringToFront"))
            .keybinding_with_args("mod+alt+[", "editSelection", drawing_operation_args("sendToBack"))
            .keybinding_with_args("mod+alt+shift+l", "editSelection", drawing_operation_args("unlockAll"))
            .keybinding_with_args("mod+alt+shift+h", "editSelection", drawing_operation_args("showAll"))
            .keybinding("mod+u", "setSnapObjects")
            .keybinding("mod+shift+u", "setSnapGrid")
            .keybinding_with_args("mod+g", "editSelection", drawing_operation_args("group"))
            .keybinding_with_args("mod+shift+g", "editSelection", drawing_operation_args("ungroup"))
            .keybinding_with_args("mod+alt+g", "editSelection", drawing_operation_args("makeClippingMask"))
            .keybinding_with_args("mod+alt+shift+g", "editSelection", drawing_operation_args("releaseClippingMask"))
            .keybinding_with_args("mod+d", "editSelection", drawing_operation_args("duplicate"))
            .keybinding_with_args("mod+alt+shift+]", "editSelection", drawing_operation_args("moveIntoGroup"))
            .keybinding_with_args("mod+alt+shift+[", "editSelection", drawing_operation_args("moveOutOfGroup"))
            .keybinding_with_args("mod+]", "editSelection", drawing_operation_args("bringForward"))
            .keybinding_with_args("mod+[", "editSelection", drawing_operation_args("sendBackward"))
            .keybinding_with_args("mod+shift+]", "editSelection", drawing_operation_args("bringToFront"))
            .keybinding_with_args("mod+shift+[", "editSelection", drawing_operation_args("sendToBack"))
            .keybinding_with_args("mod+alt+arrowup", "editSelection", drawing_operation_args("bringForward"))
            .keybinding_with_args("mod+alt+arrowdown", "editSelection", drawing_operation_args("sendBackward"))
            .keybinding_with_args("mod+alt+shift+arrowup", "editSelection", drawing_operation_args("bringToFront"))
            .keybinding_with_args("mod+alt+shift+arrowdown", "editSelection", drawing_operation_args("sendToBack"))
            .keybinding_with_args("shift+h", "editSelection", drawing_operation_args("flipHorizontal"))
            .keybinding_with_args("shift+v", "editSelection", drawing_operation_args("flipVertical"))
            .keybinding_with_args("mod+shift+l", "editSelection", drawing_operation_args("lock"))
            .keybinding_with_args("mod+shift+h", "editSelection", drawing_operation_args("hide"))
            .keybinding_with_args("mod+j", "editSelection", drawing_operation_args("joinPaths"))
            .keybinding_with_args("mod+k", "editSelection", drawing_operation_args("combinePaths"))
            .keybinding_with_args("mod+alt+shift+k", "editSelection", drawing_operation_args("releaseCompound"))
            .keybinding_with_args("mod+shift+v", "paste", semio_framework_value::DslValue::object([("anchor".to_string(), semio_framework_value::DslValue::String("original".to_string())), ("position".to_string(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0)]))]))
            .keybinding("mod+shift+o", "outlineStroke")
            .keybinding("mod+alt+c", "copyStyle")
            .keybinding("mod+alt+v", "pasteStyle")
            .keybinding("mod+e", "flattenBoolean")
            .keybinding("mod+=", "zoomIn")
            .keybinding("mod+-", "zoomOut")
            .keybinding("mod+0", "zoomActual")
            .keybinding("shift+1", "fitDrawing")
            .keybinding("shift+2", "fitSelection")
            .keybinding("enter", "canvasCommitDraft")
            .keybinding("delete", "deleteSelection")
            .keybinding("backspace", "canvasDraftBackspace")
            .keybinding("arrowleft", "nudgeSelectionLeft")
            .keybinding("shift+arrowleft", "nudgeSelectionLeftFast")
            .keybinding("arrowright", "nudgeSelectionRight")
            .keybinding("shift+arrowright", "nudgeSelectionRightFast")
            .keybinding("arrowup", "nudgeSelectionUp")
            .keybinding("shift+arrowup", "nudgeSelectionUpFast")
            
}

/// 🧲️ The manifest slice 5 of 5 of `create_drawing_app`: its builder calls.
fn create_drawing_app_part_5(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.keybinding("arrowdown", "nudgeSelectionDown")
            .keybinding("shift+arrowdown", "nudgeSelectionDownFast")
            .keybinding("tab", "gestureNext")
            .keybinding("shift+tab", "gesturePrevious")
            .keybinding_with_args("mod+shift+d", "editSelection", drawing_operation_args("duplicateAgain"))
            .keybinding_with_args("mod+b", "editSelection", drawing_operation_args("toggleBold"))
            .keybinding_with_args("mod+i", "editSelection", drawing_operation_args("toggleItalic"))
            .default_layout(edit::layout())
            .io(drawing_io())
            
}
