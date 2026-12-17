// Candidate replay helpers; the record schema and joint graph remain separately owned.
export const helpers = `
/// 🔩️ Resolves an authored axial weld against one certified mild-steel member.
fn certified_stud_welder(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::stud_welder_axial::Plan,&'static str>{
 use crate::stud_welder_axial::{self,Stud,Fusion,Tool,Hold};
 let Some((material,bounds))=stock else{return Err("stud welding requires certified steel stock")};
 let ProcessMeasure::StudWelderAxial{radius,length,fusion_radius,base_penetration,stud_penetration,min_bottom_web,current_amps,duration_seconds,rated_current,rated_duration,minimum_edge,ferrule_inner,ferrule_outer,ferrule_height,approach,settle,arc_lift,body_size,body_offset,datum,table_min,table_max,clamp_min,clamp_max,contact_confirmed,clean_surface_confirmed,clamp_confirmed}=measure else{return Err("expected axial stud weld")};
 let stud=Stud{radius:*radius,length:*length};
 let fusion=Fusion{radius:*fusion_radius,base_penetration:*base_penetration,stud_penetration:*stud_penetration,min_bottom_web:*min_bottom_web,current_amps:*current_amps,duration_seconds:*duration_seconds};
 let tool=Tool{rated_current:*rated_current,rated_duration:*rated_duration,minimum_edge:*minimum_edge,ferrule_inner:*ferrule_inner,ferrule_outer:*ferrule_outer,ferrule_height:*ferrule_height,approach:*approach,settle:*settle,arc_lift:*arc_lift,body_size:*body_size,body_offset:*body_offset};
 let hold=Hold{table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max],contact_confirmed:*contact_confirmed,clean_surface_confirmed:*clean_surface_confirmed,clamp_confirmed:*clamp_confirmed};
 let occupied=occupied.into_iter().collect::<Vec<_>>();
 stud_welder_axial::plan(bounds,material==StockMaterial::MildSteel,*datum,stud,fusion,tool,hold,&occupied).map_err(|_|"stud contact, calibration, fixture or clearance is invalid")
}

/// 🧱️ Publishes a closed cylindrical stud on the exact certified base datum.
fn stud_welder_result(kernel:&mut Brep,input:&PieceRecord,measure:&ProcessMeasure,plan:&crate::stud_welder_axial::Plan)->Result<StepResult,BrepError>{
 let ProcessMeasure::StudWelderAxial{radius,length,datum,..}=measure else{return Err(BrepError::InvalidInput("expected axial stud weld".into()))};
 let original=kernel.cylinder_prim_sync(*radius,*length)?;
 let placed=kernel.translate_sync(&original,*datum);kernel.dispose_sync(&original);let placed=placed?;
 let checked=(||{
  kernel.validate_gate_sync(&placed).map_err(|_|BrepError::Operation("stud boundary is not closed".into()))?;
  let volume=kernel.precise_volume_sync(&placed)?;
  if !volume.is_finite()||(volume-plan.stud_volume).abs()>1e-12_f64.max(plan.stud_volume*1e-5){return Err(BrepError::Operation("stud boundary differs from the planned cylinder".into()))}
  let mut stud=record_of(kernel,placed.clone(),Some(StockMaterial::MildSteel))?;stud.volume=plan.stud_volume;
  Ok(StepResult{outputs:vec![input.clone(),stud],component:None,failure:None})
 })();
 if checked.is_err(){kernel.dispose_sync(&placed)}checked
}
`;
