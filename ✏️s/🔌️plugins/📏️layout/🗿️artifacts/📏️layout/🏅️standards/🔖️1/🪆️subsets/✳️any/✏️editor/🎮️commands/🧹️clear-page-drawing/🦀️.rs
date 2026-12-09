//! 🧹️ App-wide `clear-page-drawing`: removes the Drawing child reference of one explicitly named page; it never reads a window.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::set_page_background_drawing::SetPageBackgroundDrawing;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "clear-page-drawing")]
pub struct ClearPageDrawing {
    pub page_id: String,
}

/// 🧹️ Clears the named page's Drawing; a page without one is already clear, an unknown page is refused.
pub fn handle(payload: &ClearPageDrawing, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let page = doc.snapshot.pages.iter().find(|page| page.id == payload.page_id).ok_or_else(|| Fault::from("layout-page-unknown"))?;
    Ok(if page.background_drawing.is_some() {
        Emit::mutations(vec![LayoutMutation::SetPageBackgroundDrawing(SetPageBackgroundDrawing { page_id: page.id.clone(), drawing: None })])
    } else {
        Emit::default()
    })
}
