//! ✏️ ✏️ Layout play app commands command — `add-page`.

use crate::config::{LayoutConfigMutation, LayoutConfig};
use crate::faults::PAGE_UNKNOWN;
use semio_s_artifact_layout_layout_mutations_content::create_page::CreatePage;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{PageColumns, PageMargins};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-page")]
pub struct AddPage {
    pub after_page_id: Option<String>,
}

/// 📄️ The page a new page follows and copies its format from: the named one, else the last page of the document; `None` for an empty document, a missing named page is refused.
fn template_position(document: &LayoutSnapshot, after_page_id: Option<&str>) -> Result<Option<usize>, Fault> {
    match after_page_id.filter(|id| !id.is_empty()) {
        Some(id) => document.pages.iter().position(|page| page.id == id).map(Some).ok_or_else(|| PAGE_UNKNOWN.fault()),
        None => Ok(document.pages.len().checked_sub(1)),
    }
}

pub fn handle(payload: &AddPage, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let document = doc.snapshot;
    let template_index = template_position(document, payload.after_page_id.as_deref())?;
    let template = template_index.map(|index| &document.pages[index]);
    let (width, height, spread_id, parent_page_id, margins, columns) = template.map_or((595.0, 842.0, "spread-1".into(), None, PageMargins { top: 48.0, right: 36.0, bottom: 48.0, left: 36.0 }, PageColumns { count: 1, gutter: 0.0 }), |page| {
        (page.width, page.height, page.spread_id.clone(), page.parent_page_id.clone(), page.margins.clone(), page.columns.clone())
    });
    let page_id = doc.operation()?.entity_id("page", "add-page")?;
    let layer_id = format!("layer-{page_id}");
    let index = template_index.map_or(0, |index| index + 1);
    let page = semio_s_artifact_layout_layout_model::Page {background_drawing:None,
        id: page_id.clone(),
        name: format!("Page {}", document.pages.len() + 1),
        spread_id,
        parent_page_id,
        width,
        height,
        margins,
        columns,
        guides: Vec::new(),
        layer_ids: vec![layer_id.clone()],
        layers: vec![semio_s_artifact_layout_layout_model::Layer { id: layer_id, name: "Content".into(), visible: true, locked: false, object_ids: Vec::new() }],
        frames: Vec::new(),
        overrides: Vec::new(), groups: Vec::new(),
    };
    Ok(Emit {
        artifact_mutations: vec![LayoutMutation::CreatePage(CreatePage { page, index: Some(index) })],
        ..Default::default()
    })
}

/// 🪪 The page identity emitted by the command, also used to focus its invoking window.
pub fn created_page_id(mutations: &[LayoutMutation]) -> Option<&str> {
    mutations.iter().find_map(|mutation| match mutation {
        LayoutMutation::CreatePage(created) => Some(created.page.id.as_str()),
        _ => None,
    })
}
