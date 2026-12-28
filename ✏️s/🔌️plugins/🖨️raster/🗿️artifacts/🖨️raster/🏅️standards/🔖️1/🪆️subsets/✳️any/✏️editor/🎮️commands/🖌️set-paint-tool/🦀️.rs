//! 🖌️ `setPaintTool` — one setting of the gradient, retouch and shape tools: `gradientShape`, `gradientDither`, `tonalRange`,
//! `shapeSides`, `magicContiguous`, `sampleAllLayers`, `eyedropperSampleAll`, `eyedropperSampleSize` or an edit of the gradient's colour stops (`stopAt.N` and `stopAlpha.N` in percent, `stopColor.N`, `addStop`, `removeStop`,
//! `resetStops`). Session state only.

use crate::config::{all_brush_presets, automatic_preset_name, delete_brush_preset, save_brush_preset, stepped_brush_preset, brush_preset_edits, current_brush, gradient_stops_text, resolved_gradient_stops, RasterConfig, RasterConfigMutation, RasterPaintTools, RASTER_GRADIENT_STOPS_MAXIMUM};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::DslValue;

/// 🖌️ One named setting and its value.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "paint-tool")]
pub struct SetPaintTool { pub name: String, pub value: DslValue }

/// 🌈️ The custom stops after one stop edit, starting from the stops the tool currently paints.
fn edit_stops(payload: &SetPaintTool, config: &RasterConfig) -> Option<String> {
    if payload.name == "resetStops" {
        return Some(String::new());
    }
    let mut stops = resolved_gradient_stops(config);
    let percent = || payload.value.as_f64().filter(|value| value.is_finite()).map(|value| value.clamp(0.0, 100.0) / 100.0);
    match payload.name.split_once('.') {
        None if payload.name == "addStop" && stops.len() < RASTER_GRADIENT_STOPS_MAXIMUM => {
            let last = stops.len().checked_sub(1)?;
            let (before, after) = (stops.get(last.checked_sub(1)?).copied()?, stops[last]);
            let mixed = std::array::from_fn(|channel| ((u16::from(before.1[channel]) + u16::from(after.1[channel])) / 2) as u8);
            stops.insert(last, ((before.0 + after.0) / 2, mixed));
        }
        None if payload.name == "removeStop" && stops.len() > 2 => {
            stops.remove(stops.len() - 2);
        }
        Some((field, index)) => {
            let index = index.parse::<usize>().ok().filter(|index| *index < stops.len())?;
            match field {
                "stopAt" => {
                    let low = index.checked_sub(1).map_or(0, |before| stops[before].0);
                    let high = stops.get(index + 1).map_or(65536, |after| after.0);
                    stops[index].0 = ((percent()? * 65536.0).round() as u32).clamp(low, high);
                }
                "stopAlpha" => stops[index].1[3] = (percent()? * 255.0).round() as u8,
                "stopColor" => {
                    let color = payload.value.as_str()?;
                    let rgb = crate::config::valid_brush_color(color).then(|| u32::from_str_radix(&color[1..], 16).ok()).flatten()?.to_be_bytes();
                    stops[index].1[..3].copy_from_slice(&rgb[1..]);
                }
                _ => return None,
            }
        }
        _ => return None,
    }
    Some(gradient_stops_text(&stops))
}

/// 🔘️ A switch sent as a boolean or as the `on` or `off` of its select.
fn switch(value: &DslValue) -> Option<bool> {
    value.as_bool().or_else(|| match value.as_str()? {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    })
}

/// 🔢️ A whole number typed or sent as a number.
fn whole(value: &DslValue) -> Option<u32> {
    value.as_f64().or_else(|| value.as_str()?.trim().parse().ok()).filter(|number| number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(number)).map(|number| number as u32)
}

/// 🧮️ The settings after `payload`, `None` when it names no setting or carries an unusable value.
pub fn stage(payload: &SetPaintTool, config: &RasterConfig) -> Option<RasterPaintTools> {
    let mut tools = config.paint_tools.clone();
    match payload.name.as_str() {
        "gradientShape" => tools.gradient_shape = payload.value.as_str()?.to_string(),
        "gradientDither" => tools.gradient_dither = switch(&payload.value)?,
        "magicContiguous" => tools.magic_contiguous = switch(&payload.value)?,
        "sampleAllLayers" => tools.sample_all_layers = payload.value.as_bool()?,
        "eyedropperSampleAll" => tools.eyedropper_sample_all = payload.value.as_bool()?,
        "eyedropperSampleSize" => tools.eyedropper_sample_size = payload.value.as_f64().or_else(|| payload.value.as_str()?.parse().ok()).filter(|size| [1.0, 3.0, 5.0].contains(size))? as u32,
        "tonalRange" => tools.tonal_range = payload.value.as_str()?.to_string(),
        "pressureSize" => tools.pressure_size = payload.value.as_bool()?,
        "pressureOpacity" => tools.pressure_opacity = payload.value.as_bool()?,
        "savePreset" => {
            let mut brush = current_brush(config, payload.value.as_str().unwrap_or("").trim());
            if brush.name.is_empty() {
                brush.name = automatic_preset_name(&brush);
            }
            tools.brush_presets = save_brush_preset(&tools.brush_presets, &brush)?;
        }
        "deletePreset" => {
            let name = payload.value.as_str().unwrap_or("");
            let current = current_brush(config, "");
            let matching = || crate::config::all_brush_presets(&config.paint_tools.brush_presets).into_iter().skip(4).find(|preset| preset.sets_the_same(&current)).map(|preset| preset.name);
            let name = if name.is_empty() { matching()? } else { name.to_string() };
            tools.brush_presets = delete_brush_preset(&tools.brush_presets, &name)?;
        }
        "shapeSides" => tools.shape_sides = payload.value.as_f64().filter(|sides| sides.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(sides))? as u32,
        "strokeWidth" => tools.stroke_width = whole(&payload.value)?,
        "strokePosition" => tools.stroke_position = payload.value.as_str()?.to_string(),
        "strokeOpacity" => tools.stroke_opacity = whole(&payload.value)?,
        _ => tools.gradient_stops = edit_stops(payload, config)?,
    }
    tools.valid().then_some(tools)
}

pub fn handle(payload: &SetPaintTool, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if matches!(payload.name.as_str(), "choosePreset" | "nextPreset" | "previousPreset") {
        let presets = all_brush_presets(&cfg.snapshot.paint_tools.brush_presets);
        let preset = match payload.name.as_str() {
            "choosePreset" => payload.value.as_str().and_then(|name| presets.iter().find(|preset| preset.name == name)),
            step => stepped_brush_preset(&presets, &current_brush(cfg.snapshot, ""), step == "nextPreset"),
        };
        let Some(preset) = preset else { return Err(crate::commands::paint_refusal::raster_fault("raster.paint-tool.invalid")) };
        return Ok(Emit::config(brush_preset_edits(preset, cfg.snapshot)));
    }
    let Some(tools) = stage(payload, cfg.snapshot) else { return Err(crate::commands::paint_refusal::raster_fault("raster.paint-tool.invalid")) };
    if tools == cfg.snapshot.paint_tools {
        return Ok(Emit::default());
    }
    Ok(Emit::config(vec![RasterConfigMutation::SetPaintTools(tools)]))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
