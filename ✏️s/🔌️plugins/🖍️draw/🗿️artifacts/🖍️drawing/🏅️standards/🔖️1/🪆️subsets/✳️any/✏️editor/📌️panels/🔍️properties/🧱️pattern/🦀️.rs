//! 🧱️ The windowed picker for using a document image as a fill or stroke pattern.

use super::*;

pub(super) const FILL_SECTION: &str = "drawing-inspector.fill.pattern";
pub(super) const STROKE_SECTION: &str = "drawing-inspector.stroke.pattern";

/// 🖼️ Projects the saved image assets as fill choices using already decoded preview pixels.
pub(super) fn pattern_section(tree: PanelTreeBuilder, slot: PaintSlot, document: &DrawingSnapshot, layer_id: &impl std::fmt::Display, fill: Option<&FillStyle>, pattern_preview: Option<&PatternPreview<'_>>, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    let (section, label, apply_label) = match slot {
        PaintSlot::Fill => (FILL_SECTION, labels.fill_pattern, labels.pattern_apply),
        PaintSlot::Stroke => (STROKE_SECTION, labels.stroke_pattern, labels.stroke_pattern_apply),
    };
    let pattern = match fill { Some(FillStyle::Pattern { asset, width, height, .. }) => Some((asset, *width, *height)), _ => None };
    tree.window_indexed_section(windows, section, Some(ui::Label(text(label.as_str())?)), pattern.is_some(), document.assets.len(), |index| {
        let (key, asset) = document.assets.entry_at(index).ok_or_else(error)?;
        let selected = pattern.is_some_and(|(selected, _, _)| selected == key);
        let current = if selected { format!(" ({})", labels.pattern_current.as_str()) } else { String::new() };
        let name = format!("{} {}, {} × {}{current}", labels.kind_image.as_str(), index + 1, asset.width, asset.height);
        let id = format!("{section}.{index}");
        let mut row = ui::tree_item(ui::Label(text(&name)?)).default_open(true).try_id(&id).map_err(|_| error())?;
        if let Some(preview) = pattern_preview {
            let preview = match preview(index, key, &format!("{id}.preview"), ui::Label(text(&name)?))? {
                PatternPreviewPresentation::Ready(image) => image,
                PatternPreviewPresentation::Pending => preview_status(&id, labels.pattern_preview_pending)?,
                PatternPreviewPresentation::Unavailable => preview_status(&id, labels.pattern_preview_unavailable)?,
            };
            row = row.try_child(preview).map_err(|_| error())?;
        }
        if !selected {
            let (width, height) = pattern.map_or((f64::from(asset.width), f64::from(asset.height)), |(_, width, height)| (width, height));
            let edit = ui_value_map([("kind", ui_value_text("pattern")?), ("asset", ui_value_text(key)?), ("width", ui_value_number(width)), ("height", ui_value_number(height))])?;
            let args = ui_value_map([("layerId", ui_value_text(layer_id)?), ("edit", edit)])?;
            let apply = semio_plugin::tree_item_with_action(format!("{id}.apply"), ui::Label(text(apply_label.as_str())?), None, drawing_play_action(slot.command(), Some(args))?)?;
            row = row.try_child(apply).map_err(|_| error())?;
        }
        row.try_build().map_err(|_| error())
    })
}

fn preview_status(id: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui::Label(text(label.as_str())?))
        .try_id(&format!("{id}.preview-status"))
        .map_err(|_| error())?
        .try_build()
        .map_err(|_| error())
}
