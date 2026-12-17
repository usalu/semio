//! 📐️ SVG image placement composes its local x/y translation before the element transform.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use semio_s_artifact_draw_drawing_model::{DrawingLayerBase,affine::drawing_matrix_to_transform};
use super::image::ImagePlacement;
pub fn image_matrix(placement:ImagePlacement)->Result<[f64;6],ValueError>{
 let [a,b,c,d,e,f]=placement.transform;let x=a*placement.x+c*placement.y+e;let y=b*placement.x+d*placement.y+f;
 let matrix=[a,b,c,d,x,y];if !matrix.iter().all(|n|n.is_finite())||!placement.width.is_finite()||!placement.height.is_finite()||placement.width<=0.||placement.height<=0.{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"SVG image placement is not finite and positive"))}Ok(matrix)
}
pub fn apply(source:OriginalSourceTurnIdentity,placement:ImagePlacement,base:&mut DrawingLayerBase,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
 let before=effect.performed_work();let result=(||{if effect.work_source_turn()!=Some(source){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG image placement changed source"))}let d=RetirementDemand{copy_bytes:std::mem::size_of_val(&base.transform),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"SVG image placement work refused"))}let matrix=image_matrix(placement)?;base.transform=drawing_matrix_to_transform(matrix);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
