//! 🎼️ Native room-mode command and bounded editor result.

use semio_acoustic_simulation::{modes::{room_modes, ModeKind, RoomModes}, Room};
use semio_framework::{ActionArgDef, ActionKind, CommandDefinition};
use semio_plugin::app::{TableView, TableWindowKit, WindowKit};
use semio_plugin::{surface_name, ui_assembly_error, BuiltNode, DslValue, Locale, LocalizedLabel, UiAssemblyResult, WindowKindDefinition};
use semio_plugin::plugin_app_close_prelude::Fault;
use semio_ui_contract::{column, text, BuiltChildren, Label, UiText};

pub(super) const COMMAND_ID: &str = "analyzeRoomModes";
pub(super) const WINDOW_KEY: &str = "acoustic.room.modes";
const EDITOR_CEILING_HZ: f64 = 200.0;

pub(super) fn command() -> CommandDefinition {
    CommandDefinition::bounded_catalog(
        COMMAND_ID, LocalizedLabel::native("Analyze Room Modes", "Raummoden analysieren"), "plugin", ActionKind::View,
    )
    .with_args([
        ActionArgDef::number("width", LocalizedLabel::native("Width (m)", "Breite (m)")).required(),
        ActionArgDef::number("depth", LocalizedLabel::native("Depth (m)", "Tiefe (m)")).required(),
        ActionArgDef::number("height", LocalizedLabel::native("Height (m)", "Höhe (m)")).required(),
        ActionArgDef::number("temperature", LocalizedLabel::native("Air temperature (°C)", "Lufttemperatur (°C)")).required(),
        ActionArgDef::number("ceilingHz", LocalizedLabel::native("Frequency ceiling (Hz)", "Frequenzobergrenze (Hz)")).required(),
    ])
    .describe(LocalizedLabel::native(
        "Predict the lowest rigid-wall modes of a rectangular room below a frequency ceiling.",
        "Berechnet die tiefsten Moden eines Quaderraums mit schallharten Wänden bis zur Frequenzobergrenze.",
    ))
}

fn kind_id(kind: ModeKind) -> &'static str {
    match kind {
        ModeKind::Axial => "axial",
        ModeKind::Tangential => "tangential",
        ModeKind::Oblique => "oblique",
    }
}

fn encode(result: RoomModes) -> DslValue {
    let modes = result.modes.into_iter().map(|mode| DslValue::object([
        ("indices".into(), DslValue::Array(mode.indices.map(|index| DslValue::json_number(f64::from(index))).into())),
        ("frequencyHz".into(), DslValue::json_number(mode.frequency_hz)),
        ("kind".into(), DslValue::String(kind_id(mode.kind).into())),
    ])).collect();
    DslValue::object([
        ("ceilingHz".into(), DslValue::json_number(result.ceiling_hz)),
        ("modes".into(), DslValue::Array(modes)),
        ("truncated".into(), DslValue::Bool(result.truncated)),
    ])
}

/// 🔢️ Validates the typed analysis arguments and produces the shared room-mode result.
pub(super) fn compute(request: &DslValue) -> Result<DslValue, Fault> {
    let DslValue::Object(entries) = request else {
        return Err(super::wire::invalid_scene("Expected room mode arguments."));
    };
    if entries.len() != 5 {
        return Err(super::wire::invalid_scene("Expected width, depth, height, temperature and ceilingHz."));
    }
    let number = |name| request.get(name).and_then(DslValue::as_f64).filter(|number| number.is_finite())
        .ok_or_else(|| super::wire::invalid_scene(format!("{name} must be a finite number.")));
    let room = Room {
        width: number("width")?,
        depth: number("depth")?,
        height: number("height")?,
        temperature: number("temperature")?,
        relative_humidity: 50.0,
        air_absorption: false,
        boundaries: [[0.0; 6]; 6],
    };
    room_modes(&room, number("ceilingHz")?).map(encode).map_err(super::wire::invalid_scene)
}

/// 🪟️ Declares the native room-mode window independently of the decay table.
pub(super) fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        id: WINDOW_KEY.into(),
        body_key: WINDOW_KEY.into(),
        label: LocalizedLabel::native("Room modes", "Raummoden"),
        ..TableWindowKit::window_kind()
    }
}

fn table(result: &RoomModes, locale: Locale) -> TableView {
    let rows = result.modes.iter().map(|mode| {
        let [x, y, z] = mode.indices;
        let frequency = format!("{:.1}", mode.frequency_hz);
        let frequency = if locale == Locale::De { frequency.replace('.', ",") } else { frequency };
        let kind = match mode.kind {
            ModeKind::Axial => surface_name(locale, "Axial", "Axial"),
            ModeKind::Tangential => surface_name(locale, "Tangential", "Tangential"),
            ModeKind::Oblique => surface_name(locale, "Oblique", "Schräg"),
        };
        vec![format!("({x}, {y}, {z})"), frequency, kind.into()]
    }).collect();
    TableView {
        columns: vec![
            surface_name(locale, "Mode indices", "Modenindizes").into(),
            surface_name(locale, "Frequency (Hz)", "Frequenz (Hz)").into(),
            surface_name(locale, "Mode type", "Modentyp").into(),
        ],
        rows,
    }
}

/// 📊️ Lists the rigid-wall modes for the current document at the editor's 200 Hz ceiling.
pub(super) fn render(room: &Room, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let result = room_modes(room, EDITOR_CEILING_HZ).map_err(|_| ui_assembly_error("acoustic.modes.room"))?;
    let summary = if result.truncated {
        surface_name(locale, "Lowest 64 predicted rigid-wall modes through 200 Hz.", "Die tiefsten 64 vorhergesagten Moden bis 200 Hz für schallharte Wände.")
    } else if result.modes.is_empty() {
        surface_name(locale, "The first predicted mode is above 200 Hz.", "Die erste vorhergesagte Mode liegt über 200 Hz.")
    } else {
        surface_name(locale, "Predicted rigid-wall modes through 200 Hz.", "Vorhergesagte Moden bis 200 Hz für schallharte Wände.")
    };
    let description = text(Label(UiText::clipped(summary)))
        .try_id("acoustic.modes.description").map_err(|_| ui_assembly_error("acoustic.modes.description-id"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.modes.description"))?;
    let mut children = BuiltChildren::default();
    children.try_push(description).map_err(|_| ui_assembly_error("acoustic.modes.status"))?;
    if !result.modes.is_empty() {
        children.try_push(TableWindowKit::render(&table(&result, locale), locale)?)
            .map_err(|_| ui_assembly_error("acoustic.modes.table"))?;
    }
    column()
        .try_id(WINDOW_KEY).map_err(|_| ui_assembly_error("acoustic.modes.id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.modes.children"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.modes.build"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    #[test]
    fn native_command_returns_the_shared_room_mode_shape() {
        let fixture = from_json_str(r#"{"width":5,"depth":4,"height":2.6,"temperature":20,"ceilingHz":100}"#, JsonMemberPolicy::Reject).unwrap();
        let result = compute(&fixture).unwrap();
        assert_eq!(result.get("ceilingHz").and_then(DslValue::as_f64), Some(100.0));
        let first = &result.get("modes").and_then(DslValue::as_array).unwrap()[0];
        let indices = first.get("indices").and_then(DslValue::as_array).unwrap();
        assert_eq!(indices.iter().map(DslValue::as_f64).collect::<Vec<_>>(), [Some(1.0), Some(0.0), Some(0.0)]);
        assert_eq!(first.get("kind").and_then(DslValue::as_str), Some("axial"));
        assert!((first.get("frequencyHz").and_then(DslValue::as_f64).unwrap() - 34.3).abs() < 1e-10);
        let invalid = from_json_str(r#"{"width":5,"depth":4,"height":2.6,"temperature":20,"ceilingHz":501}"#, JsonMemberPolicy::Reject).unwrap();
        assert!(compute(&invalid).is_err());
    }

    #[test]
    fn native_table_lists_tied_modes_with_localized_frequency_values() {
        let mut room = semio_acoustic_simulation::default_scene().room;
        room.width = 4.0;
        room.depth = 4.0;
        room.height = 4.0;
        room.temperature = 20.0;
        let result = room_modes(&room, EDITOR_CEILING_HZ).unwrap();
        let table = table(&result, Locale::De);
        assert_eq!(table.rows[0], ["(0, 0, 1)", "42,9", "Axial"]);
        assert_eq!(table.rows[1], ["(0, 1, 0)", "42,9", "Axial"]);
        assert_eq!(table.rows[2], ["(1, 0, 0)", "42,9", "Axial"]);
        assert!(render(&room, Locale::De).is_ok());
    }
}
