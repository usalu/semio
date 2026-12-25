//! ✏️ ✏️ Layout play app commands command — `patch-page`.

use crate::config::{LayoutConfigMutation, LayoutConfig};
use crate::faults::{at_least, number, positive, whole, DRAWING_CHILD_ROUTE, PAGE_REQUIRED, PAGE_UNKNOWN, PARENT_UNKNOWN};
use semio_s_artifact_layout_layout_mutations_content::change_page_height::ChangePageHeight;
use semio_s_artifact_layout_layout_mutations_content::change_page_width::ChangePageWidth;
use semio_s_artifact_layout_layout_mutations_content::delete_page::DeletePage;
use semio_s_artifact_layout_layout_mutations_content::rename_page::RenamePage;
use semio_s_artifact_layout_layout_mutations_content::set_page_spread::SetPageSpread;
use semio_s_artifact_layout_layout_mutations_content::reorder_layer::ReorderLayer;
use semio_s_artifact_layout_layout_mutations_content::reorder_pages::ReorderPages;
use semio_s_artifact_layout_layout_mutations_frames::create_layer::CreateLayer;
use semio_s_artifact_layout_layout_mutations_frames::delete_layer::DeleteLayer;
use semio_s_artifact_layout_layout_mutations_content::set_page_guides::SetPageGuides;
use semio_s_artifact_layout_layout_mutations_content::set_page_parent::SetPageParent;
use semio_s_artifact_layout_layout_model::LayoutRect;
use semio_s_artifact_layout_layout_mutations_frames::update_layer::UpdateLayer;
use semio_s_artifact_layout_layout_mutations_content::update_page_columns::UpdatePageColumns;
use semio_s_artifact_layout_layout_mutations_content::update_page_margins::UpdatePageMargins;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Shared
/// 🎯️ Builds the exact semantic mutation for a `patchPage` field write from the command's text
/// `value`; unknown fields/mistyped (non-numeric where a number is expected) values yield `None`.
/// `marginTop`/`marginRight`/`marginBottom`/`marginLeft`/`columnsCount`/`columnsGutter` read the
/// page's OTHER current value(s) so `update-page-margins`/`update-page-columns` stay atomic.
fn page_field_mutation(document: &LayoutSnapshot, page: &Page, field: &str, value: &str) -> Option<LayoutMutation> {
    let id = page.id.clone();
    match field {
        "name" => Some(LayoutMutation::RenamePage(RenamePage { id, new_name: value.into() })),
        "width" => value.parse::<f64>().ok().map(|new_width| LayoutMutation::ChangePageWidth(ChangePageWidth { id, new_width })),
        "height" => value.parse::<f64>().ok().map(|new_height| LayoutMutation::ChangePageHeight(ChangePageHeight { id, new_height })),
        "marginTop" => value.parse::<f64>().ok().map(|top| LayoutMutation::UpdatePageMargins(UpdatePageMargins { id, top, right: page.margins.right, bottom: page.margins.bottom, left: page.margins.left })),
        "marginRight" => value.parse::<f64>().ok().map(|right| LayoutMutation::UpdatePageMargins(UpdatePageMargins { id, top: page.margins.top, right, bottom: page.margins.bottom, left: page.margins.left })),
        "marginBottom" => value.parse::<f64>().ok().map(|bottom| LayoutMutation::UpdatePageMargins(UpdatePageMargins { id, top: page.margins.top, right: page.margins.right, bottom, left: page.margins.left })),
        "marginLeft" => value.parse::<f64>().ok().map(|left| LayoutMutation::UpdatePageMargins(UpdatePageMargins { id, top: page.margins.top, right: page.margins.right, bottom: page.margins.bottom, left })),
        "columnsCount" => value.parse::<f64>().ok().map(|v| LayoutMutation::UpdatePageColumns(UpdatePageColumns { id, count: v.max(0.0) as u32, gutter: page.columns.gutter })),
        "columnsGutter" => value.parse::<f64>().ok().map(|gutter| LayoutMutation::UpdatePageColumns(UpdatePageColumns { id, count: page.columns.count, gutter })),
        "addGuide" => {
            let mut guides = page.guides.clone();
            if guides.len() >= 64 {
                return None;
            }
            guides.push(LayoutRect { x: 0.0, y: 0.0, width: page.width, height: 0.0 });
            Some(LayoutMutation::SetPageGuides(SetPageGuides { id, guides }))
        }
        "addLayer" => {
            if page.layers.len() >= 16 {
                return None;
            }
            let mut index = page.layers.len() + 1;
            let layer_id = loop {
                let candidate = format!("layer-{index}");
                if page.layers.iter().all(|layer| layer.id != candidate) {
                    break candidate;
                }
                index += 1;
            };
            let trimmed = value.trim();
            let name = if trimmed.is_empty() { "Layer".to_string() } else { trimmed.to_string() };
            Some(LayoutMutation::CreateLayer(CreateLayer { page_id: id, id: layer_id, name, index: None }))
        }
        "spreadId" => Some(LayoutMutation::SetPageSpread(SetPageSpread { id, spread_id: value.into(), index: None })),
        "parentPageId" => {
            let trimmed = value.trim();
            let parent_page_id = (!trimmed.is_empty()).then(|| trimmed.to_string());
            Some(LayoutMutation::SetPageParent(SetPageParent { id, parent_page_id }))
        }
        "delete" => (document.pages.len() > 1).then(|| LayoutMutation::DeletePage(DeletePage { id })),
        "moveEarlier" => {
            let index = document.pages.iter().position(|item| item.id == page.id)?;
            (index > 0).then(|| LayoutMutation::ReorderPages(ReorderPages { id, to_index: index - 1 }))
        }
        "moveLater" => {
            let index = document.pages.iter().position(|item| item.id == page.id)?;
            (index + 1 < document.pages.len()).then(|| LayoutMutation::ReorderPages(ReorderPages { id, to_index: index + 1 }))
        }
        _ => guide_mutation(page, field, value).or_else(|| layer_mutation(page, field, value)),
    }
}


fn guide_mutation(page: &Page, field: &str, value: &str) -> Option<LayoutMutation> {
    let rest = field.strip_prefix("guide.")?;
    let (index_text, key) = rest.split_once('.')?;
    let index = index_text.parse::<usize>().ok()?;
    let mut guides = page.guides.clone();
    if key == "delete" {
        if index >= guides.len() {
            return None;
        }
        guides.remove(index);
    } else if matches!(key, "moveEarlier" | "moveLater") {
        let to = if key == "moveEarlier" { index.checked_sub(1)? } else { index + 1 };
        if index >= guides.len() || to >= guides.len() {
            return None;
        }
        guides.swap(index, to);
    } else {
        let guide = guides.get_mut(index)?;
        let number = value.parse::<f64>().ok()?;
        match key {
            "x" => guide.x = number,
            "y" => guide.y = number,
            "width" => guide.width = number,
            "height" => guide.height = number,
            _ => return None,
        }
    }
    Some(LayoutMutation::SetPageGuides(SetPageGuides { id: page.id.clone(), guides }))
}

fn layer_mutation(page: &Page, field: &str, value: &str) -> Option<LayoutMutation> {
    let (layer_id, key) = field.rsplit_once('.')?;
    if !matches!(key, "name" | "visible" | "locked" | "delete" | "moveEarlier" | "moveLater") {
        return None;
    }
    let layer = page.layers.iter().find(|layer| layer.id == layer_id)?;
    if key == "delete" {
        return Some(LayoutMutation::DeleteLayer(DeleteLayer { page_id: page.id.clone(), id: layer.id.clone() }));
    }
    if matches!(key, "moveEarlier" | "moveLater") {
        let index = page.layers.iter().position(|item| item.id == layer_id)?;
        let to_index = if key == "moveEarlier" { index.checked_sub(1)? } else { (index + 1).min(page.layers.len().saturating_sub(1)) };
        return Some(LayoutMutation::ReorderLayer(ReorderLayer { page_id: page.id.clone(), layer_id: layer_id.into(), to_index }));
    }
    let mut name = layer.name.clone();
    let mut visible = layer.visible;
    let mut locked = layer.locked;
    match key {
        "name" => name = value.to_string(),
        "visible" => visible = matches!(value.trim(), "true" | "1"),
        "locked" => locked = matches!(value.trim(), "true" | "1"),
        _ => return None,
    }
    Some(LayoutMutation::UpdateLayer(UpdateLayer { page_id: page.id.clone(), layer_id: layer_id.to_string(), name, visible, locked }))
}
//#endregion 🔖️Shared

//#region 🔖️AddFrame
//#endregion 🔖️AddFrame

//#region 🔖️AddPage
//#endregion 🔖️AddPage

//#region 🔖️PatchPage
//#endregion 🔖️PatchPage

//#region 🔖️PatchFrame
//#endregion 🔖️PatchFrame

#[derive(Clone, Default, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-page")]
pub struct PatchPage {
    pub page_id: Option<String>,
    pub field: String,
    pub value: String,
}

/// 🛂️ Refuses text a numeric page or guide field cannot hold and a parent page the document lacks.
fn check_value(document: &LayoutSnapshot, field: &str, value: &str) -> Result<(), Fault> {
    let guide = field.strip_prefix("guide.").and_then(|rest| rest.split_once('.')).map(|(_, key)| key);
    match (field, guide) {
        ("width" | "height", _) => positive(value).map(drop),
        ("marginTop" | "marginRight" | "marginBottom" | "marginLeft", _) | (_, Some("x" | "y")) => number(value).map(drop),
        ("columnsCount", _) => whole(value, 1).map(drop),
        ("columnsGutter", _) | (_, Some("width" | "height")) => at_least(value, 0.0).map(drop),
        ("parentPageId", _) if !value.trim().is_empty() && document.parent_pages.iter().all(|parent| parent.id != value.trim()) => Err(PARENT_UNKNOWN.fault()),
        _ => Ok(()),
    }
}

pub fn handle(payload: &PatchPage, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if matches!(payload.field.as_str(),"pageDrawingWidth"|"pageDrawingHeight"|"copyDocumentDrawing") { return Err(DRAWING_CHILD_ROUTE.fault()); }
    let page_id = payload.page_id.as_deref().filter(|id| !id.is_empty()).ok_or_else(|| PAGE_REQUIRED.fault())?;
    let page = doc.snapshot.pages.iter().find(|page| page.id == page_id).ok_or_else(|| PAGE_UNKNOWN.fault())?;
    if matches!(payload.field.as_str(), "format" | "orientation") {
        return Ok(Emit::mutations(page_format::mutations(page, &payload.field, &payload.value)?));
    }
    check_value(doc.snapshot, &payload.field, &payload.value)?;
    match page_field_mutation(doc.snapshot, page, &payload.field, &payload.value) {
        Some(mutation) => Ok(Emit::mutations(vec![mutation])),
        None => Ok(Emit::default()),
    }
}

#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod drawing_control_tests;

#[path="🖼️drawing/🦀️.rs"]pub mod drawing;
#[path="📏️page-format/🦀️.rs"]pub mod page_format;
