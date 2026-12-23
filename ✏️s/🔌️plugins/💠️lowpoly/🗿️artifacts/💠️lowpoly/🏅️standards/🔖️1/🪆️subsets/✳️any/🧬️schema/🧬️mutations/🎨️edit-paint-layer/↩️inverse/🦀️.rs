//! ↩️ Restores exact pre-edit octets after validating canonical layer and run bounds.
use super::EditPaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model::{PixelRun,snapshot::LowpolySnapshot};
pub fn inverse<Op:From<EditPaintLayer>>(payload:&EditPaintLayer,base:&LowpolySnapshot)->Result<Vec<Op>,semio_framework_value::ValueError>{
 let Some(object)=base.objects.iter().find(|object|object.id==payload.object_id)else{return Ok(Vec::new())};let Some(at)=object.layer_position(payload.layer_index,payload.layer_id.as_deref())else{return Ok(Vec::new())};let layer=&object.paint_layers[at];layer.validate_pixels()?;let extent=object.texture_side()*object.texture_side()*4;
 let mut inverse_runs=Vec::with_capacity(payload.runs.len());for run in &payload.runs{let start=run.offset as usize;let end=start.checked_add(run.bytes.len()).filter(|end|*end<=extent).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"paint run exceeds canonical texture extent"))?;let bytes=if layer.pixels.is_empty(){vec![0;run.bytes.len()]}else{layer.pixels[start..end].to_vec()};inverse_runs.push(PixelRun{offset:run.offset,bytes});}
 Ok(vec![Op::from(EditPaintLayer{object_id:payload.object_id.clone(),layer_index:at,runs:inverse_runs,layer_id:None})])
}
