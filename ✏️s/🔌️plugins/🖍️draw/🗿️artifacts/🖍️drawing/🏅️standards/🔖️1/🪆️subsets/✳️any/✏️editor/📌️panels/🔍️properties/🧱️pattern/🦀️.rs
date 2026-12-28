//! 🧱️ The pattern picker of a fill or stroke: the document's images with previews, and the import of a new one.

use super::*;


/// 🧱️ The document's images as pattern tiles for `slot`, each with a preview and a name, then the import of a new one.
pub(super) fn pattern_section(tree: PanelTreeBuilder, document: &DrawingSnapshot, layer_id: &(impl std::fmt::Display + ?Sized), slot: &str, paint: Option<&FillStyle>, disabled: bool, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    if disabled {
        return Ok(tree);
    }
    let chosen = match paint { Some(FillStyle::Pattern { asset, .. }) => Some(asset), _ => None };
    let count = document.assets.len();
    tree.window_indexed_section(windows, &format!("drawing-inspector.{slot}.pattern"), Some(ui::Label(text(labels.fill_pattern.as_str())?)), chosen.is_some(), count + 1, |index| {
        let Some((key, asset)) = document.assets.entry_at(index) else {
            let args = ui_value_map([("assetOnly", crate::ui_value_bool(true))])?;
            return semio_plugin::tree_item_with_action(format!("{ROOT}.{slot}.pattern.import"), ui::Label(text(labels.pattern_import.as_str())?), None, drawing_play_action("importImage", Some(args))?);
        };
        let current = if chosen.is_some_and(|chosen| chosen.to_string_owner() == key.to_string()) { format!(" ({})", labels.pattern_current.as_str()) } else { String::new() };
        let name = format!("{} {}, {} × {}{current}", labels.pattern_image.as_str(), index + 1, asset.width, asset.height);
        let edit = ui_value_map([("kind", ui_value_text("pattern")?), ("asset", ui_value_text(key)?), ("width", ui_value_number(f64::from(asset.width))), ("height", ui_value_number(f64::from(asset.height)))])?;
        let args = ui_value_map([("layerId", ui_value_text(layer_id)?), ("stroke", crate::ui_value_bool(slot == "stroke")), ("edit", edit)])?;
        let apply = semio_plugin::tree_item_with_action(format!("{ROOT}.{slot}.pattern.{index}.apply"), ui::Label(text(labels.pattern_apply.as_str())?), None, drawing_play_action("editFill", Some(args))?)?;
        let preview = semio_plugin::image_with_source(&format!("{ROOT}.{slot}.pattern.{index}.preview"), &preview_source(asset)?, ui::Label(text(&name)?))?;
        let mut row = ui::tree_item(ui::Label(text(&name)?)).default_open(true).try_id(format!("{ROOT}.{slot}.pattern.{index}")).map_err(|_| error())?;
        row = row.try_child(preview).map_err(|_| error())?.try_child(apply).map_err(|_| error())?;
        row.try_build().map_err(|_| error())
    })
}

fn preview_source(asset: &semio_s_artifact_draw_drawing_model::DrawingImageAsset) -> UiAssemblyResult<String> {
    use semio_s_artifact_draw_drawing_model::thumbnail::{thumbnail, THUMBNAIL_EDGE};
    let shown = semio_s_artifact_draw_drawing_model::picture_pixels::cached_any(&semio_s_artifact_draw_drawing_model::picture_pixels::key(asset));
    let [wide, high] = shown.as_deref().map_or([asset.width, asset.height], |image| [image.width, image.height]);
    let (width, height, pixels) = thumbnail(wide, high, THUMBNAIL_EDGE, |index| shown.as_deref().and_then(|image| image.pixels.get(index * 4..index * 4 + 4)?.try_into().ok()).unwrap_or([0; 4])).ok_or_else(error)?;
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width, height, pixels }).map_err(|_| error())?;
    Ok(format!("data:image/png;base64,{}", semio_framework_value::bytes::encode_base64(&png)))
}
