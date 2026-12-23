//! 🎨️ Foreground and background colours, swap and default, the fixed swatches and the recently used colours.
use super::{capacity, text, ROOT};
use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use crate::{raster_action, ui_label, ui_value_map};
use semio_plugin::activation_target;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, UiAssemblyResult};
use semio_ui_contract as ui;
use semio_ui_contract::HasStackLayout;

/// 🧱️ The swatches every document offers.
pub const DEFAULT_SWATCHES: [&str; 8] = ["#000000", "#ffffff", "#e53935", "#fb8c00", "#fdd835", "#43a047", "#1e88e5", "#8e24aa"];

fn color_input(id: &str, label: &str, color: &str, action: &str, swatch: bool) -> UiAssemblyResult<BuiltNode> {
    let mut input = ui::input(InputKind::Color).value(text(color)?).try_id(id).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
    if swatch {
        input = input.commit(text("swatch")?);
    }
    for trigger in [Trigger::Change, Trigger::Commit].into_iter().take(if swatch { 2 } else { 1 }) {
        let (action, args) = raster_action(action, Some(ui_value_map([])?))?;
        input = input.try_on_with(trigger, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?;
    }
    input.try_build().map_err(|_| capacity())
}

fn labelled(key: &str, label: &str, child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label)?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(child).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

fn command_row(key: &str, label: &str, command: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = raster_action(command, None)?;
    ui::tree_item(ui_label(label)?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.target(activation_target((action, args))?).try_build().map_err(|_| capacity())
}

fn swatch_row<'a>(key: &str, label: &str, colors: impl Iterator<Item = &'a str>) -> UiAssemblyResult<BuiltNode> {
    let mut row = ui::row().try_id(format!("{ROOT}.{key}.swatches")).map_err(|_| capacity())?.wrap(true);
    for (index, color) in colors.enumerate() {
        row = row.try_child(color_input(&format!("{ROOT}.{key}.{index}.input"), &format!("{label} {color}"), color, "setBrushColor", true)?).map_err(|_| capacity())?;
    }
    labelled(key, label, row.try_build().map_err(|_| capacity())?)
}

pub fn rows(runtime: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    for (key, label, color, action) in [("foreground", labels.foreground, &runtime.brush_color, "setBrushColor"), ("background", labels.background_color, &runtime.secondary_color, "setSecondaryColor")] {
        rows.push(labelled(key, label.as_str(), color_input(&format!("{ROOT}.{key}.input"), label.as_str(), color, action, false)?)?);
    }
    rows.push(command_row("swap-colors", labels.swap_colors.as_str(), "swapColors")?);
    rows.push(command_row("reset-colors", labels.reset_colors.as_str(), "resetColors")?);
    Ok(rows)
}

/// 🟪️ The default and recently used swatch rows that fit into `room` records of the panel document: each row charges
/// its tree item, its strip and one record per swatch.
pub fn swatches(runtime: &RasterConfig, labels: &RasterPlayLabels, mut room: usize) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    if let Some(rest) = room.checked_sub(2 + DEFAULT_SWATCHES.len()) {
        rows.push(swatch_row("swatch", labels.color_swatches.as_str(), DEFAULT_SWATCHES.into_iter())?);
        room = rest;
    }
    let recent = runtime.recent_colors.split(' ').filter(|color| !color.is_empty()).count();
    if recent > 0 && room >= 2 + recent {
        rows.push(swatch_row("recent", labels.recent_colors.as_str(), runtime.recent_colors.split(' ').filter(|color| !color.is_empty()))?);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "../🧪️tests/🎨️colors/🦀️.rs"]
mod tests;
