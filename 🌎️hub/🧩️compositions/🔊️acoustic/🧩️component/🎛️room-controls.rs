//! 🎛️ Native controls for room and point parameters.

use semio_framework_value::DslValue;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::{ActionFactory, BuiltNode, Locale, Trigger, UiAssemblyResult, UiMapBuilder, UiValue, ui_assembly_error};
use semio_ui_contract::{self as ui, column, text, BuiltChildren, Label, UiText};

fn label(text: &str) -> UiAssemblyResult<BuiltNode> {
    text_node(text)
}

fn text_node(value: &str) -> UiAssemblyResult<BuiltNode> {
    text(Label(UiText::clipped(value))).try_build().map_err(|_| ui_assembly_error("acoustic.room.text"))
}

fn input(id: &str, title: &str, action: &str, field: &str, value: f64, point_id: Option<&str>, min: f64, max: f64) -> UiAssemblyResult<BuiltNode> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("acoustic.room.args"))?;
    args.push("field".into(), UiValue::Text(UiText::clipped(field))).map_err(|_| ui_assembly_error("acoustic.room.args"))?;
    args.push("group".into(), UiValue::Text(UiText::clipped(action))).map_err(|_| ui_assembly_error("acoustic.room.args"))?;
    if let Some(point_id) = point_id {
        args.push("id".into(), UiValue::Text(UiText::try_from_str(point_id).ok_or_else(|| ui_assembly_error("acoustic.room.point-id"))?)).map_err(|_| ui_assembly_error("acoustic.room.args"))?;
    }
    let (action, args) = ActionFactory::new("s.acoustic.room@1/*#editor").action(super::FIELD, Some(UiValue::Map(args.finish())))?;
    let mut node = ui::input(InputKind::Number).value(UiText::clipped(&value.to_string())).commit(UiText::clipped(semio_ui_contract::UI_NUMBER_TEXT_COMMIT)).min(min).max(max).step(0.1)
        .try_id(id).map_err(|_| ui_assembly_error("acoustic.room.input-id"))?
        .try_on_with(Trigger::Change, action, args.ok_or_else(|| ui_assembly_error("acoustic.room.args"))?).map_err(|_| ui_assembly_error("acoustic.room.input-action"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.room.input"))?;
    node.accessibility.label = Some(Label(UiText::clipped(title)));
    Ok(node)
}

fn select(id: &str, title: &str, action: &str, field: &str, value: &str, items: &[(&str, &str)], point_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("acoustic.room.args"))?;
    args.push("field".into(), UiValue::Text(UiText::clipped(field))).map_err(|_| ui_assembly_error("acoustic.room.args"))?;
    args.push("group".into(), UiValue::Text(UiText::clipped(action))).map_err(|_| ui_assembly_error("acoustic.room.args"))?;
    if let Some(point_id) = point_id { args.push("id".into(), UiValue::Text(UiText::try_from_str(point_id).ok_or_else(|| ui_assembly_error("acoustic.room.point-id"))?)).map_err(|_| ui_assembly_error("acoustic.room.args"))?; }
    let (action, args) = ActionFactory::new("s.acoustic.room@1/*#editor").action(super::FIELD, Some(UiValue::Map(args.finish())))?;
    let mut select = ui::select(UiText::clipped(value)).try_id(id).map_err(|_| ui_assembly_error("acoustic.room.select-id"))?;
    for (value, label) in items { select = select.try_item(UiText::clipped(value), Label(UiText::clipped(label))).map_err(|_| ui_assembly_error("acoustic.room.select-item"))?; }
    let mut node = select.try_on_with(Trigger::Change, action, args.ok_or_else(|| ui_assembly_error("acoustic.room.args"))?).map_err(|_| ui_assembly_error("acoustic.room.select-action"))?.try_build().map_err(|_| ui_assembly_error("acoustic.room.select"))?;
    node.accessibility.label = Some(Label(UiText::clipped(title)));
    Ok(node)
}

fn number(value: &DslValue, key: &str) -> Option<f64> { value.get(key)?.as_f64() }
fn push(children: &mut BuiltChildren, node: BuiltNode) -> UiAssemblyResult<()> {
    children.try_push(node).map_err(|_| ui_assembly_error("acoustic.room.controls"))
}

pub(super) fn render_room(scene: &DslValue, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let mut children = BuiltChildren::default();
    let room = scene.get("room").ok_or_else(|| ui_assembly_error("acoustic.room.missing"))?;
    if let (Some(width), Some(depth), Some(height), Some(temperature)) = (number(room, "width"), number(room, "depth"), number(room, "height"), number(room, "temperature")) {
        push(&mut children, label(say("Room dimensions (m)", "Raummaße (m)"))?)?;
        for (field, value, title) in [("width", width, say("Width (m)", "Breite (m)")), ("depth", depth, say("Depth (m)", "Tiefe (m)")), ("height", height, say("Height (m)", "Höhe (m)"))] {
            push(&mut children, label(title)?)?;
            push(&mut children, input(&format!("acoustic.room.{field}"), title, super::DIMENSIONS, field, value, None, 0.5, 100.0)?)?;
        }
        push(&mut children, label(say("Air temperature (°C)", "Lufttemperatur (°C)"))?)?;
        push(&mut children, input("acoustic.room.temperature", say("Air temperature (°C)", "Lufttemperatur (°C)"), super::TOOL, "temperature", temperature, None, -20.0, 50.0)?)?;
    }
    if let (Some(humidity), Some(DslValue::Bool(enabled))) = (number(room, "relativeHumidity"), room.get("airAbsorption")) {
        push(&mut children, label(say("Relative humidity (%)", "Relative Luftfeuchtigkeit (%)"))?)?;
        push(&mut children, input("acoustic.room.humidity", say("Relative humidity (%)", "Relative Luftfeuchtigkeit (%)"), super::AIR, "relativeHumidity", humidity, None, 10.0, 100.0)?)?;
        push(&mut children, label(say("Air absorption", "Luftabsorption"))?)?;
        push(&mut children, select("acoustic.room.air-absorption", say("Air absorption", "Luftabsorption"), super::AIR, "airAbsorption", if *enabled { "true" } else { "false" }, &[("false", say("Off", "Aus")), ("true", say("On", "An"))], None)?)?;
    }
    if let Some(boundaries) = room.get("boundaries") {
        push(&mut children, label(say("Boundary absorption", "Grenzflächenabsorption"))?)?;
        let bands = ["hz125", "hz250", "hz500", "hz1000", "hz2000", "hz4000"];
        for (boundary, title) in [("left", say("Left", "Links")), ("right", say("Right", "Rechts")), ("front", say("Front", "Vorne")), ("back", say("Back", "Hinten")), ("floor", say("Floor", "Boden")), ("ceiling", say("Ceiling", "Decke"))] {
            let Some(values) = boundaries.get(boundary).and_then(DslValue::as_array) else { continue };
            if values.len() != bands.len() { continue; }
            let Some(numbers) = values.iter().map(DslValue::as_f64).collect::<Option<Vec<_>>>() else { continue };
            push(&mut children, label(title)?)?;
            for ((field, frequency), value) in bands.iter().zip(["125 Hz", "250 Hz", "500 Hz", "1000 Hz", "2000 Hz", "4000 Hz"]).zip(numbers) {
                push(&mut children, label(frequency)?)?;
                push(&mut children, input(&format!("acoustic.room.{boundary}.{field}"), frequency, super::ABSORPTION, field, value, Some(boundary), 0.0, 1.0)?)?;
            }
        }
    }
    column().try_id("acoustic.room.editor").map_err(|_| ui_assembly_error("acoustic.room.id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.room.controls"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.room.editor"))
}

pub(super) const SOURCE_KEYS: [&str; 2] = ["acoustic.room.sources.0", "acoustic.room.sources.1"];
pub(super) const RECEIVER_KEYS: [&str; 1] = ["acoustic.room.receivers.0"];

pub(super) fn render_points(scene: &DslValue, locale: Locale, collection: &str, page: usize) -> UiAssemblyResult<BuiltNode> {
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let mut children = BuiltChildren::default();
    for (collection, heading, action) in [("sources", say("Sources", "Quellen"), super::MOVE_SOURCE), ("receivers", say("Listeners", "Hörpositionen"), super::MOVE_RECEIVER)].into_iter().filter(|(kind, _, _)| *kind == collection) {
        push(&mut children, label(heading)?)?;
        if let Some(points) = scene.get(collection).and_then(DslValue::as_array) {
            for (index, point) in points.iter().enumerate().skip(page * 7).take(if collection == "sources" { 7 } else { 8 }) {
                let Some(id) = point.get("id").and_then(DslValue::as_str) else { continue };
                let Some(position) = point.get("position") else { continue };
                let (Some(x), Some(y), Some(z)) = (number(position, "x"), number(position, "y"), number(position, "z")) else { continue };
                push(&mut children, label(id)?)?;
                for (field, value, title) in [("x", x, "X (m)"), ("y", y, "Y (m)"), ("z", z, "Z (m)")] {
                    push(&mut children, label(title)?)?;
                    push(&mut children, input(&format!("acoustic.room.{collection}.{index}.{field}"), title, action, field, value, Some(id), 0.0, 100.0)?)?;
                }
                if collection == "sources" {
                    if let Some(power) = number(point, "power") {
                        push(&mut children, label(say("Relative power", "Relative Leistung"))?)?;
                        push(&mut children, input(&format!("acoustic.room.{collection}.{index}.power"), say("Relative power", "Relative Leistung"), super::SOURCE_POWER, "power", power, Some(id), 0.01, 100.0)?)?;
                    }
                    if let (Some(heading), Some(directivity)) = (number(point, "heading"), point.get("directivity").and_then(DslValue::as_str)) {
                        push(&mut children, label(say("Source heading (°)", "Quellenrichtung (°)"))?)?;
                        push(&mut children, input(&format!("acoustic.room.{collection}.{index}.heading"), say("Source heading (°)", "Quellenrichtung (°)"), super::SOURCE_DIRECTIVITY, "heading", heading, Some(id), -180.0, 180.0)?)?;
                        push(&mut children, label(say("Source directivity", "Quellenrichtwirkung"))?)?;
                        push(&mut children, select(&format!("acoustic.room.{collection}.{index}.directivity"), say("Source directivity", "Quellenrichtwirkung"), super::SOURCE_DIRECTIVITY, "directivity", directivity, &[("omni", say("Omnidirectional", "Kugel")), ("cardioid", say("Cardioid", "Niere"))], Some(id))?)?;
                    }
                } else if let Some(heading) = number(point, "heading") {
                    push(&mut children, label(say("Listener heading (°)", "Hörerausrichtung (°)"))?)?;
                    push(&mut children, input(&format!("acoustic.room.{collection}.{index}.heading"), say("Listener heading (°)", "Hörerausrichtung (°)"), super::RECEIVER_HEADING, "heading", heading, Some(id), -180.0, 180.0)?)?;
                }
            }
        }
    }
    column().try_id(if collection == "sources" { SOURCE_KEYS[page] } else { RECEIVER_KEYS[page] }).map_err(|_| ui_assembly_error("acoustic.points.id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.points.controls"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.points.editor"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_room_has_native_controls_in_both_languages() {
        let scene = super::super::AcousticSnapshot::default().scene;
        assert!(render_room(&scene, Locale::En).is_ok());
        assert!(render_room(&scene, Locale::De).is_ok());
    }
    #[test]
    fn full_page_with_maximum_utf8_identifiers_fits_native_body_budget() {
        let mut scene = super::super::super::wire::decode_scene(&super::super::AcousticSnapshot::default().scene).unwrap();
        let source = scene.sources[0].clone();
        let receiver = scene.receivers[0].clone();
        scene.sources = (0..8).map(|index| {
            let mut item = source.clone();
            item.id = format!("{}{}", "🎵".repeat(127), char::from_u32(0x1f300 + index).unwrap());
            assert_eq!(item.id.len(), 512);
            item
        }).collect();
        scene.receivers = (0..8).map(|index| {
            let mut item = receiver.clone();
            item.id = format!("{}{}", "🎵".repeat(127), char::from_u32(0x1f310 + index).unwrap());
            assert_eq!(item.id.len(), 512);
            item
        }).collect();
        assert!(semio_acoustic_simulation::validate_scene(&scene).is_empty());
        let scene = super::super::super::wire::encode_scene(scene);
        for locale in [Locale::En, Locale::De] {
            let room = render_room(&scene, locale).expect("room controls");
            assert!(1 + room.children.len() <= semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET);
            drop(room);
            for (collection, pages) in [("sources", 2), ("receivers", 1)] {
                for page in 0..pages {
                    let points = render_points(&scene, locale, collection, page).expect("point controls");
                    assert!(1 + points.children.len() <= semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET);
                    let expected = scene.get(collection).and_then(DslValue::as_array).unwrap().iter().skip(page * 7).take(if collection == "sources" { 7 } else { 8 });
                    for point in expected {
                        let id = point.get("id").and_then(DslValue::as_str).unwrap();
                        assert!(points.children.iter().flat_map(|node| node.bindings.iter()).any(|binding| match &binding.args {
                            Some(UiValue::Map(args)) => args.iter().any(|(key, value)| key.as_str() == "id" && matches!(value, UiValue::Text(text) if text.as_str() == id)),
                            _ => false,
                        }));
                    }
                }
            }
        }
    }

}
