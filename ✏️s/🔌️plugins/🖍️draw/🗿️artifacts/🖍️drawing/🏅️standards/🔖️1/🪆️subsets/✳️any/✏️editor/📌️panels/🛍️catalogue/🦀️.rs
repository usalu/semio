//! 🛍️ Drawing play app panel — the layer-kind catalogue (constitutional: was `ui`'s `Panels` region,
//! catalogue half).
//!
//! 🪟️ The fixed roster of layer kinds is ONE windowed section over a single `&[CatalogueRow]` slice,
//! so the section stamps its full extent and the host materialises the slice it can see — no
//! truncation, no `+N` row.
//!
//! 🕹️ Deliberately UNBOUND to any interaction domain: catalogue rows are not document targets, they
//! only carry their own drag payload. Combining layers is the whole-artifact `combineBoolean`
//! verb (palette, menus, the boolean utility), never a catalogue row.

use crate::terminology::DrawingPlayLabels;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedMap;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;
use semio_ui_contract as ui;

pub const DRAWING_PLAY_BODY_CATALOGUE: &str = "drawing.play.catalogue";

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: semio_ui_locale::LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(DRAWING_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ One row of the catalogue's single logical roster: a draggable layer kind.
enum CatalogueRow {
    Kind(&'static str, LabelText, &'static str),
}

fn catalogue_rows(labels: &DrawingPlayLabels) -> Vec<CatalogueRow> {
    vec![
        CatalogueRow::Kind("path", labels.kind_path, "pen-tool"),
        CatalogueRow::Kind("shape:rect", labels.kind_rectangle, "square"),
        CatalogueRow::Kind("shape:ellipse", labels.kind_ellipse, "circle"),
        CatalogueRow::Kind("shape:line", labels.kind_line, "minus"),
        CatalogueRow::Kind("shape:polygon", labels.kind_polygon, "hexagon"),
        CatalogueRow::Kind("text", labels.kind_text, "type"),
        CatalogueRow::Kind("image", labels.kind_image, "image"),
        CatalogueRow::Kind("group", labels.kind_group, "folder"),
        CatalogueRow::Kind("boolean", labels.kind_boolean, "combine"),
        CatalogueRow::Kind("trace", labels.kind_trace, "scan-line"),
    ]
}

fn kind_row(kind: &str, label: LabelText, icon: &str) -> UiAssemblyResult<BuiltNode> {
    let mut drag_data = UiFixedMap::default();
    let key = UiText::try_from_str(crate::panels::layers::DRAWING_LAYER_KIND_DRAG_MIME).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "drawing drag mime admission failed"))?;
    let value = UiText::try_from_string(semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::object([("kind".to_string(), semio_framework_value::DslValue::String(kind.to_string()))])))
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "drawing drag payload admission failed"))?;
    drag_data.try_push(key, value).map_err(|refusal| PluginAssemblyError::new("ui.fixed-capacity", format!("drawing drag map admission failed: {refusal}")))?;
    let label = ui::Label::try_from(label.as_str()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "drawing catalogue label admission failed"))?;
    ui::tree_item(label)
        .try_id(format!("drawing-play-catalogue.{kind}"))
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "drawing catalogue id admission failed"))?
        .icon(UiText::try_from_str(icon).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "drawing catalogue icon admission failed"))?)
        .draggable(true)
        .drag_data(drag_data)
        .try_build()
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "drawing catalogue row admission failed"))
}

pub fn render(_document: &DrawingSnapshot, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let rows = catalogue_rows(labels);
    let section = ui::Label::try_from(labels.catalogue_section.as_str()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "drawing catalogue section label admission failed"))?;
    PanelTreeBuilder::new("drawing-play-catalogue")?
        .window_section(windows, "drawing-play-catalogue", Some(section), true, &rows, |row| match row {
            CatalogueRow::Kind(kind, label, icon) => kind_row(kind, *label, icon),
        })?
        .build()
}
//#endregion 🔖️Render
