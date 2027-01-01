//! 🖌️ One typed stroke-paint edit with the document's normal undo boundary.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_model::fill::{FillEdit,place_gradient,stroke_paint::{edit_stroke_paint,stroke_fill}};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation};

#[derive(Clone,Debug,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="edit-stroke-paint")]
pub struct EditStrokePaint {
    pub layer_id:String,
    #[dsl(statements,block)]
    pub edit:Box<FillEdit>,
}

/// 🖌️ Plans one stroke replacement, preserving the fill and all other stroke fields.
pub fn plan(payload:&EditStrokePaint,document:&DrawingSnapshot)->Result<DrawingMutation,&'static str>{
    let layer=semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&payload.layer_id).ok_or("drawing.path.select-a-layer-to-edit")?;
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&payload.layer_id){return Err("drawing.layer.unlock-the-layer-before-editing");}
    let stroke=semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.stroke.as_ref().ok_or("drawing.stroke.enable-first")?;
    let previous=stroke_fill(stroke);
    let mut next=edit_stroke_paint(stroke,&payload.edit)?;
    crate::edit_fill::validate_pattern_asset(document,next.paint.as_ref())?;
    if let (FillEdit::Type{..},Some(paint))=(&*payload.edit,next.paint.as_mut()){
        if std::mem::discriminant(&previous)!=std::mem::discriminant(paint){
            let bounds=semio_s_artifact_draw_drawing_geometry::path_segments_bounds(&semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(layer));
            place_gradient(Some(&previous),paint,bounds.map(|(x,y,width,height)|[x,y,width,height]));
        }
    }
    Ok(semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke(payload.layer_id.clone().into(),Some(next)))
}

pub fn handle(payload:&EditStrokePaint,doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{
    Ok(Emit::mutations(vec![plan(payload,doc.snapshot).map_err(Fault::from)?]))
}
