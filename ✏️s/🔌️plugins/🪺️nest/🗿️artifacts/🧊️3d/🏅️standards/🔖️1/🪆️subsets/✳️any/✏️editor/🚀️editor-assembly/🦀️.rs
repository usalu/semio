//! 🚀️ The editor manifest.

use super::*;
use semio_plugin::{ActionArgDef, ActionArgOption, ActionDefinition, ActionKind, ActionRef, CapabilityAudience, CommandDefinition, Editor, InteractionRef};

fn text_arg(key: &'static str, en: &'static str, de: &'static str) -> ActionArgDef {
    ActionArgDef::text(key, LocalizedLabel::native(en, de))
}

fn number_arg(key: &'static str, en: &'static str, de: &'static str, value: f64) -> ActionArgDef {
    ActionArgDef::number(key, LocalizedLabel::native(en, de)).default_value(&value)
}

fn choice_arg(key: &'static str, en: &'static str, de: &'static str, options: &[&'static str]) -> ActionArgDef {
    ActionArgDef::select(key, LocalizedLabel::native(en, de), options.iter().map(|option| ActionArgOption::new(*option, LocalizedLabel::native(option, option))).collect())
}

fn kind_of(id: &str) -> ActionKind {
    let view = ["select-", "toggle-", "tool-", "measure", "cancel-", "setCamera", "orbit-", "zoom-", "frame-", "section-", "load-step-", "set-load-step", "set-waiting-page", "export-", "nest-start"];
    if view.iter().any(|prefix| id.starts_with(prefix)) { ActionKind::View } else { ActionKind::Mutation }
}

const LAYOUT_ACTIONS: &[&str] = &[
    "setCamera",
    "translateSelection",
    "rotateSelection",
    "orbit-left",
    "orbit-right",
    "orbit-up",
    "orbit-down",
    "zoom-in",
    "zoom-out",
    "frame-all",
];

/// 📇️ The keyboard bindings: `(chord, action id)`.
pub const KEYBINDINGS: &[(&str, &str)] = &[
    ("arrowleft", "nudge-left"),
    ("arrowright", "nudge-right"),
    ("arrowup", "nudge-back"),
    ("arrowdown", "nudge-front"),
    ("pageup", "nudge-up"),
    ("pagedown", "nudge-down"),
    ("shift+arrowleft", "nudge-left-far"),
    ("shift+arrowright", "nudge-right-far"),
    ("shift+arrowup", "nudge-back-far"),
    ("shift+arrowdown", "nudge-front-far"),
    ("shift+pageup", "nudge-up-far"),
    ("shift+pagedown", "nudge-down-far"),
    ("r", "rotate-left"),
    ("shift+r", "rotate-right"),
    ("t", "rotate-tip"),
    ("m", "mirror"),
    ("delete", "unplace"),
    ("backspace", "unplace"),
    ("shift+delete", "clear-unpinned"),
    ("p", "pin"),
    ("u", "unpin"),
    ("shift+p", "pin-all"),
    ("shift+u", "unpin-all"),
    ("mod+d", "duplicate"),
    ("k", "compact"),
    ("f", "fill-remaining"),
    ("alt+arrowleft", "align-left"),
    ("alt+arrowright", "align-right"),
    ("alt+arrowup", "align-back"),
    ("alt+arrowdown", "align-front"),
    ("alt+pageup", "align-top"),
    ("alt+pagedown", "align-bottom"),
    ("alt+h", "align-centre-x"),
    ("alt+v", "align-centre-y"),
    ("shift+x", "distribute-x"),
    ("shift+y", "distribute-y"),
    ("shift+z", "distribute-z"),
    ("]", "select-next"),
    ("[", "select-previous"),
    ("g", "toggle-hold"),
    ("escape", "cancel-gesture"),
    ("enter", "nest-start"),
    ("v", "tool-transform"),
    ("shift+m", "measure-selection"),
    ("o", "toggle-pin-on-drop"),
    ("s", "toggle-snapping"),
    ("b", "toggle-labels"),
    ("j", "orbit-left"),
    ("l", "orbit-right"),
    ("i", "orbit-up"),
    ("shift+i", "orbit-down"),
    ("=", "zoom-in"),
    ("-", "zoom-out"),
    ("0", "frame-all"),
    ("x", "section-x"),
    ("y", "section-y"),
    ("z", "section-z"),
    ("'", "section-forward"),
    (";", "section-back"),
    (".", "load-step-next"),
    (",", "load-step-previous"),
    ("/", "load-step-all"),
];

/// 🚀️ The editor definition.
pub fn create_nest3d_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(NEST_3D_DIALECT)
        .document(["semio", "nest", "3d"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("box")
        .mode_def(modes::edit::definition())
        .default_mode_id(modes::edit::NEST_3D_EDIT_MODE_ID)
        .tool(tools::nest::definition(&[windows::layout::WINDOW, windows::parts::WINDOW, windows::containers::WINDOW, windows::report::WINDOW]))
        .tool(tools::nest::fill_definition(&[windows::layout::WINDOW, windows::parts::WINDOW, windows::containers::WINDOW, windows::report::WINDOW]))
        .tool(tools::transform::definition())
        .tool(tools::measure::definition())
        .window_kind_def(windows::layout::definition())
        .window_kind_def(windows::parts::definition())
        .window_kind_def(windows::containers::definition())
        .window_kind_def(windows::report::definition())
        .default_layout(modes::edit::layout())
        .panel_tab_def(panels::artifact::definition())
        .panel_tab_def(panels::inspection::definition())
        .interaction(panels::artifact::interaction());
    for window in [windows::layout::WINDOW, windows::parts::WINDOW, windows::containers::WINDOW, windows::report::WINDOW] {
        builder = builder.window_kind_interactions(window, vec![InteractionRef::new(panels::artifact::DOMAIN)]);
    }
    builder = builder.window_kind_action_refs(windows::layout::WINDOW, LAYOUT_ACTIONS.iter().copied().map(ActionRef::new).collect());
    for (key, action) in KEYBINDINGS {
        builder = builder.keybinding(*key, *action);
    }
    for (id, en, de, about_en, about_de) in NEST_3D_ACTIONS {
        let (id, label) = (*id, LocalizedLabel::native(en, de));
        builder = match id {
            id if LAYOUT_ACTIONS.contains(&id) => builder.action_with(ActionDefinition::bounded_catalog(id, label, kind_of(id))),
            "setActiveExample" => builder.command(CommandDefinition::new(id, label, "document", "panel-left", kind_of(id))),
            _ => builder.command(CommandDefinition::bounded_catalog(id, label, "document", kind_of(id))),
        };
        if !about_en.is_empty() {
            builder = builder.action_describe(id, LocalizedLabel::native(about_en, about_de));
        }
    }
    let example = ActionArgDef::select(
        "exampleId",
        LocalizedLabel::native("Example", "Beispiel"),
        crate::examples::example_source_slice()
            .iter()
            .map(|source| ActionArgOption::new(source.id(), source.label().clone()))
            .collect::<Vec<_>>(),
    );
    let size = |width: f64, depth: f64, height: f64| vec![text_arg("id", "Id (blank: next free)", "Id (leer: nächste freie)"), text_arg("label", "Label", "Bezeichnung"), number_arg("width", "Width (mm)", "Breite (mm)", width), number_arg("depth", "Depth (mm)", "Tiefe (mm)", depth), number_arg("height", "Height (mm)", "Höhe (mm)", height), number_arg("quantity", "Quantity", "Anzahl", 1.0)];
    let keys = || text_arg("keys", "Copies (blank: selected)", "Stücke (leer: gewählte)");
    builder
        .command_args("setActiveExample", vec![example])
        .command_args("add-part", [size(100.0, 100.0, 100.0), vec![number_arg("mass", "Mass (kg)", "Masse (kg)", 1.0)]].concat())
        .command_args("add-container", [size(1200.0, 800.0, 1500.0), vec![number_arg("cost", "Cost", "Kosten", 0.0)]].concat())
        .command_args("delete-part", vec![text_arg("id", "Part (blank: selected)", "Teil (leer: gewähltes)")])
        .command_args("delete-container", vec![text_arg("id", "Container (blank: selected)", "Behälter (leer: gewählter)")])
        .command_args("change-part", vec![text_arg("id", "Part (blank: selected)", "Teil (leer: gewähltes)"), choice_arg("field", "Field", "Feld", &["label", "quantity", "priority", "value", "mass", "orientation", "stackable", "fragile", "maxLoad", "group", "unloadOrder", "clearance", "material", "allowedContainers", "width", "depth", "height"]), text_arg("value", "Value", "Wert")])
        .command_args("change-container", vec![text_arg("id", "Container (blank: selected)", "Behälter (leer: gewählter)"), choice_arg("field", "Field", "Feld", &["label", "quantity", "cost", "maxMass", "wallClearance", "material", "loadingSide", "shapeKind", "width", "depth", "height", "radius", "scaleX", "scaleY", "scaleZ"]), text_arg("value", "Value", "Wert")])
        .command_args("add-obstacle", vec![text_arg("id", "Container (blank: selected)", "Behälter (leer: gewählter)"), text_arg("value", "Obstacle ID", "Hindernis-ID").required()])
        .command_args("change-obstacle", vec![text_arg("id", "Container (blank: selected)", "Behälter (leer: gewählter)"), text_arg("obstacle", "Obstacle ID", "Hindernis-ID").required(), choice_arg("field", "Field", "Feld", &["x", "y", "z", "width", "depth", "height"]), text_arg("value", "Value (mm)", "Wert (mm)").required()])
        .command_args("delete-obstacle", vec![text_arg("id", "Container (blank: selected)", "Behälter (leer: gewählter)"), text_arg("value", "Obstacle ID", "Hindernis-ID").required()])
        .command_args("change-rules", vec![choice_arg("field", "Rule", "Regel", &["clearance", "objective", "minSupportRatio", "gravity", "balanceX", "balanceY", "lifoUnload", "noInterlocking", "cavityNesting", "workLimit", "seed", "targetVolume", "searchLanes", "stallRounds"]), text_arg("value", "Value", "Wert")])
        .command_args("move-placements", vec![keys(), number_arg("dx", "Right (mm)", "Nach rechts (mm)", 0.0), number_arg("dy", "Back (mm)", "Nach hinten (mm)", 0.0), number_arg("dz", "Up (mm)", "Nach oben (mm)", 0.0)])
        .command_args("rotate-placements", vec![keys(), number_arg("degrees", "Angle (°)", "Winkel (°)", 90.0), choice_arg("axis", "Axis", "Achse", &["x", "y", "z"])])
        .command_args("mirror", vec![keys(), choice_arg("axis", "Axis", "Achse", &["x", "y"])])
        .command_args("measure", vec![number_arg("ax", "Start x (mm)", "Anfang x (mm)", 0.0), number_arg("ay", "Start y (mm)", "Anfang y (mm)", 0.0), number_arg("az", "Start z (mm)", "Anfang z (mm)", 0.0), number_arg("bx", "End x (mm)", "Ende x (mm)", 0.0), number_arg("by", "End y (mm)", "Ende y (mm)", 0.0), number_arg("bz", "End z (mm)", "Ende z (mm)", 0.0)])
        .command_args("set-waiting-page", vec![number_arg("value", "Waiting copies page", "Seite wartender Stücke", 1.0)])
        .command_args("set-load-step", vec![number_arg("value", "Step (0: all)", "Schritt (0: alle)", 0.0)])
        .command_args("import-document", vec![choice_arg("format", "Format", "Format", &["json", "stl", "obj"]), text_arg("content", "File content", "Dateiinhalt").required(), text_arg("id", "Part id", "Teil-Id"), number_arg("quantity", "Quantity", "Anzahl", 1.0), number_arg("scale", "Millimetres per unit", "Millimeter je Einheit", 1.0)])
        .command_args("import-target", vec![choice_arg("format", "Format", "Format", &["stl", "obj"]), text_arg("content", "File content", "Dateiinhalt").required(), text_arg("id", "Target id", "Ziel-Id"), number_arg("quantity", "Quantity", "Anzahl", 1.0), number_arg("scale", "Millimetres per unit", "Millimeter je Einheit", 1.0)])
        .command_args("export-document", vec![choice_arg("format", "Format", "Format", &["json", "stl", "stl-ascii", "obj", "3mf", "csv", "report-json", "txt"]), choice_arg("language", "Language (blank: current)", "Sprache (leer: aktuelle)", &["en", "de"])])
        .action_destructive("delete-part")
        .action_destructive("delete-container")
        .action_destructive("delete-obstacle")
        .action_destructive("clear-unpinned")
        .action_destructive("setActiveExample")
        .action_destructive("import-document")
        .interactive_jobs(InteractiveJobClassification::Migrated)
        .action_audience("translateSelection", CapabilityAudience::Input)
        .action_audience("rotateSelection", CapabilityAudience::Input)
        .action_audience("setCamera", CapabilityAudience::Chrome)
        .build_definition()
}
