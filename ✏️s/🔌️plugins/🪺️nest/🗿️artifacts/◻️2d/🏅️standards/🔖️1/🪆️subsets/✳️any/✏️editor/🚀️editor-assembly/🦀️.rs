//! 🚀️ The editor manifest.

use super::*;
use semio_plugin::{ActionArgDef, ActionArgOption, ActionDefinition, ActionKind, CapabilityAudience, CommandDefinition, Editor, InteractionRef};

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
    match id {
        "select-next" | "select-previous" | "toggle-pin-on-drop" | "toggle-snapping" | "toggle-labels" | "tool-transform" | "tool-measure" | "measure" | "cancel-gesture" | "canvasPointerDown" | "canvasPointerMove" | "canvasPointerLeave" | "canvasDragOver" | "canvasDragLeave" | "request-import" | "setCamera" | "export-document" | "export-report" | "nest-start" => ActionKind::View,
        _ => ActionKind::Mutation,
    }
}

/// 📇️ The keyboard bindings: `(chord, action id)`.
pub const KEYBINDINGS: &[(&str, &str)] = &[
    ("arrowleft", "nudge-left"),
    ("arrowright", "nudge-right"),
    ("arrowup", "nudge-up"),
    ("arrowdown", "nudge-down"),
    ("shift+arrowleft", "nudge-left-far"),
    ("shift+arrowright", "nudge-right-far"),
    ("shift+arrowup", "nudge-up-far"),
    ("shift+arrowdown", "nudge-down-far"),
    ("r", "rotate-left"),
    ("shift+r", "rotate-right"),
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
    ("alt+arrowup", "align-top"),
    ("alt+arrowdown", "align-bottom"),
    ("alt+h", "align-centre-x"),
    ("alt+v", "align-centre-y"),
    ("shift+h", "distribute-horizontal"),
    ("shift+v", "distribute-vertical"),
    ("]", "select-next"),
    ("[", "select-previous"),
    ("escape", "cancel-gesture"),
    ("enter", "nest-start"),
    ("v", "tool-transform"),
    ("shift+m", "tool-measure"),
    ("o", "toggle-pin-on-drop"),
    ("s", "toggle-snapping"),
    ("b", "toggle-labels"),
    ("mod+o", "request-import"),
];

/// 🖱️ What the canvas host sends: it wires pointers, drops and the camera only for actions the layout window owns, never for commands.
pub const HOST_ACTION_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerLeave", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "canvasDrop", "setCamera"];

/// 🚀️ The editor definition.
pub fn create_nest2d_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(NEST_2D_DIALECT)
        .document(["semio", "nest", "2d"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("layout-dashboard")
        .mode_def(modes::edit::definition())
        .default_mode_id(modes::edit::NEST_2D_EDIT_MODE_ID)
        .tool(tools::nest::definition())
        .tool(tools::nest::curve_fill_definition())
        .tool(tools::nest::sheet_fill_definition())
        .tool(tools::transform::definition())
        .tool(tools::pin::definition())
        .tool(tools::add_part::definition())
        .tool(tools::add_stock::definition())
        .tool(tools::measure::definition())
        .window_kind_def(windows::layout::definition())
        .window_kind_def(windows::parts::definition())
        .window_kind_def(windows::stock::definition())
        .window_kind_def(windows::report::definition())
        .default_layout(modes::edit::layout())
        .panel_tab_def(panels::artifact::definition())
        .panel_tab_def(panels::inspection::definition())
        .interaction(panels::artifact::interaction());
    for window in [windows::layout::WINDOW, windows::parts::WINDOW, windows::stock::WINDOW, windows::report::WINDOW] {
        builder = builder.window_kind_interactions(window, vec![InteractionRef::new(panels::artifact::DOMAIN)]);
    }
    for (key, action) in KEYBINDINGS {
        builder = builder.keybinding(*key, *action);
    }
    for (id, en, de, about_en, about_de) in NEST_2D_ACTIONS {
        let (id, label) = (*id, LocalizedLabel::native(en, de));
        builder = match id {
            _ if HOST_ACTION_IDS.contains(&id) => builder.action_with(ActionDefinition::bounded_catalog(id, label, kind_of(id))),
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
        vec![
            ActionArgOption::new(crate::examples::cabinet_panels::ID, crate::examples::cabinet_panels::label()),
            ActionArgOption::new(crate::examples::sweatshirt_marker::ID, crate::examples::sweatshirt_marker::label()),
            ActionArgOption::new(crate::examples::leather_hide::ID, crate::examples::leather_hide::label()),
            ActionArgOption::new(crate::examples::curved_rails::ID, crate::examples::curved_rails::label()),
        ],
    );
    builder
        .command_args("setActiveExample", vec![example])
        .command_args("add-part", vec![text_arg("id", "Id (blank: next free)", "Id (leer: nächste freie)"), text_arg("label", "Label", "Bezeichnung"), number_arg("width", "Width (mm)", "Breite (mm)", 100.0), number_arg("height", "Height (mm)", "Höhe (mm)", 100.0), number_arg("quantity", "Quantity", "Anzahl", 1.0)])
        .command_args("add-stock", vec![text_arg("id", "Id (blank: next free)", "Id (leer: nächste freie)"), text_arg("label", "Label", "Bezeichnung"), number_arg("width", "Width (mm)", "Breite (mm)", 1000.0), number_arg("height", "Height (mm)", "Höhe (mm)", 500.0), number_arg("quantity", "Quantity", "Anzahl", 1.0), number_arg("cost", "Cost", "Kosten", 0.0)])
        .command_args("delete-part", vec![text_arg("id", "Part (blank: selected)", "Teil (leer: gewähltes)")])
        .command_args("delete-stock", vec![text_arg("id", "Stock (blank: selected)", "Material (leer: gewähltes)")])
        .command_args("change-part", vec![text_arg("id", "Part (blank: selected)", "Teil (leer: gewähltes)"), choice_arg("field", "Field", "Feld", &["label", "quantity", "priority", "value", "material", "thickness", "spacing", "minimumGrade", "grainDegrees", "mirrorable", "orientation", "allowedStockIds"]), text_arg("value", "Value", "Wert")])
        .command_args("change-stock", vec![text_arg("id", "Stock (blank: selected)", "Material (leer: gewähltes)"), choice_arg("field", "Field", "Feld", &["label", "quantity", "cost", "material", "thickness", "grainDegrees", "remnant", "marginLeft", "marginRight", "marginTop", "marginBottom", "width", "height", "outline", "holes", "zones"]), text_arg("value", "Value", "Wert")])
        .command_args("change-rules", vec![choice_arg("field", "Rule", "Regel", &["spacing", "kerf", "objective", "startCorner", "partInHole", "commonLine", "guillotine", "seed", "workLimit", "searchLanes", "curveTolerance", "linearEnabled", "linearGap", "linearPriority"]), text_arg("value", "Value", "Wert")])
        .command_args("place-part", vec![text_arg("id", "Part ID (blank: selected)", "Teil-ID (leer: gewähltes Teil)"), text_arg("stock", "Stock ID", "Material-ID"), text_arg("sheet", "Sheet number (blank: 1)", "Tafelnummer (leer: 1)"), text_arg("copy", "Copy number (blank: next available)", "Stücknummer (leer: nächstes verfügbares)"), text_arg("x", "Centre X (mm)", "Mittelpunkt X (mm)"), text_arg("y", "Centre Y (mm)", "Mittelpunkt Y (mm)")])
        .command_args("move-placements", vec![text_arg("keys", "Copies (blank: selected)", "Stücke (leer: gewählte)"), number_arg("dx", "Right (mm)", "Nach rechts (mm)", 0.0), number_arg("dy", "Up (mm)", "Nach oben (mm)", 0.0)])
        .command_args("rotate-placements", vec![text_arg("keys", "Copies (blank: selected)", "Stücke (leer: gewählte)"), number_arg("degrees", "Angle (°)", "Winkel (°)", 90.0)])
        .command_args("measure", vec![number_arg("ax", "Start x (mm)", "Anfang x (mm)", 0.0), number_arg("ay", "Start y (mm)", "Anfang y (mm)", 0.0), number_arg("bx", "End x (mm)", "Ende x (mm)", 0.0), number_arg("by", "End y (mm)", "Ende y (mm)", 0.0)])
        .command_args("import-document", vec![choice_arg("format", "Format", "Format", &["json", "svg", "dxf", "csv"]), text_arg("content", "File content", "Dateiinhalt")])
        .command_args("request-import", vec![choice_arg("format", "Format (blank: any)", "Format (leer: jedes)", &["json", "svg", "dxf", "csv"])])
        .command_args("export-document", vec![choice_arg("format", "Format", "Format", &["json", "svg", "dxf", "csv"])])
        .command_args("export-report", vec![choice_arg("format", "Format", "Format", &["txt", "json"]), choice_arg("language", "Language (blank: current)", "Sprache (leer: aktuelle)", &["en", "de"])])
        .action_destructive("delete-part")
        .action_destructive("delete-stock")
        .action_destructive("clear-unpinned")
        .action_destructive("setActiveExample")
        .action_destructive("import-document")
        .interactive_jobs(InteractiveJobClassification::Migrated)
        .action_audience("canvasPointerDown", CapabilityAudience::Input)
        .action_audience("canvasPointerMove", CapabilityAudience::Input)
        .action_audience("canvasPointerLeave", CapabilityAudience::Input)
        .action_audience("canvasPointerUp", CapabilityAudience::Input)
        .action_audience("canvasDragOver", CapabilityAudience::Input)
        .action_audience("canvasDragLeave", CapabilityAudience::Input)
        .action_audience("canvasDrop", CapabilityAudience::Input)
        .action_audience("request-import", CapabilityAudience::Chrome)
        .action_audience("setCamera", CapabilityAudience::Chrome)
        .build_definition()
}
