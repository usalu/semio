//! 📐️ The Canvas Size and Image Size forms: typed sides, anchor, resampling filter and kept proportions are session state,
//! and one row applies each form as its document command.
use super::*;
use semio_plugin::UiValue;
use semio_s_artifact_raster_raster_editor_session::config::{RASTER_CANVAS_ANCHORS, RASTER_RESAMPLING_FILTERS};
use semio_s_artifact_raster_raster_editor_session::ui_value_number;

fn row(key: &str, label: LabelText, child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(child).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

fn option(field: &str) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let (action, args) = raster_action("setSizeOption", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
    Ok((action, args.ok_or_else(capacity)?))
}

fn side(key: &str, field: &str, label: LabelText, value: u32) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option(field)?;
    let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(1.0).max(16_384.0).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, label, input)
}

fn choice(key: &str, field: &str, label: LabelText, value: &str, items: &[(&str, LabelText)]) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option(field)?;
    let mut input = ui::select(text(value)?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?;
    for (item, name) in items {
        input = input.try_item(text(item)?, ui_label(name.as_str())?).map_err(|_| capacity())?;
    }
    row(key, label, input.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)
}

fn constrain(key: &str, on: bool, labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option("constrain")?;
    let input = ui::toggle(on).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(labels.constrain_proportions.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, labels.constrain_proportions, input)
}

fn apply(key: &str, label: LabelText, command: &str, width: u32, height: u32, choice: (&'static str, &str)) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("width", ui_value_number(f64::from(width))), ("height", ui_value_number(f64::from(height))), (choice.0, ui_value_text(choice.1)?), ("constrain", UiValue::Bool(false))])?;
    let target = raster_action(command, Some(args))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.target(activation_target(target)?).try_build().map_err(|_| capacity())
}

/// 📌️ The pivot and kept proportions the numeric transform fields apply with.
pub(super) fn transform_options(config: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let form = &config.size_options;
    let names = [labels.anchor_top_left, labels.anchor_top, labels.anchor_top_right, labels.anchor_left, labels.anchor_center, labels.anchor_right, labels.anchor_bottom_left, labels.anchor_bottom, labels.anchor_bottom_right];
    let pivots: Vec<_> = RASTER_CANVAS_ANCHORS.into_iter().zip(names).collect();
    let (action, args) = option("constrainTransform")?;
    let keep = ui::toggle(form.constrain_transform).try_id(format!("{ROOT}.transform-constrain.input")).map_err(|_| capacity())?.try_label(labels.constrain_proportions.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    Ok(vec![choice("transform-pivot", "pivot", labels.transform_pivot, &form.pivot, &pivots)?, row("transform-constrain", labels.constrain_proportions, keep)?])
}

/// 🎛️ The rows of the canvas size section and of the image size section.
pub(super) fn render(document: &RasterDocument, config: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<[Vec<BuiltNode>; 2]> {
    let form = config.size_options.against(document.canvas.width, document.canvas.height);
    let anchor_names = [labels.anchor_top_left, labels.anchor_top, labels.anchor_top_right, labels.anchor_left, labels.anchor_center, labels.anchor_right, labels.anchor_bottom_left, labels.anchor_bottom, labels.anchor_bottom_right];
    let filter_names = [labels.resample_nearest, labels.resample_bilinear, labels.resample_bicubic, labels.resample_lanczos];
    let anchors: Vec<_> = RASTER_CANVAS_ANCHORS.into_iter().zip(anchor_names).collect();
    let filters: Vec<_> = RASTER_RESAMPLING_FILTERS.into_iter().zip(filter_names).collect();
    let turn = |key: &str, label: LabelText, operation: &str| -> UiAssemblyResult<BuiltNode> {
        let target = raster_action("transformCanvas", Some(ui_value_map([("operation", ui_value_text(operation)?)])?))?;
        ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.target(activation_target(target)?).try_build().map_err(|_| capacity())
    };
    Ok([
        vec![
            side("canvas-width", "canvasWidth", labels.canvas_width, form.canvas_width)?,
            side("canvas-height", "canvasHeight", labels.canvas_height, form.canvas_height)?,
            choice("canvas-anchor", "anchor", labels.anchor, &form.anchor, &anchors)?,
            constrain("canvas-constrain", form.constrain, labels)?,
            apply("canvas-apply", labels.apply_canvas_size, "changeCanvasSize", form.canvas_width, form.canvas_height, ("anchor", &form.anchor))?,
            turn("canvas-rotate-clockwise", labels.canvas_rotate_clockwise, "rotateClockwise")?,
            turn("canvas-rotate-counterclockwise", labels.canvas_rotate_counterclockwise, "rotateCounterclockwise")?,
            turn("canvas-rotate-half", labels.canvas_rotate_half, "rotate180")?,
            turn("canvas-flip-horizontal", labels.canvas_flip_horizontal, "flipHorizontal")?,
            turn("canvas-flip-vertical", labels.canvas_flip_vertical, "flipVertical")?,
        ],
        vec![
            side("image-width", "imageWidth", labels.image_width, form.image_width)?,
            side("image-height", "imageHeight", labels.image_height, form.image_height)?,
            choice("image-filter", "filter", labels.resampling, &form.filter, &filters)?,
            constrain("image-constrain", form.constrain, labels)?,
            apply("image-apply", labels.apply_image_size, "resizeImage", form.image_width, form.image_height, ("filter", &form.filter))?,
        ],
    ])
}
