//! 🗂️ The catalogue of one CAD world window as its Actions panel lists it: the drawing tools of the window's model
//! definitions and the app's commands, grouped by use. The rows travel once per change as the `CATALOGUE_MEASURE_ID` window
//! measure; what changes while a tool runs (the running tool, the rows without a selection) is the small
//! `WindowEngagementControl::CatalogueState` of the engagement. The manifest opts in with `window_catalogue`.

use semio_s_artifact_cad_cad_config::CadWindowView;
use semio_s_artifact_cad_cad_interaction::{list_interactions_for_model_definition, InteractionCatalogEntry};
use semio_s_artifact_cad_cad_kit::{cad_window_action, cad_pane_suffix};
use semio_s_artifact_cad_cad_model::snapshot::{cad_export_formats, CadPaneId};
use semio_s_artifact_cad_cad_typology::presented_model_definition_ids;
use semio_framework_value::DslValue;
use semio_plugin::{ActionDescriptor, WindowEngagementControl, WindowMeasure, CATALOGUE_MEASURE_ID};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

/// 🗂️ The categories in the order the panel shows them.
pub const CAD_CATALOGUE_GROUPS: [(&str, &str, &str); 7] = [("draw", "Draw", "Zeichnen"), ("edit", "Edit", "Bearbeiten"), ("transform", "Transform", "Transformieren"), ("measure", "Measure", "Messen"), ("view", "View", "Ansicht"), ("file", "Import and Export", "Import und Export"), ("more", "More", "Weiteres")];

/// ⌨️ The `shift+` chords that start a tool, as the manifest declares them.
pub const CAD_TOOL_CHORDS: [(&str, &str); 10] = [("curve.line", "shift+l"), ("curve.polyline", "shift+p"), ("curve.circle", "shift+c"), ("curve.arc", "shift+a"), ("surface.plane", "shift+e"), ("primitive.box", "shift+b"), ("building.building.placeWall", "shift+w"), ("building.building.placeSlab", "shift+s"), ("building.building.placeColumn", "shift+o"), ("building.building.placeBeam", "shift+m")];

/// 🧭️ The category of one tool, by the family its id names.
pub fn cad_tool_group(id: &str) -> &'static str {
    if matches!(id, "curve.offset" | "surface.trim" | "solid.offset" | "solid.shell" | "solid.draft" | "solid.booleanUnion" | "solid.booleanDifference" | "solid.booleanIntersection") {
        return "edit";
    }
    match id.split('.').next().unwrap_or_default() {
        "primitive" | "curve" | "surface" | "solid" | "building" | "structure" | "energy" => "draw",
        "edit" | "feature" => "edit",
        "transform" => "transform",
        "measure" | "annotate" => "measure",
        _ => "more",
    }
}

/// 🔢️ Where a tool stands in its category: points and curves first, then surfaces, then solids, then building parts.
pub fn cad_tool_kind_rank(id: &str) -> u8 {
    match id.split('.').next().unwrap_or_default() {
        "curve" => 0,
        "surface" => 1,
        "primitive" | "solid" => 2,
        _ => 3,
    }
}

/// 🖼️ The icon of one tool: by its own name where an icon pictures it, else by its family.
pub fn cad_tool_icon(id: &str) -> &'static str {
    let name = id.rsplit('.').next().unwrap_or_default();
    match name {
        "box" | "constructHull" => "box",
        "sphere" => "globe",
        "cylinder" | "pipe" | "tube" => "cylinder",
        "cone" | "pyramid" | "prism" => "triangle",
        "torus" | "circle" | "ellipse" | "slot" => "circle",
        "polygon" => "hexagon",
        "rectangle" | "rectangleCentre" | "rectangle3Points" | "plane" | "planar" | "planarSurface" | "placeSlab" | "constructBasePlate" => "square",
        "line" | "polyline" => "pen-tool",
        "arc" | "interpolateCurve" | "controlPointCurve" | "helix" | "offset" | "construct" => "spline",
        "placeWall" | "placeConcreteWall" | "constructExternalWall" | "constructReinforcedConcreteExternalWall" | "constructReinforcedConcreteInternalWall" => "brick-wall",
        "placeDoor" => "door-open",
        "placeWindow" | "constructWindows" => "app-window",
        "placeRoof" | "constructRoof" => "home",
        "placeRailing" => "fence",
        "placeColumn" | "placeMushroomColumn" | "constructReinforcedConcreteColumn" => "building",
        "trim" | "split" => "scissors",
        "join" | "booleanUnion" => "combine",
        "booleanDifference" | "booleanIntersection" => "blend",
        "explode" => "sparkles",
        "move" => "move",
        "rotate" => "rotate-cw",
        "scale1d" | "scale3d" => "trending-up",
        "mirror" => "flip-horizontal",
        "copy" => "copy",
        "arrayLinear" | "arrayPolar" | "arrayGrid" => "grid-3x3",
        "createAnchor" => "anchor",
        "placeBeam" => "minus",
        "placeCeiling" | "constructOneWayReinforcedConcreteSlab" => "square",
        "placeFoundation" => "layers",
        "placeStair" => "trending-up",
        "shell" => "square-dashed",
        "draft" | "extrudeCrv" | "extrudeWire" => "trending-up",
        "revolve" => "rotate-ccw",
        "loft" | "offsetSurface" => "layers",
        "networkSrf" => "grid-3x3",
        "sweep1" | "sweep2" => "spline",
        "note" => "type",
        _ => match cad_tool_group(id) {
            "measure" => "ruler",
            "edit" => "wrench",
            "more" => "crosshair",
            _ => "shapes",
        },
    }
}

/// 🧾️ One command row: action, argument, category, icon, label, chord and whether it needs a selection.
struct Command {
    action: &'static str,
    argument: Option<(&'static str, &'static str)>,
    group: &'static str,
    icon: &'static str,
    label: (&'static str, &'static str),
    chord: Option<&'static str>,
    selection: bool,
}

impl Command {
    /// 🆔️ The action, with its argument where one action has several rows.
    fn entry(&self) -> String {
        self.argument.map_or_else(|| self.action.to_string(), |(_, value)| format!("{}.{value}", self.action))
    }
}

const fn command(action: &'static str, group: &'static str, icon: &'static str, label: (&'static str, &'static str), chord: Option<&'static str>, selection: bool) -> Command {
    Command { action, argument: None, group, icon, label, chord, selection }
}

const fn choice(action: &'static str, key: &'static str, value: &'static str, icon: &'static str, label: (&'static str, &'static str), chord: Option<&'static str>) -> Command {
    Command { action, argument: Some((key, value)), group: "view", icon, label, chord, selection: false }
}

const COMMANDS: &[Command] = &[
    command("duplicateObject", "edit", "copy", ("Duplicate", "Duplizieren"), None, true),
    command("deleteObject", "edit", "trash-2", ("Delete", "Löschen"), None, true),
    command("groupSelection", "edit", "git-branch", ("Group", "Gruppieren"), Some("mod+g"), true),
    command("ungroupSelection", "edit", "git-branch", ("Ungroup", "Gruppierung aufheben"), Some("mod+shift+g"), true),
    command("copy", "edit", "copy", ("Copy", "Kopieren"), Some("mod+c"), true),
    command("cut", "edit", "scissors", ("Cut", "Ausschneiden"), Some("mod+x"), true),
    command("paste", "edit", "download", ("Paste", "Einfügen"), Some("mod+v"), false),
    command("hideSelection", "edit", "eye-off", ("Hide Selected", "Auswahl ausblenden"), Some("mod+alt+n"), true),
    command("hideOthers", "edit", "eye-off", ("Hide Others", "Andere ausblenden"), Some("mod+alt+shift+n"), true),
    command("showAll", "edit", "eye", ("Show All", "Alle einblenden"), Some("mod+alt+a"), false),
    command("lockSelection", "edit", "lock", ("Lock Selected", "Auswahl sperren"), Some("mod+alt+z"), true),
    command("unlockSelection", "edit", "unlock", ("Unlock Selected", "Auswahl entsperren"), Some("mod+alt+shift+g"), true),
    command("unlockAll", "edit", "unlock", ("Unlock All", "Alle entsperren"), Some("mod+alt+shift+a"), false),
    command("zoomExtents", "view", "maximize", ("Zoom to All", "Alles einpassen"), Some("mod+alt+shift+0"), false),
    command("zoomSelection", "view", "focus", ("Zoom to Selection", "Auswahl einpassen"), Some("mod+alt+shift+9"), true),
    command("isolateSelection", "view", "focus", ("Isolate", "Isolieren"), Some("mod+alt+o"), true),
    command("endIsolation", "view", "eye", ("End Isolation", "Isolieren beenden"), Some("mod+alt+shift+o"), false),
    choice("setStandardView", "view", "top", "camera", ("Top View", "Draufsicht"), Some("mod+alt+shift+1")),
    choice("setStandardView", "view", "bottom", "camera", ("Bottom View", "Untersicht"), Some("mod+alt+shift+2")),
    choice("setStandardView", "view", "front", "camera", ("Front View", "Vorderansicht"), Some("mod+alt+shift+3")),
    choice("setStandardView", "view", "back", "camera", ("Back View", "Rückansicht"), Some("mod+alt+shift+4")),
    choice("setStandardView", "view", "left", "camera", ("Left View", "Ansicht von links"), Some("mod+alt+shift+5")),
    choice("setStandardView", "view", "right", "camera", ("Right View", "Ansicht von rechts"), Some("mod+alt+shift+6")),
    choice("setStandardView", "view", "isometric", "camera", ("Isometric View", "Isometrie"), Some("mod+alt+shift+7")),
    choice("setDisplayMode", "mode", "shaded", "box", ("Shaded", "Schattiert"), Some("mod+alt+s")),
    choice("setDisplayMode", "mode", "shadedEdges", "box", ("Shaded with Edges", "Schattiert mit Kanten"), Some("mod+alt+g")),
    choice("setDisplayMode", "mode", "wireframe", "box", ("Wireframe", "Drahtgitter"), Some("mod+alt+shift+v")),
    choice("setDisplayMode", "mode", "xray", "box", ("X-ray", "Röntgen"), Some("mod+alt+x")),
    command("toggleSun", "view", "sun", ("Sun", "Sonne"), None, false),
    command("loadRawRequest", "file", "upload", ("Import CAD File", "CAD-Datei importieren"), None, false),
    command("saveSelected", "file", "download", ("Export Selection (partial file)", "Auswahl exportieren (Teildatei)"), None, true),
];

fn words((english, german): (&str, &str), terminology: Terminology, locale: Locale) -> String {
    LocalizedLabel::native(english, german).resolve(terminology, locale).to_string()
}

/// 🆔️ The row id of the catalogue entry `entry`.
pub fn cad_catalogue_row_id(entry: &str) -> String {
    format!("{CATALOGUE_MEASURE_ID}.{entry}")
}

/// 🧰️ Every tool the view of `pane` offers: those of its model definition and of the ones it presents.
pub fn cad_window_tools(pane: CadPaneId) -> Vec<&'static InteractionCatalogEntry> {
    presented_model_definition_ids(pane.model_definition_id()).into_iter().flat_map(list_interactions_for_model_definition).collect()
}

fn row(entry: &str, icon: &str, label: String, pressed: bool, chord: Option<&str>, action: ActionDescriptor) -> WindowMeasure {
    WindowMeasure::Toggle { id: cad_catalogue_row_id(entry), icon_id: icon.into(), label: Some(label), pressed, text: chord.map(str::to_string), on_change: action }
}

fn group(id: String, label: String, children: Vec<WindowMeasure>) -> WindowMeasure {
    WindowMeasure::Group { id, label, default_open: Some(true), active_utility_id: None, value: None, min: None, max: None, step: None, ready: None, loading: None, waiting: None, on_change: None, children }
}

/// 🗂️ The catalogue of the window of `pane` as one measure group; it changes only with the language, the view options it
/// marks and the tools on offer. A category without rows is left out.
pub fn cad_window_catalogue(pane: CadPaneId, view: &CadWindowView, terminology: Terminology, locale: Locale) -> WindowMeasure {
    let pane_argument = || ("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string()));
    let mut rows: Vec<(&str, WindowMeasure)> = cad_window_tools(pane)
        .into_iter()
        .map(|tool| {
            let chord = CAD_TOOL_CHORDS.iter().find(|(id, _)| *id == tool.id).map(|(_, chord)| *chord);
            let action = cad_window_action("engagementPossibleSelect", Some(DslValue::object([pane_argument(), ("possibleId".to_string(), DslValue::String(tool.id.clone()))])));
            (cad_tool_group(&tool.id), row(&tool.id, cad_tool_icon(&tool.id), tool.label.resolve(terminology, locale).to_string(), false, chord, action))
        })
        .collect();
    rows.sort_by_cached_key(|(_, entry)| match entry {
        WindowMeasure::Toggle { id, .. } => cad_tool_kind_rank(id.strip_prefix(CATALOGUE_MEASURE_ID).and_then(|id| id.strip_prefix('.')).unwrap_or(id)),
        _ => u8::MAX,
    });
    rows.extend(COMMANDS.iter().map(|command| {
        let action = cad_window_action(command.action, command.argument.map(|(key, value)| DslValue::object([(key.to_string(), DslValue::String(value.to_string()))])));
        let pressed = command.argument == Some(("mode", view.display_mode.as_str()));
        (command.group, row(&command.entry(), command.icon, words(command.label, terminology, locale), pressed, command.chord, action))
    }));
    rows.extend(cad_export_formats().map(|format| {
        let action = cad_window_action("saveCurrent", Some(DslValue::object([("format".to_string(), DslValue::String(format.id.to_string()))])));
        let label = LocalizedLabel::native(&format!("Export {}", format.label_en), &format!("{} exportieren", format.label_de)).resolve(terminology, locale).to_string();
        ("file", row(&format!("saveCurrent.{}", format.id), "download", label, false, None, action))
    }));
    let groups = CAD_CATALOGUE_GROUPS
        .iter()
        .filter_map(|(id, english, german)| {
            let (entries, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut rows).into_iter().partition(|(held, _)| held == id);
            rows = rest;
            (!entries.is_empty()).then(|| group(cad_catalogue_row_id(id), words((*english, *german), terminology, locale), entries.into_iter().map(|(_, entry)| entry).collect()))
        })
        .collect();
    group(CATALOGUE_MEASURE_ID.to_string(), words(("Actions", "Aktionen"), terminology, locale), groups)
}

/// 📌️ What changes in the catalogue between its publications: the running tool and, while nothing is selected, the rows that
/// need a selection with the reason.
pub fn cad_window_catalogue_state(running: Option<&str>, selected_count: usize, terminology: Terminology, locale: Locale) -> WindowEngagementControl {
    let disabled: Vec<String> = if selected_count == 0 { COMMANDS.iter().filter(|command| command.selection).map(|command| cad_catalogue_row_id(&command.entry())).collect() } else { Vec::new() };
    let reason = (!disabled.is_empty()).then(|| words(("Select an object first", "Zuerst ein Objekt auswählen"), terminology, locale));
    WindowEngagementControl::CatalogueState { id: Some("cad-catalogue".into()), running: running.map(str::to_string), disabled, reason }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
