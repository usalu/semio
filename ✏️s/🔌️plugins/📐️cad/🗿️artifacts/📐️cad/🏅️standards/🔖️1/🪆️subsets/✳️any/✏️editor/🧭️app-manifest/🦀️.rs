//! 🧭️ Manifest of the CAD play app: the Dislocate utility, the interaction definition and the app assembly. The editor crate
//! re-exports it.

use semio_framework::InteractiveJobClassification;
use semio_plugin::app::Editor;
use semio_plugin::{ActionArgDef, ActionArgOption, ActionDefinition, ActionKind, CommandDefinition, UtilityCategory, UtilityDefinition};
use semio_s_artifact_cad_cad_inferences::CAD_EXAMPLE_FOREST_LEFT;
use semio_s_artifact_cad_cad_model::snapshot::artifact_kind;
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_modes::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_panels::{catalogue, document, inspection};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_cad_cad_commands::view::{CAD_DISPLAY_MODE_WORDS, CAD_PICK_FILTER_WORDS, CAD_SECTION_WORDS, CAD_STANDARD_VIEW_WORDS};
use semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID;
use semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN;
use semio_s_artifact_cad_cad_kit::cad_reference_flag_command;
use semio_s_artifact_cad_cad_kit::cad_io;

//#region 🔖️Manifest
/// 🎛️ The required select argument of a view command, one option per word row.
fn cad_view_choice(id: &str, label: LocalizedLabel, rows: &[(&str, &str, &str)]) -> ActionArgDef {
    ActionArgDef::select(id, label, rows.iter().map(|(value, english, german)| ActionArgOption::new(*value, LocalizedLabel::native(*english, *german))).collect()).required()
}

/// ▦ The grid steps as the choices of `setGridStep`.
const CAD_GRID_STEP_WORDS: [(&str, &str, &str); 5] = [("0.1", "0.1 m", "0,1 m"), ("0.25", "0.25 m", "0,25 m"), ("0.5", "0.5 m", "0,5 m"), ("1", "1 m", "1 m"), ("5", "5 m", "5 m")];
/// 🧲️ The object snaps as the choices of `setSnap`.
const CAD_SNAP_WORDS: [(&str, &str, &str); 10] = [
    ("endpoint", "Endpoint", "Endpunkt"),
    ("intersection", "Intersection", "Schnittpunkt"),
    ("midpoint", "Midpoint", "Mittelpunkt"),
    ("center", "Centre", "Zentrum"),
    ("quadrant", "Quadrant", "Quadrant"),
    ("perpendicular", "Perpendicular", "Lotpunkt"),
    ("tangent", "Tangent", "Tangentenpunkt"),
    ("edge", "Edge", "Kante"),
    ("nearest", "Nearest on curve", "Nächster Kurvenpunkt"),
    ("grid", "Grid", "Raster"),
];

/// ⌨️ The argument a view command's chord carries.
fn cad_view_args(name: &str, value: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([(name.to_string(), semio_framework_value::DslValue::String(value.to_string()))])
}

/// 🧰️ The window-scoped CAD Dislocate utility, whose Move and Rotate handles are utility options.
pub fn cad_dislocate_utility() -> UtilityDefinition {
    UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new(CAD_DISLOCATE_UTILITY_ID, LocalizedLabel::native("Dislocate", "Versetzen"), "move-3d") }
}

/// 🧰️ The single Dislocate utility ref exposed independently by each world-3d window.
pub fn cad_dislocate_utility_refs() -> Vec<semio_plugin::UtilityRef> {
    vec![CAD_DISLOCATE_UTILITY_ID.into()]
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): the `"cad"` mesh interaction domain —
/// whole objects (`"object"`, the default granularity) plus component-level vertex/edge/face
/// picking, all `u32` ids stringified at the `InteractionTarget` boundary (round-tripped back to
/// `u32` inside command handlers, e.g. `🎮️commands/🔄️transform`). CAUTION: NOT the same thing as
/// `crate::standards::v1::subsets::any::io::InteractionSpec` (a CAD-artifact DSL
/// type for engagement statecharts, `🗿️artifacts/📐️cad/…/🎬️interaction-spec/🦀️.rs`) —
/// unrelated, pre-existing, untouched by this migration.
pub fn cad_interaction_definition() -> semio_plugin::InteractionDefinition {
    use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
    InteractionDefinition {
        id: CAD_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Mesh", "Netz"),
        granularities: vec![
            GranularityDefinition { id: "object".into(), label: LocalizedLabel::native("Object", "Objekt"), icon_id: "box".into() },
            GranularityDefinition { id: "vertex".into(), label: LocalizedLabel::native("Vertex", "Eckpunkt"), icon_id: "circle-dot".into() },
            GranularityDefinition { id: "edge".into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "minus".into() },
            GranularityDefinition { id: "face".into(), label: LocalizedLabel::native("Face", "Fläche"), icon_id: "square".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec {
            modes: vec![SelectionMode::Multiple, SelectionMode::Single],
            methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso],
            merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
            transitive: false,
            broadcast: true,
        },
    }
}

pub fn create_cad_app() -> semio_plugin::AppDefinition {
    let tool_args = |tool: &str| semio_framework_value::DslValue::object([("tool".to_string(), semio_framework_value::DslValue::String(tool.to_string()))]);
    Editor::builder(semio_s_artifact_cad_cad_model::snapshot::CAD_DIALECT).document(["semio", "cad"])
            .command({
                let mut definition = CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View).with_args([ActionArgDef::text("json", LocalizedLabel::native("Contributions", "Beiträge"))]) };
                definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
                definition
            })
            .artifact_kind(artifact_kind())
            .icon_id("box")
            .terminology("reuse")
            .terminology_document("reuse", [LocalizedLabel::native("Designing with Existing Stock", "Entwerfen mit Bestand"), LocalizedLabel::native("Coordinator", "Koordinator")])
            .mode_def(edit::definition())
            .default_mode_id(edit::CAD_PLAY_MODE_EDIT)
            .window_catalogue()
            .window_kind_def(shape::definition())
            .window_kind_def(building::definition())
            .window_kind_def(energy::definition())
            .window_kind_def(structure_classic::definition())
            .default_layout(edit::layout())
            .mutation("addObject", LocalizedLabel::native("Add Object", "Objekt hinzufügen"))
            .app_command("patchObject", LocalizedLabel::native("Patch Object", "Objekt aktualisieren"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("patchSelection", LocalizedLabel::native("Patch Selection", "Auswahl aktualisieren"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("deleteObject", LocalizedLabel::native("Delete Object", "Objekt löschen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("duplicateObject", LocalizedLabel::native("Duplicate Object", "Objekt duplizieren"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("groupSelection", LocalizedLabel::native("Group", "Gruppieren"), "document", semio_plugin::ActionKind::Mutation)
            .keybinding("mod+g", "groupSelection")
            .app_command("ungroupSelection", LocalizedLabel::native("Ungroup", "Gruppierung aufheben"), "document", semio_plugin::ActionKind::Mutation)
            .keybinding("mod+shift+g", "ungroupSelection")
            .app_command("addNode", LocalizedLabel::native("Add Node", "Knoten hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("renameNode", LocalizedLabel::native("Rename Node", "Knoten umbenennen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("dragAnnotation", LocalizedLabel::native("Drag Annotation", "Bemaßung oder Notiz ziehen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("patchAnnotation", LocalizedLabel::native("Edit Annotation", "Bemaßung oder Notiz bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("deleteAnnotation", LocalizedLabel::native("Delete Annotation", "Bemaßung oder Notiz löschen"), "document", semio_plugin::ActionKind::Mutation)
            .action_with(ActionDefinition::new("setConstructionPlane", LocalizedLabel::native("Set Construction Plane", "Konstruktionsebene wählen"), ActionKind::View, "square").with_category("view").with_args([cad_view_choice("planeId", LocalizedLabel::native("Plane", "Ebene"), &[("world.xy", "Ground plane (XY)", "Grundebene (XY)"), ("world.xz", "Front plane (XZ)", "Frontebene (XZ)"), ("world.yz", "Side plane (YZ)", "Seitenebene (YZ)"), ("next", "Next construction plane", "Nächste Konstruktionsebene")])]))
            .keybinding_with_args("mod+alt+p", "setConstructionPlane", cad_view_args("planeId", "next"))
            .app_command("renameConstructionPlane", LocalizedLabel::native("Rename Construction Plane", "Konstruktionsebene umbenennen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("deleteConstructionPlane", LocalizedLabel::native("Delete Construction Plane", "Konstruktionsebene löschen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addLayer", LocalizedLabel::native("Add Layer", "Ebene hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("renameLayer", LocalizedLabel::native("Rename Layer", "Ebene umbenennen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("setLayerColor", LocalizedLabel::native("Set Layer Colour", "Ebenenfarbe festlegen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("setLayerMaterial", LocalizedLabel::native("Set Layer Material", "Ebenenmaterial festlegen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("setLayerHidden", LocalizedLabel::native("Set Layer Hidden", "Ebene verborgen festlegen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("setLayerLocked", LocalizedLabel::native("Set Layer Locked", "Ebene gesperrt festlegen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("moveLayer", LocalizedLabel::native("Move Layer", "Ebene verschieben"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("deleteLayer", LocalizedLabel::native("Delete Layer", "Ebene löschen"), "document", semio_plugin::ActionKind::Mutation)
            .action_with(ActionDefinition::new("translateSelection", LocalizedLabel::native("Translate Selection", "Auswahl verschieben"), ActionKind::Mutation, "move"))
            .action_with(ActionDefinition::new("rotateSelection", LocalizedLabel::native("Rotate Selection", "Auswahl drehen"), ActionKind::Mutation, "rotate-cw"))
            .action_with(ActionDefinition::new("scaleSelection", LocalizedLabel::native("Scale Selection", "Auswahl skalieren"), ActionKind::Mutation, "scaling"))
            .command(CommandDefinition::bounded_catalog("applyTransformation", LocalizedLabel::native("Apply Transformation", "Transformation anwenden"), "document", ActionKind::Mutation).with_in_palette(false))
            .action_with(ActionDefinition::new("startTool", LocalizedLabel::native("Start Tool", "Werkzeug starten"), ActionKind::View, "box").with_category("create").with_args([ActionArgDef::select("tool", LocalizedLabel::native("Tool", "Werkzeug"), semio_s_artifact_cad_cad_kit::cad_tools().into_iter().map(|tool| ActionArgOption::new(tool.id.as_str(), tool.label.clone())).collect()).required()]))
            .action_describe("startTool", LocalizedLabel::native("Starts a drawing or editing tool in the focused view: box, line, polyline, circle, arc, wall, slab, column, beam and the other tools.", "Startet ein Zeichen- oder Bearbeitungswerkzeug in der fokussierten Ansicht: Quader, Linie, Polylinie, Kreis, Bogen, Wand, Platte, Stütze, Träger und die weiteren Werkzeuge."))
            .keybinding("escape", "engagementAbort")
            .keybinding("delete", "deleteObject")
            .keybinding("backspace", "deleteObject")
            .keybinding_with_args("shift+l", "startTool", tool_args("curve.line"))
            .keybinding_with_args("shift+p", "startTool", tool_args("curve.polyline"))
            .keybinding_with_args("shift+c", "startTool", tool_args("curve.circle"))
            .keybinding_with_args("shift+a", "startTool", tool_args("curve.arc"))
            .keybinding_with_args("shift+e", "startTool", tool_args("surface.plane"))
            .keybinding_with_args("shift+b", "startTool", tool_args("primitive.box"))
            .keybinding_with_args("shift+w", "startTool", tool_args("building.building.placeWall"))
            .keybinding_with_args("shift+s", "startTool", tool_args("building.building.placeSlab"))
            .keybinding_with_args("shift+o", "startTool", tool_args("building.building.placeColumn"))
            .keybinding_with_args("shift+m", "startTool", tool_args("building.building.placeBeam"))
            .command(CommandDefinition::bounded_catalog("importCadFile", LocalizedLabel::native("Import CAD File Content", "CAD-Dateiinhalt importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .command_args("importCadFile", cad_file_drop_args())
            .action_with(ActionDefinition::new("setStandardView", LocalizedLabel::native("Standard View", "Standardansicht"), ActionKind::View, "camera").with_category("view").with_args([cad_view_choice("view", LocalizedLabel::native("View", "Ansicht"), &CAD_STANDARD_VIEW_WORDS)]))
            .keybinding_with_args("mod+alt+shift+1", "setStandardView", cad_view_args("view", "top"))
            .keybinding_with_args("mod+alt+shift+2", "setStandardView", cad_view_args("view", "bottom"))
            .keybinding_with_args("mod+alt+shift+3", "setStandardView", cad_view_args("view", "front"))
            .keybinding_with_args("mod+alt+shift+4", "setStandardView", cad_view_args("view", "back"))
            .keybinding_with_args("mod+alt+shift+5", "setStandardView", cad_view_args("view", "left"))
            .keybinding_with_args("mod+alt+shift+6", "setStandardView", cad_view_args("view", "right"))
            .keybinding_with_args("mod+alt+shift+7", "setStandardView", cad_view_args("view", "isometric"))
            .keybinding_with_args("mod+alt+shift+8", "setStandardView", cad_view_args("view", "constructionPlane"))
            .action_with(ActionDefinition { keys: Some("mod+alt+shift+0".into()), ..ActionDefinition::new("zoomExtents", LocalizedLabel::native("Zoom to All", "Alles einpassen"), ActionKind::View, "maximize").with_category("view") })
            .action_with(ActionDefinition { keys: Some("mod+alt+shift+9".into()), ..ActionDefinition::new("zoomSelection", LocalizedLabel::native("Zoom to Selection", "Auswahl einpassen"), ActionKind::View, "focus").with_category("view") })
            .action_with(ActionDefinition::new("setDisplayMode", LocalizedLabel::native("Display Mode", "Darstellung"), ActionKind::View, "box").with_category("view").with_args([cad_view_choice("mode", LocalizedLabel::native("Mode", "Modus"), &CAD_DISPLAY_MODE_WORDS)]))
            .keybinding_with_args("mod+alt+s", "setDisplayMode", cad_view_args("mode", "shaded"))
            .keybinding_with_args("mod+alt+g", "setDisplayMode", cad_view_args("mode", "shadedEdges"))
            .keybinding_with_args("mod+alt+shift+v", "setDisplayMode", cad_view_args("mode", "wireframe"))
            .keybinding_with_args("mod+alt+x", "setDisplayMode", cad_view_args("mode", "xray"))
            .action_with(ActionDefinition::new("setPickFilter", LocalizedLabel::native("Pick Filter", "Auswahlfilter"), ActionKind::View, "mouse-pointer").with_category("view").with_args([cad_view_choice("filter", LocalizedLabel::native("Filter", "Filter"), &CAD_PICK_FILTER_WORDS)]))
            .keybinding_with_args("mod+alt+shift+p", "setPickFilter", cad_view_args("filter", "next"))
            .action_with(ActionDefinition::new("setSnap", LocalizedLabel::native("Object Snap", "Objektfang"), ActionKind::View, "magnet").with_category("view").with_args([cad_view_choice("kind", LocalizedLabel::native("Snap", "Fang"), &CAD_SNAP_WORDS)]))
            .action_with(ActionDefinition::new("setGridStep", LocalizedLabel::native("Grid Step", "Rasterweite"), ActionKind::View, "magnet").with_category("view").with_args([cad_view_choice("step", LocalizedLabel::native("Step", "Weite"), &CAD_GRID_STEP_WORDS)]))
            .action_with(ActionDefinition::new("setSectionPlane", LocalizedLabel::native("Section Plane", "Schnittebene"), ActionKind::View, "scissors").with_category("view").with_args([cad_view_choice("mode", LocalizedLabel::native("Section", "Schnitt"), &CAD_SECTION_WORDS), ActionArgDef::number("value", LocalizedLabel::native("Position", "Position"))]))
            .keybinding_with_args("mod+alt+y", "setSectionPlane", cad_view_args("mode", "toggle"))
            .keybinding_with_args("mod+alt+shift+y", "setSectionPlane", cad_view_args("mode", "flip"))
            .keybinding_with_args("mod+alt+shift+x", "setSectionPlane", cad_view_args("mode", "forward"))
            .keybinding_with_args("mod+alt+shift+z", "setSectionPlane", cad_view_args("mode", "backward"))
            .action_with(ActionDefinition { keys: Some("mod+alt+o".into()), ..ActionDefinition::new("isolateSelection", LocalizedLabel::native("Isolate", "Isolieren"), ActionKind::View, "focus").with_category("view") })
            .action_with(ActionDefinition { keys: Some("mod+alt+shift+o".into()), ..ActionDefinition::new("endIsolation", LocalizedLabel::native("End Isolation", "Isolieren beenden"), ActionKind::View, "eye").with_category("view") })
            .command(CommandDefinition::new("hideSelection", LocalizedLabel::native("Hide Selected", "Auswahl ausblenden"), "document", "eye-off", ActionKind::Mutation).with_keys("mod+alt+n"))
            .command(CommandDefinition::new("hideOthers", LocalizedLabel::native("Hide Others", "Andere ausblenden"), "document", "eye-off", ActionKind::Mutation).with_keys("mod+alt+shift+n"))
            .action_with({
                let mut action = ActionDefinition { keys: Some("mod+alt+a".into()), ..ActionDefinition::new("showAll", LocalizedLabel::native("Show All", "Alle einblenden"), ActionKind::Mutation, "eye").with_category("document") };
                action.semantics.effects.writes.push(semio_framework::manifest::ResourceSelector::new("config:{window}"));
                action
            })
            .command(CommandDefinition::new("lockSelection", LocalizedLabel::native("Lock Selected", "Auswahl sperren"), "document", "lock", ActionKind::Mutation).with_keys("mod+alt+z"))
            .command(CommandDefinition::new("unlockSelection", LocalizedLabel::native("Unlock Selected", "Auswahl entsperren"), "document", "unlock", ActionKind::Mutation).with_keys("mod+alt+shift+g"))
            .command(CommandDefinition::new("unlockAll", LocalizedLabel::native("Unlock All", "Alle entsperren"), "document", "unlock", ActionKind::Mutation).with_keys("mod+alt+shift+a"))
            .command(CommandDefinition::bounded_catalog("patchCadPlayReference", LocalizedLabel::native("Patch Reference", "Referenz aktualisieren"), "document", ActionKind::Mutation).with_in_palette(false))
            .command(cad_reference_flag_command("setReferenceHidden", "hidden", LocalizedLabel::native("Set Reference Hidden", "Referenz verborgen festlegen"), LocalizedLabel::native("Hidden", "Verborgen")))
            .command(cad_reference_flag_command("setReferenceLocked", "locked", LocalizedLabel::native("Set Reference Locked", "Referenz gesperrt festlegen"), LocalizedLabel::native("Locked", "Gesperrt")))
            .action_with(ActionDefinition::bounded_catalog("engagementSubmit", LocalizedLabel::native("Engagement Submit", "Eingabe bestätigen"), ActionKind::Mutation).in_palette(false))
            .action_with(ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera"))
            .action_with(ActionDefinition::new("setProjection", LocalizedLabel::native("Set Projection", "Projektion festlegen"), ActionKind::View, "scan"))
            .action_with(ActionDefinition::new("setProjectionParam", LocalizedLabel::native("Set Projection Parameter", "Projektionsparameter festlegen"), ActionKind::View, "scan"))
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .action_with(ActionDefinition::bounded_catalog("setNodeSelection", LocalizedLabel::native("Set Node Selection", "Knotenauswahl festlegen"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("setReferenceSelection", LocalizedLabel::native("Set Reference Selection", "Referenzauswahl festlegen"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("referenceHover", LocalizedLabel::native("Reference Hover", "Überfahren (Referenz)"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::new("engagementInput", LocalizedLabel::native("Engagement Input", "Eingabe"), ActionKind::View, "hand").in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("engagementPossibleSelect", LocalizedLabel::native("Engagement Possible Select", "Eingabeoption auswählen"), ActionKind::Mutation).in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("engagementRepeatLast", LocalizedLabel::native("Engagement Repeat Last", "Letzte Eingabe wiederholen"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::new("engagementAbort", LocalizedLabel::native("Engagement Abort", "Eingabe abbrechen"), ActionKind::View, "hand").in_palette(false))
            .action_with(ActionDefinition::new("worldPointerDown", LocalizedLabel::native("World Pointer Down", "Welt-Zeiger gedrückt"), ActionKind::Mutation, "mouse-pointer").in_palette(false))
            .action_with(ActionDefinition::new("worldPointerUp", LocalizedLabel::native("World Pointer Up", "Welt-Zeiger losgelassen"), ActionKind::Mutation, "mouse-pointer").in_palette(false))
            .action_with(ActionDefinition::new("worldToolPick", LocalizedLabel::native("Pick Tool Operand", "Werkzeugobjekt wählen"), ActionKind::Mutation, "mouse-pointer").in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("worldPointerMove", LocalizedLabel::native("World Pointer Move", "Welt-Zeiger bewegt"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("previewResult", LocalizedLabel::native("Preview Result", "Ergebnisvorschau"), ActionKind::View).in_palette(false))
            .action_with(ActionDefinition::new("toggleSun", LocalizedLabel::native("Toggle Sun", "Sonne umschalten"), ActionKind::View, "sun"))
            .action_with(ActionDefinition::new("setSunAzimuth", LocalizedLabel::native("Set Sun Azimuth", "Sonnenazimut festlegen"), ActionKind::View, "sun"))
            .action_with(ActionDefinition::new("setSunElevation", LocalizedLabel::native("Set Sun Elevation", "Sonnenhöhe festlegen"), ActionKind::View, "sun"))
            .action_with(ActionDefinition::new("setSunIntensity", LocalizedLabel::native("Set Sun Intensity", "Sonnenintensität festlegen"), ActionKind::View, "sun"))
            .action_with(ActionDefinition::bounded_catalog("setDislocateOption", LocalizedLabel::native("Set Dislocate Option", "Versetzen-Option festlegen"), ActionKind::View).in_palette(false))
            .shell_action("saveSelected", LocalizedLabel::native("Export Selection (partial file)", "Auswahl exportieren (Teildatei)"))
            .app_command("saveInPlay", LocalizedLabel::native("Save In Play", "Im Play speichern"), "transfer", semio_plugin::ActionKind::Shell)
            .shell_action("saveCurrent", LocalizedLabel::native("Export Model", "Modell exportieren"))
            .app_command("loadRawRequest", LocalizedLabel::native("Import CAD File", "CAD-Datei importieren"), "transfer", semio_plugin::ActionKind::Shell)
            .action_args("saveCurrent", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), semio_s_artifact_cad_cad_model::snapshot::cad_export_formats().map(|format| ActionArgOption::new(format.id, LocalizedLabel::native(format.label_en, format.label_de))).collect()).default_value(&semio_s_artifact_cad_cad_model::snapshot::CAD_FORMATS[0].id)])
            .command_args("setActiveExample", vec![ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![
                ActionArgOption::new(semio_s_artifact_cad_cad_examples::house::ID, semio_s_artifact_cad_cad_examples::house::label()),
                ActionArgOption::new(CAD_EXAMPLE_FOREST_LEFT, LocalizedLabel::native("Hexagonal Cut Concrete Forest Left", "Sechseckig geschnittener Betonwald links")),
            ]).required()])
            .action_describe("setStandardView", LocalizedLabel::native("Shows this window from a standard direction or perpendicular to its active construction plane and frames its content.", "Zeigt dieses Fenster aus einer Standardrichtung oder senkrecht zu seiner aktiven Konstruktionsebene und passt den Inhalt ein."))
            .action_describe("zoomExtents", LocalizedLabel::native("Frames everything this window shows.", "Passt alles ein, was dieses Fenster zeigt."))
            .action_describe("zoomSelection", LocalizedLabel::native("Frames the selected objects in this window.", "Passt die ausgewählten Objekte in diesem Fenster ein."))
            .action_describe("setDisplayMode", LocalizedLabel::native("Paints this window shaded, shaded with edges, as wireframe or as x-ray.", "Stellt dieses Fenster schattiert, schattiert mit Kanten, als Drahtgitter oder als Röntgenbild dar."))
            .action_describe("setGridStep", LocalizedLabel::native("Sets the grid spacing this window snaps to.", "Stellt die Rasterweite ein, auf die dieses Fenster fängt."))
            .action_describe("setSnap", LocalizedLabel::native("Switches one object snap of this window on or off.", "Schaltet einen Objektfang dieses Fensters ein oder aus."))
            .action_describe("setPickFilter", LocalizedLabel::native("Limits hover and selection in this window to objects, faces, edges or vertices.", "Beschränkt Überfahren und Auswahl in diesem Fenster auf Objekte, Flächen, Kanten oder Eckpunkte."))
            .action_describe("setSectionPlane", LocalizedLabel::native("Cuts this window's view with a movable plane; the document is not changed.", "Schneidet die Ansicht dieses Fensters mit einer verschiebbaren Ebene; das Dokument bleibt unverändert."))
            .action_describe("isolateSelection", LocalizedLabel::native("Shows only the selected objects in this window until isolation ends.", "Zeigt in diesem Fenster nur die ausgewählten Objekte, bis das Isolieren endet."))
            .action_describe("endIsolation", LocalizedLabel::native("Shows the isolated-away objects of this window again.", "Zeigt die durch Isolieren entfernten Objekte dieses Fensters wieder."))
            .action_describe("hideSelection", LocalizedLabel::native("Hides the selected objects in the document.", "Blendet die ausgewählten Objekte im Dokument aus."))
            .action_describe("hideOthers", LocalizedLabel::native("Hides every object of this window's model except the selected ones.", "Blendet alle Objekte des Modells dieses Fensters außer den ausgewählten aus."))
            .action_describe("showAll", LocalizedLabel::native("Shows every hidden object of this window's model and ends isolation.", "Blendet alle verborgenen Objekte des Modells dieses Fensters ein und beendet das Isolieren."))
            .action_describe("lockSelection", LocalizedLabel::native("Locks the selected objects against dragging and cutting.", "Sperrt die ausgewählten Objekte gegen Ziehen und Ausschneiden."))
            .action_describe("unlockSelection", LocalizedLabel::native("Unlocks the selected objects.", "Entsperrt die ausgewählten Objekte."))
            .action_describe("unlockAll", LocalizedLabel::native("Unlocks every object of this window's model.", "Entsperrt alle Objekte des Modells dieses Fensters."))
            .action_describe("addObject", LocalizedLabel::native("Adds a new geometric object to the CAD model.", "Fügt dem CAD-Modell ein neues geometrisches Objekt hinzu."))
            .action_use_when("addObject", vec!["add a box".into(), "create an object".into(), "place a solid in the model".into()])
            .action_describe("patchObject", LocalizedLabel::native("Sets one named property of one CAD object, such as its name, visibility, lock or placement.", "Setzt eine benannte Eigenschaft eines CAD-Objekts, etwa Name, Sichtbarkeit, Sperre oder Platzierung."))
            .action_describe("patchSelection", LocalizedLabel::native("Sets one named property on every currently selected CAD object.", "Setzt eine benannte Eigenschaft auf allen aktuell ausgewählten CAD-Objekten."))
            .action_describe("deleteObject", LocalizedLabel::native("Removes one object from the CAD model by id.", "Entfernt ein Objekt anhand seiner Id aus dem CAD-Modell."))
            .action_describe("duplicateObject", LocalizedLabel::native("Copies one CAD object and inserts the copy alongside the original.", "Kopiert ein CAD-Objekt und fügt die Kopie neben dem Original ein."))
            .action_describe("groupSelection", LocalizedLabel::native("Groups the selected objects under a new node of the model tree.", "Gruppiert die ausgewählten Objekte unter einem neuen Knoten des Modellbaums."))
            .action_describe("ungroupSelection", LocalizedLabel::native("Dissolves the groups the selected objects belong to.", "Löst die Gruppen auf, zu denen die ausgewählten Objekte gehören."))
            .action_describe("addNode", LocalizedLabel::native("Adds a node to the model tree — the grouping level CAD objects hang from.", "Fügt dem Modellbaum einen Knoten hinzu — die Gruppierungsebene, an der CAD-Objekte hängen."))
            .action_describe("renameNode", LocalizedLabel::native("Renames one node of the model tree.", "Benennt einen Knoten des Modellbaums um."))
            .action_describe("dragAnnotation", LocalizedLabel::native("Selects a dimension or note by its handle, or moves its text or line while dragging.", "Wählt eine Bemaßung oder Notiz an ihrem Griff oder verschiebt beim Ziehen Text oder Maßlinie."))
            .action_describe("patchAnnotation", LocalizedLabel::native("Sets the text or one offset component of one dimension or note.", "Legt den Text oder eine Versatzkomponente einer Bemaßung oder Notiz fest."))
            .action_describe("deleteAnnotation", LocalizedLabel::native("Deletes one dimension or note.", "Löscht eine Bemaßung oder Notiz."))
            .action_describe("setConstructionPlane", LocalizedLabel::native("Chooses the world or named construction plane the focused view draws on.", "Wählt die Welt- oder benannte Konstruktionsebene, auf der die fokussierte Ansicht zeichnet."))
            .action_describe("renameConstructionPlane", LocalizedLabel::native("Renames one construction plane.", "Benennt eine Konstruktionsebene um."))
            .action_describe("deleteConstructionPlane", LocalizedLabel::native("Deletes one named construction plane.", "Löscht eine benannte Konstruktionsebene."))
            .action_describe("addLayer", LocalizedLabel::native("Adds a named layer at the end of the layer order.", "Fügt am Ende der Ebenenreihenfolge eine Ebene hinzu."))
            .action_describe("renameLayer", LocalizedLabel::native("Renames one layer.", "Benennt eine Ebene um."))
            .action_describe("setLayerColor", LocalizedLabel::native("Sets one layer's colour as #rrggbb, or clears it with none.", "Legt die Farbe einer Ebene als #rrggbb fest oder entfernt sie mit none."))
            .action_describe("setLayerMaterial", LocalizedLabel::native("Sets one layer's material to a catalogue material, or clears it with none.", "Legt das Material einer Ebene aus dem Katalog fest oder entfernt es mit none."))
            .action_describe("setLayerHidden", LocalizedLabel::native("Hides or shows one layer, to exactly the value passed.", "Verbirgt oder zeigt eine Ebene, genau nach dem übergebenen Wert."))
            .action_describe("setLayerLocked", LocalizedLabel::native("Locks or unlocks one layer, to exactly the value passed.", "Sperrt oder entsperrt eine Ebene, genau nach dem übergebenen Wert."))
            .action_describe("moveLayer", LocalizedLabel::native("Moves one layer up (negative offset) or down the layer order.", "Verschiebt eine Ebene in der Reihenfolge nach oben (negativer Versatz) oder nach unten."))
            .action_describe("deleteLayer", LocalizedLabel::native("Removes one layer; its objects become unassigned.", "Entfernt eine Ebene; ihre Objekte sind danach keiner Ebene zugeordnet."))
            .action_destructive("deleteLayer")
            .action_describe("translateSelection", LocalizedLabel::native("Moves the selected objects by a delta along x, y and z.", "Verschiebt die ausgewählten Objekte um einen Versatz entlang x, y und z."))
            .action_use_when("translateSelection", vec!["move the selection".into(), "shift these objects 2 metres east".into()])
            .action_describe("rotateSelection", LocalizedLabel::native("Rotates the selected objects by an angle around a given axis.", "Dreht die ausgewählten Objekte um einen Winkel um eine angegebene Achse."))
            .action_use_when("rotateSelection", vec!["rotate the selection 90 degrees".into()])
            .action_describe("scaleSelection", LocalizedLabel::native("Scales the selected objects by a factor per axis.", "Skaliert die ausgewählten Objekte um einen Faktor je Achse."))
            .action_describe("applyTransformation", LocalizedLabel::native("Bakes the staged transformation into the target pane's model; refused until its derivation rules exist.", "Schreibt die vorbereitete Transformation fest in das Modell des Zielbereichs; abgelehnt, bis ihre Ableitungsregeln existieren."))
            .action_describe("importCadFile", LocalizedLabel::native("Replaces the whole CAD scene with a CAD scene file, inserts everything a JSON export holds (objects into the panes it names, with layers, groups, construction planes, annotations, references and drawings) as one step, or inserts the objects of a STEP, IFC, glTF, GLB, OBJ, STL, PLY, DXF or DWG file into the addressed pane's model, keeping names, layers and colours the file has. Lengths are read in metres. Triangle formats arrive as faceted solids.", "Ersetzt die gesamte CAD-Szene durch eine CAD-Szenendatei, fügt alles aus einem JSON-Export (Objekte in die genannten Bereiche, mit Ebenen, Gruppen, Konstruktionsebenen, Anmerkungen, Referenzen und Zeichnungen) in einem Schritt ein oder fügt die Objekte einer STEP-, IFC-, glTF-, GLB-, OBJ-, STL-, PLY-, DXF- oder DWG-Datei in das Modell des angesprochenen Bereichs ein und behält Namen, Ebenen und Farben der Datei. Längen werden in Metern gelesen. Dreiecksformate kommen als facettierte Körper an."))
            .action_destructive("importCadFile")
            .action_use_when("importCadFile", vec!["import a step file".into(), "load this geometry".into()])
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole model with one of the plugin's declared playground examples.", "Ersetzt das gesamte Modell durch eines der deklarierten Beispiele des Plugins."))
            .action_describe("saveCurrent", LocalizedLabel::native("Exports to a downloadable file in the chosen format. JSON is a full copy of the document: every model, layer, group, construction plane, annotation, reference and drawing, but not the undo history or the window views. Every other format holds the model of the current pane only.", "Exportiert als herunterladbare Datei im gewählten Format. JSON ist eine vollständige Kopie des Dokuments: alle Modelle, Ebenen, Gruppen, Konstruktionsebenen, Anmerkungen, Referenzen und Zeichnungen, aber weder der Rückgängig-Verlauf noch die Fensteransichten. Jedes andere Format enthält nur das Modell des aktuellen Bereichs."))
            .action_use_when("saveCurrent", vec!["export the model as step".into(), "download this as an obj".into()])
            .action_describe("saveSelected", LocalizedLabel::native("Exports only the selected objects, with the layers, groups and annotations they use, as a partial JSON file. It is not a copy of the document.", "Exportiert nur die ausgewählten Objekte mit den verwendeten Ebenen, Gruppen und Anmerkungen als Teil-JSON-Datei. Sie ist keine Kopie des Dokuments."))
            .action_describe("saveInPlay", LocalizedLabel::native("Writes the current model back into the playground document it was opened from.", "Schreibt das aktuelle Modell in das Playground-Dokument zurück, aus dem es geöffnet wurde."))
            .action_describe("loadRawRequest", LocalizedLabel::native("Opens a file chooser for a STEP, IFC, glTF, GLB, OBJ, STL, PLY, DXF, DWG or spatial scene file and imports it: a scene replaces the document, the objects of a geometry file are inserted into the addressed window.", "Öffnet eine Dateiauswahl für eine STEP-, IFC-, glTF-, GLB-, OBJ-, STL-, PLY-, DXF-, DWG- oder Raumszenen-Datei und importiert sie: eine Szene ersetzt das Dokument, die Objekte einer Geometriedatei werden in das adressierte Fenster eingefügt."))
            .action_use_when("loadRawRequest", vec!["import a cad file".into(), "open a step file".into(), "eine cad-datei importieren".into()])
            .action_describe("patchCadPlayReference", LocalizedLabel::native("Sets one named property of one reference in the model's play definition — its target, placement or parameter.", "Setzt eine benannte Eigenschaft einer Referenz in der Play-Definition des Modells — Ziel, Platzierung oder Parameter."))
            .action_describe("setReferenceHidden", LocalizedLabel::native("Sets one reference overlay hidden or shown, to exactly the value passed; repeating it changes nothing.", "Verbirgt eine Referenzüberlagerung oder zeigt sie, genau nach dem übergebenen Wert; eine Wiederholung ändert nichts."))
            .action_describe("setReferenceLocked", LocalizedLabel::native("Sets one reference overlay locked or unlocked, to exactly the value passed; repeating it changes nothing.", "Sperrt eine Referenzüberlagerung oder entsperrt sie, genau nach dem übergebenen Wert; eine Wiederholung ändert nichts."))
            .action_describe("setProjection", LocalizedLabel::native("Switches the viewport between perspective and the orthographic projections.", "Schaltet das Ansichtsfenster zwischen Perspektive und den orthografischen Projektionen um."))
            .action_describe("toggleSun", LocalizedLabel::native("Turns the scene's sun light on or off.", "Schaltet das Sonnenlicht der Szene ein oder aus."))
            .action_describe("setSunAzimuth", LocalizedLabel::native("Sets the sun's compass direction, in degrees.", "Legt die Himmelsrichtung der Sonne in Grad fest."))
            .action_describe("setSunElevation", LocalizedLabel::native("Sets the sun's height above the horizon, in degrees.", "Legt die Höhe der Sonne über dem Horizont in Grad fest."))
            .action_describe("setSunIntensity", LocalizedLabel::native("Sets how bright the scene's sun light is.", "Legt fest, wie hell das Sonnenlicht der Szene ist."))
            .action_destructive("deleteObject")
            .action_destructive("setActiveExample")
            .action_destructive("saveCurrent")
            .action_destructive("saveSelected")
            .action_destructive("saveInPlay")
            .action_audience("engagementSubmit", semio_plugin::CapabilityAudience::Input)
            .action_audience("engagementInput", semio_plugin::CapabilityAudience::Input)
            .action_audience("engagementPossibleSelect", semio_plugin::CapabilityAudience::Input)
            .action_audience("engagementRepeatLast", semio_plugin::CapabilityAudience::Input)
            .action_audience("engagementAbort", semio_plugin::CapabilityAudience::Input)
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
            .action_audience("worldPointerUp", semio_plugin::CapabilityAudience::Input)
            .action_audience("worldToolPick", semio_plugin::CapabilityAudience::Input)
            .action_audience("worldPointerMove", semio_plugin::CapabilityAudience::Input)
            .action_audience("previewResult", semio_plugin::CapabilityAudience::Input)
            .action_audience("referenceHover", semio_plugin::CapabilityAudience::Input)
            .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setProjectionParam", semio_plugin::CapabilityAudience::Chrome)
            .utility(cad_dislocate_utility())
            .window_kind_utilities(shape::WINDOW_KIND_ID, cad_dislocate_utility_refs())
            .window_kind_utilities(building::WINDOW_KIND_ID, cad_dislocate_utility_refs())
            .window_kind_utilities(energy::WINDOW_KIND_ID, cad_dislocate_utility_refs())
            .window_kind_utilities(structure_classic::WINDOW_KIND_ID, cad_dislocate_utility_refs())
            .interaction(cad_interaction_definition())
            .window_kind_interactions(shape::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(CAD_INTERACTION_DOMAIN)])
            .window_kind_interactions(building::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(CAD_INTERACTION_DOMAIN)])
            .window_kind_interactions(energy::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(CAD_INTERACTION_DOMAIN)])
            .window_kind_interactions(structure_classic::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(CAD_INTERACTION_DOMAIN)])
            .panel_tab_def(document::definition())
            .panel_tab_def(catalogue::definition())
            .panel_tab_def(inspection::definition())
            .config(semio_framework::ConfigSpec::default())
            .io(cad_io())
            .action_interactive_job("addObject", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchObject", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteObject", InteractiveJobClassification::Migrated)
            .action_interactive_job("duplicateObject", InteractiveJobClassification::Migrated)
            .action_interactive_job("groupSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("ungroupSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("addNode", InteractiveJobClassification::Migrated)
            .action_interactive_job("renameNode", InteractiveJobClassification::Migrated)
            .action_interactive_job("dragAnnotation", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchAnnotation", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteAnnotation", InteractiveJobClassification::Migrated)
            .action_interactive_job("setConstructionPlane", InteractiveJobClassification::Migrated)
            .action_interactive_job("renameConstructionPlane", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteConstructionPlane", InteractiveJobClassification::Migrated)
            .action_interactive_job("addLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("renameLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerColor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerMaterial", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerHidden", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerLocked", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("translateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("rotateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("scaleSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("applyTransformation", InteractiveJobClassification::Migrated)
            .action_interactive_job("importCadFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchCadPlayReference", InteractiveJobClassification::Migrated)
            .action_interactive_job("setReferenceHidden", InteractiveJobClassification::Migrated)
            .action_interactive_job("setReferenceLocked", InteractiveJobClassification::Migrated)
            .action_interactive_job("engagementSubmit", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerDown", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerUp", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldToolPick", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("setProjection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setProjectionParam", InteractiveJobClassification::Migrated)
            .action_interactive_job("setDislocateOption", InteractiveJobClassification::Migrated)
            .action_interactive_job("setNodeSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setReferenceSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("referenceHover", InteractiveJobClassification::Migrated)
            .action_interactive_job("engagementInput", InteractiveJobClassification::Migrated)
            .action_interactive_job("engagementPossibleSelect", InteractiveJobClassification::Migrated)
            .action_interactive_job("engagementRepeatLast", InteractiveJobClassification::Migrated)
            .action_interactive_job("engagementAbort", InteractiveJobClassification::Migrated)
            .action_interactive_job("startTool", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerMove", InteractiveJobClassification::Migrated)
            .action_interactive_job("previewResult", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleSun", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunAzimuth", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunElevation", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunIntensity", InteractiveJobClassification::Migrated)
            .action_interactive_job("saveSelected", InteractiveJobClassification::Migrated)
            .action_interactive_job("saveInPlay", InteractiveJobClassification::Migrated)
            .action_interactive_job("saveCurrent", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadRawRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("setStandardView", InteractiveJobClassification::Migrated)
            .action_interactive_job("zoomExtents", InteractiveJobClassification::Migrated)
            .action_interactive_job("zoomSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setDisplayMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("setPickFilter", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSnap", InteractiveJobClassification::Migrated)
            .action_interactive_job("setGridStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSectionPlane", InteractiveJobClassification::Migrated)
            .action_interactive_job("isolateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("endIsolation", InteractiveJobClassification::Migrated)
            .action_interactive_job("hideSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("hideOthers", InteractiveJobClassification::Migrated)
            .action_interactive_job("showAll", InteractiveJobClassification::Migrated)
            .action_interactive_job("lockSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("unlockSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("unlockAll", InteractiveJobClassification::Migrated)
            .build_definition()
}
//#endregion 🔖️Manifest

/// 🛬️ The CAD formats a file dropped onto a window is imported from, up to the import ceiling.
pub fn cad_file_drop_args() -> Vec<ActionArgDef> {
    let accept = semio_s_artifact_cad_cad_io::import_admission::cad_import_accept();
    let maximum = u32::try_from(semio_s_artifact_cad_cad_io::import_admission::CAD_IMPORT_MAXIMUM_BYTES).unwrap_or(u32::MAX);
    ActionArgDef::file_drop(&accept.split(',').collect::<Vec<_>>(), maximum)
}
