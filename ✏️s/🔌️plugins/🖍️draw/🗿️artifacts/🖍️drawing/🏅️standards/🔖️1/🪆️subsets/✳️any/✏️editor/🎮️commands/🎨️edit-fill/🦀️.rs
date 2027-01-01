//! 🎨️ One semantic fill edit with the artifact's normal undo boundary.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_model::fill::{edit_fill, FillEdit};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-fill")]
pub struct EditFill {
    pub layer_id: String,
    #[dsl(statements, block)]
    pub edit: Box<FillEdit>,
}

/// 🖼️ Refuses paint that refers to an asset absent from the current document.
pub fn validate_pattern_asset(document:&DrawingSnapshot,paint:Option<&semio_s_artifact_draw_drawing_model::FillStyle>)->Result<(),&'static str>{
    if let Some(semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset,..})=paint{
        if document.assets.get(asset).is_none(){return Err("drawing.document.patterns-must-reference-an-existing-asset");}
    }
    Ok(())
}

/// 📏️ Place a changed gradient type using the same layer geometry for fill and stroke.
pub(crate) fn place_edited_gradient(layer: &DrawingLayerNode, edit: &FillEdit, source: Option<&FillStyle>, next: &mut FillStyle) {
    if matches!(edit, FillEdit::Type { .. }) && source.is_none_or(|previous| std::mem::discriminant(previous) != std::mem::discriminant(next)) {
        let bounds = semio_s_artifact_draw_drawing_geometry::path_segments_bounds(&semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(layer));
        semio_s_artifact_draw_drawing_model::fill::place_gradient(source, next, bounds.map(|(x, y, width, height)| [x, y, width, height]));
    }
}

/// 🎨️ Plans one fill replacement against the current unlocked layer.
pub fn plan(payload:&EditFill,document:&DrawingSnapshot)->Result<DrawingMutation,&'static str>{
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&payload.layer_id){return Err("drawing.layer.unlock-the-layer-before-editing");}
    let layer=semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&payload.layer_id).ok_or("drawing.path.select-a-layer-to-edit")?;
    let source=semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.fill.as_ref();
    let mut fill=edit_fill(source,&payload.edit)?;
    validate_pattern_asset(document,fill.as_ref())?;
    if let Some(next) = fill.as_mut() {
        place_edited_gradient(layer, &payload.edit, source, next);
    }
    Ok(semio_s_artifact_draw_drawing_style::replace_layer_fill::mutation::replace_layer_fill(payload.layer_id.clone().into(),fill))
}

pub fn handle(payload:&EditFill,doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{
    Ok(Emit::mutations(vec![plan(payload,doc.snapshot).map_err(Fault::from)?]))
}
