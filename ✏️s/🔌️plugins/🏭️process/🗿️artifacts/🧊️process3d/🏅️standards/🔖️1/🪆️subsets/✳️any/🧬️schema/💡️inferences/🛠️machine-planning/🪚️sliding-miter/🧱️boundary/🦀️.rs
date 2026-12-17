//! 📐️ Exact closed mitered prism construction from two certified sloped XY sections.
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
use super::MiterPlan;

/// 🪵️ Extrudes each counterclockwise section and validates both closed solids.
pub fn sliding_miter_remainders(kernel:&mut Brep,plan:&MiterPlan)->Result<[GeometryHandle;2],BrepError>{
 let [bottom,top]=plan.z;
 if !bottom.is_finite()||!top.is_finite()||top<=bottom{return Err(BrepError::InvalidInput("invalid miter extrusion".into()))}
 let build=|kernel:&mut Brep,section:[[f64;2];4]|{
  let points=section.map(|[x,y]|[x,y,bottom]);
  let face=kernel.planar_face_from_points_sync(&points)?;
  let result=kernel.extrude_sync(&face,[0.0,0.0,1.0],top-bottom);
  kernel.dispose_sync(&face);
  let solid=result?;
  if let Err(issues)=kernel.validate_gate_sync(&solid){kernel.dispose_sync(&solid);return Err(BrepError::Operation(format!("miter boundary failed validation: {issues:?}")))}
  Ok(solid)
 };
 let left=build(kernel,plan.sections[0])?;
 match build(kernel,plan.sections[1]){Ok(right)=>Ok([left,right]),Err(error)=>{kernel.dispose_sync(&left);Err(error)}}
}
