//! 🌈️ Native pixel operations dispatch the same semantic commands as every other host.
use super::*;
use semio_plugin::UiValue;
use semio_s_artifact_raster_raster_editor_session::{ui_value_bool, ui_value_number};
use semio_s_artifact_raster_raster_editor_session::config::filter_draft_active;
use semio_s_artifact_raster_raster_editor_controls::{parameter_uses_percent, PREVIEW_PIXELS_MAXIMUM};

fn action(key: &str, command: &str, label: LabelText, id: &str, enabled: bool, mut args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    args.push(("layerId", ui_value_text(id)?));
    let target = raster_action(command, Some(ui_value_map(args)?))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.disabled(!enabled).target(activation_target(target)?).try_build().map_err(|_| capacity())
}

fn control(key: &str, label: LabelText, input: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(input).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

/// 🫧️ Whether the session holds a filter draft for this pixel layer: the panel then shows only the filter, like a dialog.
pub(super) fn drafting(config: &RasterConfig, layer: &RasterLayerNode) -> bool {
    matches!(layer, RasterLayerNode::Pixel { .. }) && config.paint_target == "pixels" && filter_draft_active(&config.filter_kind, config.filter_params())
}

fn filterable(document: &RasterDocument, layer: &RasterLayerNode) -> bool {
    layer_visible(layer) && layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable)
}

/// 🎛️ The filter section of a pixel layer: the picker, every parameter of the chosen filter, the layer histogram, Apply
/// and, with a draft, Cancel. Empty for other layers.
pub(super) fn filter(document: &RasterDocument, config: &RasterConfig, layer: &RasterLayerNode, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    if !matches!(layer, RasterLayerNode::Pixel { .. }) {
        return Ok(Vec::new());
    }
    let id = layer_node_id(layer);
    let enabled = filterable(document, layer) && config.paint_target == "pixels";
    let kind = config.filter_kind.as_str();
    let mut rows = Vec::new();
    let (command, args) = raster_action("setFilterKind", Some(ui_value_map([])?))?;
    let mut picker = ui::select(text(kind)?).try_id(format!("{ROOT}.filter-kind.input")).map_err(|_| capacity())?.try_label(labels.filter.as_str()).map_err(|_| capacity())?;
    for (option, label) in [("invert", labels.invert_pixels), ("grayscale", labels.grayscale), ("clear", labels.clear_pixels), ("flipHorizontal", labels.flip_horizontal), ("flipVertical", labels.flip_vertical), ("brightness", labels.brightness), ("contrast", labels.contrast), ("saturation", labels.saturation), ("gamma", labels.gamma), ("levels", labels.levels), ("curves", labels.curves), ("hueSaturation", labels.hue_saturation), ("colorBalance", labels.color_balance), ("threshold", labels.threshold), ("posterize", labels.posterize), ("noise", labels.noise), ("exposure", labels.exposure), ("vibrance", labels.vibrance), ("lut", labels.colour_lookup), ("blur", labels.blur), ("sharpen", labels.sharpen), ("gaussianBlur", labels.gaussian_blur), ("unsharpMask", labels.unsharp_mask), ("decontaminate", labels.decontaminate)] {
        picker = picker.try_item(text(option)?, ui_label(label.as_str())?).map_err(|_| capacity())?;
    }
    rows.push(control("filter-kind", labels.filter, picker.try_on_with(Trigger::Change, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)?);
    let bind = |name: &str, value: Option<UiValue>| {
        let mut args = vec![("name", ui_value_text(name)?)];
        if let Some(value) = value { args.push(("value", value)); }
        raster_action("setFilterParameter", Some(ui_value_map(args)?))
    };
    if let Some(Some((min, max))) = crate::config::filter_range(kind) {
        let percent = parameter_uses_percent(kind, "amount");
        let (command, args) = bind(if percent { "amount.percent" } else { "amount" }, None)?;
        let amount = config.filter_params().get("amount").and_then(semio_framework_value::DslValue::as_f64).unwrap_or(0.0);
        let (value, min, max, step) = if percent {
            ((amount * 10_000.0).round() / 100.0, min * 100.0, max * 100.0, 1.0)
        } else {
            (amount, min, max, if matches!(kind, "blur" | "decontaminate") { 1.0 } else if kind == "gaussianBlur" { 0.1 } else { 0.01 })
        };
        let label = labels.filter_amount.as_str();
        let input_label = if percent { format!("{label} (%)") } else { label.to_owned() };
        rows.push(control("filter-amount", labels.filter_amount, ui::input(InputKind::Number).value(text(&value.to_string())?).min(min).max(max).step(step).commit(text("blur")?).try_id(format!("{ROOT}.filter-amount.input")).map_err(|_| capacity())?.try_label(input_label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)?);
    } else if kind == "unsharpMask" {
        for ((name, min, max, default), label) in crate::config::RASTER_UNSHARP_PARAMETERS.into_iter().zip([labels.filter_amount, labels.filter_radius, labels.filter_threshold]) {
            let (command, args) = bind(name, None)?;
            let value = config.filter_params().get(name).and_then(semio_framework_value::DslValue::as_f64).unwrap_or(default);
            let key = format!("filter-{name}");
            rows.push(control(&key, label, ui::input(InputKind::Number).value(text(&value.to_string())?).min(min).max(max).step(if name == "radius" { 0.1 } else { 1.0 }).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)?);
        }
    } else {
        let stated = |name: &str| config.filter_params().get(name).cloned();
        let prefix = format!("{ROOT}.filter");
        rows.extend(parameters::Editor { kind, prefix: &prefix, stated: &stated, mixed: &|_| false, bind: &bind, layers: &[], enabled, live: false, labels }.rows()?);
    }
    let image = parameters::layer_image(document, layer);
    if let Some(image) = image.as_deref() {
        let channel = config.filter_params().get("channel").and_then(semio_framework_value::DslValue::as_str).unwrap_or("rgb");
        rows.extend(parameters::histogram_row(&format!("{ROOT}.filter-histogram"), image, channel, labels)?);
    }
    rows.push(action("apply-filter", "applyFilter", labels.apply_filter, id, enabled, vec![("filter", ui_value_text("currentFilterConfiguration")?), ("params", ui_value_map([])?)])?);
    if filter_draft_active(kind, config.filter_params()) {
        let target = bind("", Some(UiValue::Null))?;
        rows.push(ui::tree_item(ui_label(labels.cancel_filter.as_str())?).try_id(format!("{ROOT}.cancel-filter")).map_err(|_| capacity())?.target(activation_target(target)?).try_build().map_err(|_| capacity())?);
        if image.as_ref().is_some_and(|image| u64::from(image.width) * u64::from(image.height) > PREVIEW_PIXELS_MAXIMUM) {
            rows.push(ui::tree_item(ui_label(labels.reduced_preview.as_str())?).try_id(format!("{ROOT}.reduced-preview")).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?);
        }
    }
    Ok(rows)
}

/// 🪄️ The rows that make, refine and use the pixel selection of a pixel layer or a mask.
pub(super) fn selection(document: &RasterDocument, config: &RasterConfig, layer: &RasterLayerNode, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let id = layer_node_id(layer);
    let pixel = matches!(layer, RasterLayerNode::Pixel { .. });
    let masked = matches!(layer, RasterLayerNode::Pixel { mask: Some(_), .. } | RasterLayerNode::Group { mask: Some(_), .. });
    let editable = layer_visible(layer) && layer_protection(&document.layers, id).is_some_and(|policy| policy.editable);
    let enabled = editable && config.paint_target == "pixels";
    let mut rows = Vec::new();
    if pixel || config.paint_target == "mask" && matches!(layer, RasterLayerNode::Group { .. }) {
        rows.push(action("fill-selection", "fillSelection", labels.fill_selection, id, editable && if config.paint_target == "mask" { masked } else { pixel }, vec![])?);
    }
    let selection_target = if config.paint_target == "mask" { masked } else { pixel };
    if pixel || masked {
        for (key, method, label) in [("select-all", "all", labels.select_all), ("select-none", "none", labels.select_none), ("select-invert", "invert", labels.select_invert), ("select-opaque", "opaque", labels.select_opaque)] {
            rows.push(action(key, "selectPixels", label, id, editable && selection_target, vec![("target", ui_value_text(&config.paint_target)?), ("method", ui_value_text(method)?)])?);
        }
        let refinable = config.pixel_selection.as_ref().is_some_and(|selection| selection.layer_id == id && selection.target == config.paint_target && !selection.spans.is_empty());
        for (key, method, label, ready) in [("select-grow", "grow", labels.selection_grow, refinable), ("select-shrink", "shrink", labels.selection_shrink, refinable), ("select-feather", "feather", labels.selection_feather, refinable), ("select-border", "border", labels.selection_border, refinable), ("select-smooth", "smooth", labels.selection_smooth, refinable), ("select-contrast", "contrast", labels.selection_contrast, refinable), ("select-color-range", "colorRange", labels.selection_color_range, true)] {
            rows.push(action(key, "selectPixels", label, id, editable && selection_target && ready, vec![("target", ui_value_text(&config.paint_target)?), ("method", ui_value_text(method)?)])?);
        }
        for (key, command, label, value, min, max) in [("selection-radius", "setSelectionRadius", labels.selection_radius, config.selection_radius, 1.0, f64::from(crate::selection::refinement::RASTER_SELECTION_RADIUS_MAXIMUM)), ("selection-tolerance", "setFillTolerance", labels.fill_tolerance, config.fill_tolerance, 0.0, 255.0)] {
            let (command, args) = raster_action(command, Some(ui_value_map([])?))?;
            let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(min).max(max).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
            rows.push(control(key, label, input)?);
        }
    }
    if let RasterLayerNode::Pixel { image_key, .. } = layer {
        let expected = match image_key { Some(key) => ui_value_text(key)?, None => UiValue::Null };
        let selected = config.pixel_selection.as_ref().is_some_and(|selection| selection.layer_id == id && selection.target == "pixels");
        rows.push(action("mask-from-selection", "maskFromSelection", labels.mask_from_selection, id, editable && selected, vec![("expectedImageKey", expected)])?);
    }
    Ok(rows)
}

/// 🖼️ The rows that change the pixels of a pixel layer themselves: one-step filters, turns, crop and resize.
pub(super) fn pixels(document: &RasterDocument, config: &RasterConfig, layer: &RasterLayerNode, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    if !matches!(layer, RasterLayerNode::Pixel { .. }) {
        return Ok(Vec::new());
    }
    let id = layer_node_id(layer);
    let enabled = filterable(document, layer) && config.paint_target == "pixels";
    let mut rows = Vec::new();
    for (key, filter, label) in [("invert", "invert", labels.invert_pixels), ("grayscale", "grayscale", labels.grayscale), ("clear", "clear", labels.clear_pixels), ("flip-horizontal", "flipHorizontal", labels.flip_horizontal), ("flip-vertical", "flipVertical", labels.flip_vertical)] {
        rows.push(action(key, "applyFilter", label, id, enabled, vec![("filter", ui_value_text(filter)?), ("params", ui_value_map([])?)])?);
    }
    for (key, operation, label) in [("rotate-clockwise", "rotateClockwise", labels.rotate_clockwise), ("rotate-counterclockwise", "rotateCounterclockwise", labels.rotate_counterclockwise)] {
        rows.push(action(key, "transformImage", label, id, enabled, vec![("operation", ui_value_text(operation)?), ("x", ui_value_number(0.0)), ("y", ui_value_number(0.0)), ("width", ui_value_number(0.0)), ("height", ui_value_number(0.0)), ("bilinear", ui_value_bool(false))])?);
    }
    let selection = config.pixel_selection.as_ref().is_some_and(|selection| selection.layer_id == id && selection.target == "pixels" && !selection.spans.is_empty());
    rows.push(action("crop-to-selection", "transformImage", labels.crop_to_selection, id, enabled && selection, vec![("operation", ui_value_text("cropToSelection")?), ("x", ui_value_number(0.0)), ("y", ui_value_number(0.0)), ("width", ui_value_number(0.0)), ("height", ui_value_number(0.0)), ("bilinear", ui_value_bool(false))])?);
    let grid = &config.image_grid;
    for (field, label, value, min) in [("width", labels.pixel_width, grid.width, 1.0), ("height", labels.pixel_height, grid.height, 1.0), ("x", labels.crop_x, grid.x, 0.0), ("y", labels.crop_y, grid.y, 0.0)] {
        let (command, args) = raster_action("setImageGrid", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
        let key = format!("image-grid-{field}");
        let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(min).max(16_384.0).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        rows.push(control(&key, label, input)?);
    }
    let (command, args) = raster_action("setImageGrid", Some(ui_value_map([("field", ui_value_text("bilinear")?)])?))?;
    let input = ui::toggle(grid.bilinear).try_id(format!("{ROOT}.image-grid-bilinear.input")).map_err(|_| capacity())?.try_label(labels.bilinear.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, command, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    rows.push(control("image-grid-bilinear", labels.bilinear, input)?);
    for (key, operation, label) in [("resize-pixels", "resizeFromGrid", labels.resize_pixels), ("crop-pixels", "cropFromGrid", labels.crop_pixels)] {
        rows.push(action(key, "transformImage", label, id, enabled, vec![("operation", ui_value_text(operation)?), ("x", ui_value_number(0.0)), ("y", ui_value_number(0.0)), ("width", ui_value_number(0.0)), ("height", ui_value_number(0.0)), ("bilinear", ui_value_bool(false))])?);
    }
    Ok(rows)
}
