//! 🪄️ The inspector section of the width stops: per stop its position and both widths, then add and reset. The built nodes
//! are Rust only, as the inspector is; `🟦️.ts` twins the rows.
use super::*;
use semio_s_artifact_draw_drawing_geometry::width_profile::{WidthStop, MAXIMUM_WIDTH_STOPS};

/// 🧾️ One row of numbers per stop: field name and shown value; positions show in percent.
pub fn width_profile_rows(stops: &[WidthStop]) -> Vec<[(&'static str, f64); 3]> {
    stops.iter().take(MAXIMUM_WIDTH_STOPS).map(|stop| [("at", stop.at * 100.0), ("left", stop.left), ("right", stop.right)]).collect()
}

fn edit(layer_id: &str, fields: Vec<(&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut entries = vec![("layerId", ui_value_text(layer_id)?)];
    entries.extend(fields);
    ui_value_map(entries)
}

/// 📤️ A number field sends its value as `value` beside `field`; the args bridge turns the pair into `at` (percent divided
/// by 100), `left` or `right`.
pub fn width_profile_items(layer_id: &str, stops: &[WidthStop], disabled: bool, labels: &DrawingPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut items = Vec::new();
    for (index, row) in width_profile_rows(stops).into_iter().enumerate() {
        let id = format!("{ROOT}.width-profile.{index}");
        let mut node = ui::tree_item(ui::Label(text(&format!("{} {}", labels.width_stop.as_str(), index + 1))?)).default_open(true).try_id(&id).map_err(|_| error())?;
        for ((field, value), label) in row.into_iter().zip([labels.width_position, labels.width_left, labels.width_right]) {
            let kind = if field == "at" { "move" } else { "resize" };
            let args = edit(layer_id, vec![("kind", ui_value_text(kind)?), ("index", ui_value_number(index as f64)), ("field", ui_value_text(field)?)])?;
            let (action, args) = drawing_play_action("editWidthProfile", Some(args))?;
            let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(0.0).step(if field == "at" { 1.0 } else { 0.1 }).commit(text("blur")?).disabled(disabled)
                .try_id(format!("{id}.{field}")).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?
                .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
            node = node.try_child(input).map_err(|_| error())?;
        }
        if !disabled {
            let args = edit(layer_id, vec![("kind", ui_value_text("remove")?), ("index", ui_value_number(index as f64))])?;
            node = node.try_child(semio_plugin::tree_item_with_action(format!("{id}.remove"), ui::Label(text(labels.width_stop_remove.as_str())?), None, drawing_play_action("editWidthProfile", Some(args))?)?).map_err(|_| error())?;
        }
        items.push(node.try_build().map_err(|_| error())?);
    }
    if !disabled {
        if stops.len() < MAXIMUM_WIDTH_STOPS {
            items.push(action_row("width-profile.add", labels.width_stop_add, "editWidthProfile", Some(edit(layer_id, vec![("kind", ui_value_text("add")?)])?))?);
        }
        if !stops.is_empty() {
            items.push(action_row("width-profile.reset", labels.width_reset, "editWidthProfile", Some(edit(layer_id, vec![("kind", ui_value_text("reset")?)])?))?);
        }
    }
    Ok(items)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
