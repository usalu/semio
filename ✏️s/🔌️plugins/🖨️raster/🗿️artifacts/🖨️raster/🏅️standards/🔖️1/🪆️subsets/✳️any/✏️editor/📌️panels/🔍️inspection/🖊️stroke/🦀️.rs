//! 🖊️ Inspector rows of the stroke outline: width, position, opacity and the actions that stroke the pixel selection or
//! the shape of the one selected layer. Every control is a native input, so it takes the keyboard.

use super::*;
use semio_plugin::UiValue;

const POSITIONS: [&str; 3] = ["inside", "center", "outside"];

fn row(key: &str, label: LabelText, input: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(input).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

fn setting(name: &str) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let (command, args) = raster_action("setPaintTool", Some(ui_value_map([("name", ui_value_text(name)?)])?))?;
    Ok((command, args.ok_or_else(capacity)?))
}

fn number(key: &str, name: &str, label: LabelText, value: u32, maximum: u32) -> UiAssemblyResult<BuiltNode> {
    let (command, args) = setting(name)?;
    let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(1.0).max(f64::from(maximum)).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, command, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, label, input)
}

fn action(key: &str, command: &str, label: LabelText, layer_id: &str, enabled: bool) -> UiAssemblyResult<BuiltNode> {
    let target = raster_action(command, Some(ui_value_map([("layerId", ui_value_text(layer_id)?)])?))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.disabled(!enabled).target(activation_target(target)?).try_build().map_err(|_| capacity())
}

/// 🧱️ The stroke rows of `layer`; empty for a layer that offers neither a selection stroke nor a shape outline.
pub(super) fn render(document: &RasterDocument, config: &RasterConfig, layer: &RasterLayerNode, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let id = layer_node_id(layer);
    let shape = matches!(layer, RasterLayerNode::Pixel { content: Some(semio_s_artifact_raster_raster_content::RasterLayerContent::Shape { .. }), .. });
    let selected = config.pixel_selection.as_ref().is_some_and(|selection| selection.layer_id == id && selection.target == config.paint_target && !selection.spans.is_empty());
    if !shape && !selected {
        return Ok(Vec::new());
    }
    let enabled = layer_visible(layer) && layer_protection(&document.layers, id).is_some_and(|policy| policy.editable);
    let tools = &config.paint_tools;
    let mut rows = vec![number("stroke-outline-width", "strokeWidth", labels.stroke_width, tools.stroke_width, crate::config::RASTER_STROKE_OPTION_WIDTH_MAXIMUM)?];
    let (command, args) = setting("strokePosition")?;
    let mut picker = ui::select(text(&tools.stroke_position)?).try_id(format!("{ROOT}.stroke-outline-position.input")).map_err(|_| capacity())?.try_label(labels.stroke_position.as_str()).map_err(|_| capacity())?;
    for (option, label) in POSITIONS.into_iter().zip([labels.stroke_inside, labels.stroke_center, labels.stroke_outside]) {
        picker = picker.try_item(text(option)?, ui_label(label.as_str())?).map_err(|_| capacity())?;
    }
    rows.push(row("stroke-outline-position", labels.stroke_position, picker.try_on_with(Trigger::Change, command, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)?);
    rows.push(number("stroke-outline-opacity", "strokeOpacity", labels.stroke_opacity, tools.stroke_opacity, 100)?);
    if selected {
        rows.push(action("stroke-selection", "strokeSelection", labels.stroke_selection, id, enabled && !(shape && config.paint_target == "pixels"))?);
    }
    if shape {
        rows.push(action("stroke-shape", "strokeShape", labels.stroke_shape, id, enabled)?);
    }
    Ok(rows)
}
