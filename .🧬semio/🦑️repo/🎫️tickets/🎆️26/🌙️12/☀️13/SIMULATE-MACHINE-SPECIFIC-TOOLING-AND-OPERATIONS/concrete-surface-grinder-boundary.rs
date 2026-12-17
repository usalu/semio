//! 🪨️ Exact ideal calibrated surface-grinder capsule subtraction.
use crate::concrete_surface_grinder::{Plan,Tool};
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};

/// 🪨️ Cuts the admitted local swath and verifies its closed solid and removed volume.
pub fn cut_surface_grind(kernel:&mut Brep,blank:&GeometryHandle,plan:&Plan,tool:Tool)->Result<(GeometryHandle,f64),BrepError>{
 let origin=[plan.start[0],plan.start[1],plan.start[2]-tool.grind_depth];
 let mut temporary=Vec::new();
 let result=(||{
  let local=kernel.translate_sync(blank,origin.map(|v|-v))?;temporary.push(local.clone());
  let before=kernel.precise_volume_sync(&local)?;
  let cutter=kernel.capsule_prism_sync(plan.end[0]-plan.start[0],tool.pad_diameter*0.5,tool.grind_depth+tool.approach)?;temporary.push(cutter.clone());
  let remainder=kernel.compound_cut_sync(&local,&[cutter])?;temporary.push(remainder.clone());
  kernel.validate_gate_sync(&remainder).map_err(|_|BrepError::Operation("surface grinding failed closed-solid gate".into()))?;
  let after=kernel.precise_volume_sync(&remainder)?;let removed=before-after;
  if !removed.is_finite()||(removed-plan.removed).abs()>1e-12_f64.max(plan.removed*1e-5){return Err(BrepError::Operation("surface grinding volume disagrees with certified capsule".into()))}
  let output=kernel.translate_sync(&remainder,origin)?;
  if let Err(error)=kernel.validate_gate_sync(&output){kernel.dispose_sync(&output);return Err(error)}
  Ok((output,after))
 })();
 for handle in temporary{kernel.dispose_sync(&handle)}
 result
}

use crate::concrete_surface_grinder::{self,Bounds,Support};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure,StockMaterial};
/// 🪨️ Certifies material, authored support, tool path and all live obstacles.
pub fn certified_surface_grind(stock:Option<(StockMaterial,Bounds)>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=Bounds>)->Result<(Plan,Tool),&'static str>{
 let Some((material,bounds))=stock else{return Err("surface grinding requires certified concrete")};
 let ProcessMeasure::ConcreteSurfaceGrind{pad_diameter,grind_depth,max_pass_depth,feed_travel,minimum_web,shroud_radius,shroud_bottom_offset,shroud_height,body_size,body_offset,approach,pad_height,start,end,axis,platform_min,platform_max,supported,extraction_confirmed}=measure else{return Err("expected concrete surface grinding")};
 let tool=Tool{pad_diameter:*pad_diameter,grind_depth:*grind_depth,max_pass_depth:*max_pass_depth,feed_travel:*feed_travel,minimum_web:*minimum_web,shroud_radius:*shroud_radius,shroud_bottom_offset:*shroud_bottom_offset,shroud_height:*shroud_height,body_size:*body_size,body_offset:*body_offset,approach:*approach,pad_height:*pad_height};
 let support=Support{platform:[*platform_min,*platform_max],supported:*supported,extraction_confirmed:*extraction_confirmed};
 let plan=concrete_surface_grinder::plan(bounds,material==StockMaterial::Concrete,*start,*end,*axis,tool,support,&occupied.into_iter().collect::<Vec<_>>())?;
 Ok((plan,tool))
}
