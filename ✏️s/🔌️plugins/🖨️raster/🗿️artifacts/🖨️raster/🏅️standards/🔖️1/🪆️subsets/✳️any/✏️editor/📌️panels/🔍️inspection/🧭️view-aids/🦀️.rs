//! 🧭️ View switches and numeric guide entry, the keyboard twin of the ruler gestures.
use super::*;
use semio_plugin::UiValue;
use semio_s_artifact_raster_raster_editor_session::ui_value_number;
use semio_s_artifact_raster_raster_model::RasterGuideAxis;

/// 📏️ The most guides the panel lists, two rows each inside one fixed-capacity section that also holds the switches, the
/// count of the unlisted guides and the clear button; all guides stay reachable on the canvas.
const LISTED_GUIDES: usize = 11;

fn row(key: &str, label: LabelText, child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(child).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

fn number(key: &str, label: LabelText, command: &str, value: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = raster_action(command, Some(ui_value_map(args)?))?;
    let input = ui::input(InputKind::Number).value(text(value)?).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, label, input)
}

fn button(key: &str, label: LabelText, command: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    let target = raster_action(command, Some(ui_value_map(args)?))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.target(activation_target(target)?).try_build().map_err(|_| capacity())
}

/// 🎛️ The rows of the view section and of the guides section.
pub(super) fn render(document: &RasterDocument, config: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<[Vec<BuiltNode>; 2]> {
    let aids = &config.view_aids;
    let mut rows = Vec::new();
    for (key, field, label, on) in [("view-rulers", "rulers", labels.rulers, aids.rulers), ("view-grid", "grid", labels.grid, aids.grid), ("view-guides", "guides", labels.show_guides, aids.guides), ("view-snapping", "snapping", labels.snapping, aids.snapping), ("view-auto-select", "autoSelect", labels.auto_select, aids.auto_select)] {
        let (action, args) = raster_action("setViewAid", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
        let input = ui::toggle(on).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        rows.push(row(key, label, input)?);
    }
    rows.push(number("view-grid-spacing", labels.grid_spacing, "setViewAid", &aids.grid_spacing.to_string(), vec![("field", ui_value_text("gridSpacing")?)])?);
    let mut guide_rows = Vec::new();
    for (key, axis, label) in [("add-horizontal-guide", "horizontal", labels.add_horizontal_guide), ("add-vertical-guide", "vertical", labels.add_vertical_guide)] {
        guide_rows.push(number(key, label, "addGuide", "", vec![("axis", ui_value_text(axis)?)])?);
    }
    for (index, guide) in document.guides.iter().enumerate().take(LISTED_GUIDES) {
        let label = match guide.axis {
            RasterGuideAxis::Horizontal => labels.horizontal_guide,
            RasterGuideAxis::Vertical => labels.vertical_guide,
        };
        guide_rows.push(number(&format!("guide-{index}"), label, "moveGuide", &guide.position.to_string(), vec![("index", ui_value_number(index as f64))])?);
        guide_rows.push(button(&format!("guide-{index}-remove"), labels.remove_guide, "removeGuide", vec![("index", ui_value_number(index as f64))])?);
    }
    let unlisted = document.guides.len().saturating_sub(LISTED_GUIDES);
    if unlisted > 0 {
        let title = labels.unlisted_guides.fill(&[("count", &unlisted.to_string())]).into_string();
        guide_rows.push(ui::tree_item(ui_label(&title)?).try_id(format!("{ROOT}.guides-unlisted")).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?);
    }
    if !document.guides.is_empty() {
        guide_rows.push(button("clear-guides", labels.clear_guides, "clearGuides", Vec::new())?);
    }
    Ok([rows, guide_rows])
}
