//! 📤️ The export section of the inspector: format, scales, JPEG quality and GIF dithering, then one export action.

use super::{error, text};
use crate::terminology::DrawingPlayLabels;
use crate::{drawing_play_action, ui_value_map, ui_value_number, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult};
use semio_s_artifact_draw_drawing_geometry::export_runs::{export_settings, raster_format, ExportSettings, EXPORT_PANEL_FORMATS};
use semio_ui_contract as ui;

const ROOT: &str = "drawing-inspector.export";

#[derive(Clone, Copy)]
enum Row { Format, Scales, Quality, Dither, Run }

fn row(row: Row, settings: ExportSettings<'_>, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let edit = |operation: &str| drawing_play_action("editSelection", Some(ui_value_map([("operation", ui_value_text(operation)?)])?));
    let (id, label, control) = match row {
        Row::Run => {
            let raster = raster_format(settings.format);
            let mut args = vec![("format", ui_value_text(settings.format)?)];
            if raster { args.push(("scales", ui_value_text(settings.scales)?)); }
            if settings.format == "jpg" { args.push(("quality", ui_value_number(f64::from(settings.quality)))); }
            if settings.format == "gif" && settings.dither { args.push(("dither", semio_plugin::UiValue::Bool(true))); }
            return semio_plugin::tree_item_with_action(format!("{ROOT}.run"), ui::Label(text(labels.export_now.as_str())?), None, drawing_play_action("exportDocument", Some(ui_value_map(args)?))?);
        }
        Row::Format => {
            let (action, args) = edit("exportFormat")?;
            let mut select = ui::select(text(settings.format)?).try_id(format!("{ROOT}.format.input")).map_err(|_| error())?.try_label(labels.export_format.as_str()).map_err(|_| error())?;
            for format in EXPORT_PANEL_FORMATS { select = select.try_item(text(format)?, ui::Label(text(&format.to_ascii_uppercase())?)).map_err(|_| error())?; }
            ("format", labels.export_format, select.try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?)
        }
        Row::Dither => {
            let (action, args) = edit("exportDither")?;
            let mut select = ui::select(text(if settings.dither { "true" } else { "false" })?).try_id(format!("{ROOT}.dither.input")).map_err(|_| error())?.try_label(labels.export_dither.as_str()).map_err(|_| error())?;
            for (value, name) in [("false", labels.toggle_off), ("true", labels.toggle_on)] { select = select.try_item(text(value)?, ui::Label(text(name.as_str())?)).map_err(|_| error())?; }
            ("dither", labels.export_dither, select.try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?)
        }
        Row::Scales | Row::Quality => {
            let (id, operation, label, value) = if matches!(row, Row::Scales) { ("scales", "exportScales", labels.export_scales, settings.scales.to_string()) } else { ("quality", "exportQuality", labels.export_quality, settings.quality.to_string()) };
            let (action, args) = edit(operation)?;
            let control = ui::input(InputKind::Text).value(text(&value)?).commit(text("blur")?)
                .try_id(format!("{ROOT}.{id}.input")).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?
                .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
            (id, label, control)
        }
    };
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{ROOT}.{id}")).map_err(|_| error())?.try_child(control).map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 📤️ Appends the export section.
pub(super) fn section(tree: PanelTreeBuilder, options: &[String], labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    let settings = export_settings(options.iter().map(String::as_str));
    let mut rows = vec![Row::Format];
    if raster_format(settings.format) { rows.push(Row::Scales); }
    if settings.format == "jpg" { rows.push(Row::Quality); }
    if settings.format == "gif" { rows.push(Row::Dither); }
    rows.push(Row::Run);
    tree.window_section(windows, ROOT, Some(ui::Label(text(labels.export_section.as_str())?)), true, &rows, |kind| row(*kind, settings, labels))
}
