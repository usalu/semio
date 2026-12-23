//! 📏️ Inspector rows of the ruler guides: every guide is reachable by keyboard and named by direction and position.
use crate::terminology::DrawingPlayLabels;
use crate::{drawing_play_action, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{BuiltNode, Buildable, HasBase, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult};
use semio_s_artifact_draw_drawing_model::guide::{DrawingGuide, DrawingGuideAxis};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_ui_contract as ui;

const SECTION: &str = "drawing-inspector.guides";

/// 🏷️ The visible and spoken name of one guide, such as "Vertical guide at 120".
pub fn guide_name(guide: &DrawingGuide, labels: &DrawingPlayLabels) -> String {
    let pattern = match guide.axis { DrawingGuideAxis::X => labels.vertical_guide, DrawingGuideAxis::Y => labels.horizontal_guide };
    pattern.as_str().replace("{position}", &guide.position.to_string())
}

fn action(id: String, label: &str, name: &str, args: Option<semio_plugin::UiValue>) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::tree_item_with_action(id, ui::Label(super::text(label)?), None, drawing_play_action(name, args)?)
}

fn guide_row(id: &str, guide: &DrawingGuide, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let row = format!("{SECTION}.{id}");
    let name = guide_name(guide, labels);
    let mut item = ui::tree_item(ui::Label(super::text(&name)?)).try_id(row.as_str()).map_err(|_| super::error())?;
    if !guide.locked {
        let (command, mut args) = drawing_play_action("moveGuide", Some(ui_value_map([("id", ui_value_text(id)?)])?))?;
        let control = ui::input(InputKind::Number).value(super::text(&guide.position.to_string())?).commit(super::text("blur")?)
            .try_id(format!("{row}.position")).map_err(|_| super::error())?.try_label(name.as_str()).map_err(|_| super::error())?
            .try_on_with(Trigger::Commit, command, args.take().ok_or_else(super::error)?).map_err(|_| super::error())?.try_build().map_err(|_| super::error())?;
        item = item.try_child(control).map_err(|_| super::error())?;
    }
    let lock = if guide.locked { labels.unlock_guide } else { labels.lock_guide };
    item = item.try_child(action(format!("{row}.lock"), lock.as_str(), "lockGuide", Some(ui_value_map([("id", ui_value_text(id)?)])?))?).map_err(|_| super::error())?;
    if !guide.locked {
        item = item.try_child(action(format!("{row}.delete"), labels.delete_guide.as_str(), "removeGuide", Some(ui_value_map([("id", ui_value_text(id)?)])?))?).map_err(|_| super::error())?;
    }
    item.try_build().map_err(|_| super::error())
}

/// 📏️ Adds the guides section: the two add actions, one row per guide, then clear all.
pub fn guides_section(builder: PanelTreeBuilder, document: &DrawingSnapshot, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    let mut rows: Vec<Result<(String, DrawingGuide), &'static str>> = vec![Err("x"), Err("y")];
    rows.extend(document.guides.iter().map(|(id, guide)| Ok((id.to_string(), *guide))));
    if document.guides.iter().any(|(_, guide)| !guide.locked) {
        rows.push(Err("clear"));
    }
    builder.window_section(windows, SECTION, Some(ui::Label(super::text(labels.ruler_guides.as_str())?)), false, &rows, |row| match row {
        Ok((id, guide)) => guide_row(id, guide, labels),
        Err("clear") => action(format!("{SECTION}.clear"), labels.clear_guides.as_str(), "clearGuides", None),
        Err(axis) => {
            let label = if *axis == "x" { labels.add_vertical_guide } else { labels.add_horizontal_guide };
            action(format!("{SECTION}.add.{axis}"), label.as_str(), "addGuide", Some(ui_value_map([("axis", ui_value_text(axis)?)])?))
        }
    })
}
