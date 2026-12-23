//! 🌱️ Layout play app commands command — `create-page-drawing`: an empty page gains its own Drawing member in one edit.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{DRAWING_EXISTS, PAGE_UNKNOWN};
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::os_store::artifact_child::ArtifactChild;
use semio_plugin::app::{ChildEmitGenesis, ChildEmitPreparation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{default_drawing_document, DrawingArtboard};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::LayoutDrawingMember;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::set_page_background_drawing::SetPageBackgroundDrawing;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "create-page-drawing")]
pub struct CreatePageDrawing {
    pub page_id: String,
}

/// 🌱️ Emits the page's reference to a new Drawing and that Drawing's genesis, sized to the page.
pub fn handle(command: &CreatePageDrawing, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let page = doc.snapshot.pages.iter().find(|page| page.id == command.page_id).ok_or_else(|| PAGE_UNKNOWN.fault())?;
    if page.background_drawing.is_some() {
        return Err(DRAWING_EXISTS.fault());
    }
    let child_id = doc.operation()?.entity_id("drawing", "create-page-drawing")?;
    let target = ArtifactRef { artifact_id: child_id.clone(), dialect: ArtifactDialect { artifact_kind: "s.draw.drawing".into(), standard: "1".into(), subset: "*".into() } };
    let mut drawing: DrawingSnapshot = default_drawing_document(&child_id, Some(&page.name));
    drawing.artboard = Some(DrawingArtboard { width: page.width, height: page.height });
    let genesis = ChildEmitGenesis { reference: target.clone(), initial_pack: drawing.encode_pack() };
    let member = LayoutDrawingMember { handle: ArtifactChild::new(child_id.clone(), target) };
    let mut emit = Emit::mutations(vec![LayoutMutation::SetPageBackgroundDrawing(SetPageBackgroundDrawing { page_id: page.id.clone(), drawing: Some(member) })]);
    emit.child_preparations.push_front(ChildEmitPreparation::with_genesis::<DrawingSnapshot, DrawingMutation>("pages", child_id, genesis, Vec::new()));
    Ok(emit)
}
