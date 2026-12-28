//! 🌈️ Tool options of the pencil, gradient and retouch tools. Brush settings are the session brush's (size, hardness,
//! opacity as strength); the rest goes through `🎮️commands/🖌️set-paint-tool`.

use crate::config::{resolved_gradient_stops, RasterConfig, RASTER_GRADIENT_STOPS_MAXIMUM};
use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_framework_value::DslValue;
use semio_plugin::{ActionDescriptor, MeasureSelectItem, WindowMeasure};

fn group(id: &str, label: &str, children: Vec<WindowMeasure>) -> WindowMeasure {
    WindowMeasure::Group { id: id.into(), label: label.to_owned(), default_open: Some(true), active_utility_id: None, value: None, min: None, max: None, step: None, ready: None, loading: None, waiting: None, on_change: None, children }
}

fn slider(id: String, label: &str, value: f64, range: [f64; 2], step: f64, on_change: ActionDescriptor) -> WindowMeasure {
    WindowMeasure::Slider { id, label: Some(label.to_owned()), value, min: range[0], max: range[1], step: Some(step), ready: None, loading: None, waiting: None, disabled: None, on_change }
}

fn select(id: String, label: &str, value: String, items: &[(&str, &str)], on_change: ActionDescriptor) -> WindowMeasure {
    let items = items.iter().map(|(value, label)| MeasureSelectItem { id: (*value).into(), value: (*value).into(), label: (*label).into() }).collect();
    WindowMeasure::Select { id, label: Some(label.to_owned()), value, items, on_change }
}

/// 🎚️ A `setPaintTool` action for the named setting; the control adds its `value`.
fn set_tool(name: &str) -> ActionDescriptor {
    let mut action = raster_measure_action("setPaintTool");
    action.args = Some(DslValue::Object(vec![("name".into(), DslValue::String(name.into()))]));
    action
}

/// 🖌️ Size, strength and, except for the hard-edged pencil, hardness.
fn brush(config: &RasterConfig, labels: &RasterPlayLabels, hardness: bool, strength: &str) -> Vec<WindowMeasure> {
    let mut children = vec![
        slider("raster-tool-size".into(), labels.brush_size.as_str(), config.brush_size, [1.0, 1024.0], 1.0, raster_measure_action("setBrushSize")),
        slider("raster-tool-opacity".into(), strength, config.brush_opacity, [0.0, 1.0], 0.05, raster_measure_action("setBrushOpacity")),
    ];
    if hardness {
        children.push(slider("raster-tool-hardness".into(), labels.brush_hardness.as_str(), config.brush_hardness, [0.0, 1.0], 0.01, raster_measure_action("setBrushHardness")));
    }
    children
}

/// 🖊️ The brush presets and what the pen's pressure sets.
pub fn presets(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let current = crate::config::current_brush(config, "");
    let all = crate::config::all_brush_presets(&config.paint_tools.brush_presets);
    let built_in = [labels.preset_fine.as_str(), labels.preset_soft.as_str(), labels.preset_hard.as_str(), labels.preset_airbrush.as_str()];
    let selected = all.iter().find(|preset| preset.sets_the_same(&current)).map_or_else(String::new, |preset| preset.name.clone());
    let mut items: Vec<(&str, &str)> = all.iter().enumerate().map(|(index, preset)| (preset.name.as_str(), built_in.get(index).copied().unwrap_or(preset.name.as_str()))).collect();
    if selected.is_empty() {
        items.insert(0, ("", labels.preset_custom.as_str()));
    }
    let toggle = |name: &str, icon: &str, label: &str, pressed: bool| WindowMeasure::Toggle { id: format!("raster-brush-{name}"), icon_id: icon.into(), label: Some(label.to_owned()), pressed, text: Some(label.to_owned()), on_change: set_tool(name) };
    let mut children = vec![select("raster-brush-preset".into(), labels.preset.as_str(), selected.clone(), &items, set_tool("choosePreset")), toggle("savePreset", "plus", labels.preset_save.as_str(), false)];
    if all.iter().skip(built_in.len()).any(|preset| preset.name == selected) {
        children.push(toggle("deletePreset", "minus", labels.preset_delete.as_str(), false));
    }
    children.push(toggle("pressureSize", "pencil", labels.pressure_size.as_str(), config.paint_tools.pressure_size));
    children.push(toggle("pressureOpacity", "pencil", labels.pressure_opacity.as_str(), config.paint_tools.pressure_opacity));
    group("raster-tool-options-presets", labels.preset.as_str(), children)
}

/// ✏️ Size, opacity and colour of the pencil.
pub fn pencil(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let mut children = brush(config, labels, false, labels.opacity.as_str());
    children.push(super::brush::foreground_measure(config, labels, "raster-pencil-color"));
    group("raster-tool-options-pencil", labels.tool_option_pencil.as_str(), children)
}

/// 🖌️ The options of the clone, heal, smudge, dodge or burn tool.
pub fn retouch(tool: &str, config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let label = match tool {
        "retouchClone" => &labels.retouch_clone,
        "retouchHeal" => &labels.retouch_heal,
        "retouchSmudge" => &labels.retouch_smudge,
        "retouchDodge" => &labels.retouch_dodge,
        _ => &labels.retouch_burn,
    };
    let mut children = brush(config, labels, true, labels.tool_option_strength.as_str());
    if matches!(tool, "retouchDodge" | "retouchBurn") {
        let ranges = [("shadows", labels.tonal_shadows.as_str()), ("midtones", labels.tonal_midtones.as_str()), ("highlights", labels.tonal_highlights.as_str()), ("all", labels.tonal_all.as_str())];
        children.push(select("raster-tool-tonal-range".into(), labels.tonal_range.as_str(), config.paint_tools.tonal_range.clone(), &ranges, set_tool("tonalRange")));
    }
    group("raster-tool-options-retouch", label.as_str(), children)
}

/// 🧽️ Whether the magic eraser takes only the connected region or every similar pixel.
pub fn magic_eraser(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let choices = [("on", labels.gradient_dither_on.as_str()), ("off", labels.gradient_dither_off.as_str())];
    let value = if config.paint_tools.magic_contiguous { "on" } else { "off" }.into();
    select("raster-magic-contiguous".into(), labels.magic_contiguous.as_str(), value, &choices, set_tool("magicContiguous"))
}

/// 🌈️ Shape, dithering, opacity and the colour stops of the gradient.
pub fn gradient(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let shapes = [("linear", labels.gradient_linear.as_str()), ("radial", labels.gradient_radial.as_str())];
    let dithering = [("off", labels.gradient_dither_off.as_str()), ("on", labels.gradient_dither_on.as_str())];
    let mut children = vec![
        select("raster-gradient-shape".into(), labels.gradient_shape.as_str(), config.paint_tools.gradient_shape.clone(), &shapes, set_tool("gradientShape")),
        select("raster-gradient-dither".into(), labels.gradient_dither.as_str(), if config.paint_tools.gradient_dither { "on" } else { "off" }.into(), &dithering, set_tool("gradientDither")),
        slider("raster-gradient-opacity".into(), labels.opacity.as_str(), config.brush_opacity, [0.0, 1.0], 0.05, raster_measure_action("setBrushOpacity")),
    ];
    children.push(super::brush::foreground_measure(config, labels, "raster-gradient-color"));
    children.push(stops(config, labels));
    group("raster-tool-options-gradient", labels.tool_option_gradient.as_str(), children)
}

/// 🎨️ Position, colour and opacity of every stop, with adding, removing and resetting.
fn stops(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    const PALETTE: [&str; 10] = ["#000000", "#ffffff", "#808080", "#e63946", "#e07020", "#ffd166", "#06d6a0", "#2878dc", "#8338ec", "#ff006e"];
    let resolved = resolved_gradient_stops(config);
    let mut children = Vec::with_capacity(resolved.len() * 3 + 3);
    for (index, (at, color)) in resolved.iter().enumerate() {
        let title = format!("{} {}", labels.gradient_stop.as_str(), index + 1);
        let hex = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
        let colors: Vec<(&str, &str)> = std::iter::once(hex.as_str()).chain(PALETTE.into_iter().filter(|value| *value != hex)).map(|value| (value, value)).collect();
        children.push(slider(format!("raster-gradient-stop-{index}-at"), &format!("{title} · {}", labels.gradient_stop_position.as_str()), f64::from(*at) * 100.0 / 65536.0, [0.0, 100.0], 1.0, set_tool(&format!("stopAt.{index}"))));
        children.push(select(format!("raster-gradient-stop-{index}-color"), &format!("{title} · {}", labels.gradient_stop_color.as_str()), hex.clone(), &colors, set_tool(&format!("stopColor.{index}"))));
        children.push(slider(format!("raster-gradient-stop-{index}-alpha"), &format!("{title} · {}", labels.opacity.as_str()), f64::from(color[3]) * 100.0 / 255.0, [0.0, 100.0], 1.0, set_tool(&format!("stopAlpha.{index}"))));
    }
    let actions = [("addStop", labels.gradient_stop_add.as_str(), resolved.len() < RASTER_GRADIENT_STOPS_MAXIMUM), ("removeStop", labels.gradient_stop_remove.as_str(), resolved.len() > 2), ("resetStops", labels.gradient_stop_reset.as_str(), !config.paint_tools.gradient_stops.is_empty())];
    for ((name, label, offered), icon) in actions.into_iter().zip(["plus", "minus", "rotate-ccw"]) {
        if offered {
            children.push(WindowMeasure::Toggle { id: format!("raster-gradient-{name}"), icon_id: icon.into(), label: Some(label.to_owned()), pressed: false, text: Some(label.to_owned()), on_change: set_tool(name) });
        }
    }
    group("raster-gradient-stops", labels.gradient_stops.as_str(), children)
}

/// 💧️ The eyedropper's sample window and whether it reads all layers.
pub fn eyedropper(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let sizes = [("1", labels.eyedropper_point.as_str()), ("3", labels.eyedropper_three.as_str()), ("5", labels.eyedropper_five.as_str())];
    let all = WindowMeasure::Toggle { id: "raster-eyedropper-sample-all".into(), icon_id: "pipette".into(), label: Some(labels.wand_sample_all.as_str().to_owned()), pressed: config.paint_tools.eyedropper_sample_all, text: Some(labels.wand_sample_all.as_str().to_owned()), on_change: set_tool("eyedropperSampleAll") };
    let size = select("raster-eyedropper-size".into(), labels.eyedropper_size.as_str(), config.paint_tools.eyedropper_sample_size.to_string(), &sizes, set_tool("eyedropperSampleSize"));
    group("raster-tool-options-eyedropper", labels.eyedropper.as_str(), vec![size, all])
}
