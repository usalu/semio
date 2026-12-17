//! 🧱️ Certifies and cuts an ideal depth-stopped concrete anchor bore.
use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
use crate::rotary_hammer::{Bounds,Cut,Hold,Plan,Tool,plan};
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure,StockMaterial};

/// 🔍️ Uses certified cured stock and authored support, stop and extraction witnesses.
pub fn certified_rotary_hammer(stock: Option<(StockMaterial,Bounds)>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=Bounds>)->Result<Plan,&'static str>{
    let Some((material,bounds))=stock else{return Err("rotary hammer needs certified cured concrete");};
    let ProcessMeasure::RotaryHammerAnchorBore {radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset,datum,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed}=measure else{return Err("expected rotary hammer anchor bore");};
    let cut=Cut{radius:*radius,depth:*depth,tip_length:*tip_length};
    let tool=Tool{max_drill_depth:*max_drill_depth,usable_bit_length:*usable_bit_length,stop_depth:*stop_depth,approach:*approach,minimum_web:*minimum_web,minimum_edge:*minimum_edge,collar_radius:*collar_radius,collar_height:*collar_height,guard_radius:*guard_radius,guard_height:*guard_height,body_size:*body_size,body_offset:*body_offset};
    let hold=Hold{table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max],dust_extraction_confirmed:*dust_extraction_confirmed};
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan(bounds,material==StockMaterial::Concrete,*datum,cut,tool,hold,&occupied).map_err(|_|"rotary hammer depth stop, stock support, dust extraction or clearance is invalid")
}

/// 🌀️ Publishes a validated blind cylindrical and conical boundary with the certified removal.
pub fn cut_rotary_hammer(kernel:&mut Brep,blank:&GeometryHandle,plan:&Plan,datum:[f64;3],radius:f64,tip_length:f64)->Result<(GeometryHandle,f64),BrepError>{
    let before=kernel.precise_volume_sync(blank)?;
    let cut=kernel.top_entry_bore_sync(blank,datum,radius,plan.tip+tip_length,plan.tip)?;
    let result=(||{
        kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("rotary hammer result failed the closed-solid gate".into()))?;
        let after=kernel.precise_volume_sync(&cut)?;
        let removed=before-after;
        if !removed.is_finite()||(removed-plan.removed_volume).abs()>1e-12_f64.max(plan.removed_volume*1e-5){
            return Err(BrepError::Operation("rotary hammer removed a different volume than its depth stop".into()));
        }
        Ok(after)
    })();
    match result {
        Ok(after)=>Ok((cut,after)),
        Err(error)=>{kernel.dispose_sync(&cut);Err(error)}
    }
}
