//! ♻️ Paid capture of an original fenestration and its complete ordered polygon.
use semio_framework_value::{RetainedCloneRef,ValueError};
use semio_s_artifact_energy_model_native_mutations_lifecycle::construction::{OwnedRowField,RowBirthSpec,RowFieldSource,RowFieldsPair,RowFieldsPreparation};
use crate::snapshot::state::StateFenestration;

/// 📦️ A single private restore record retains the exact original rank and polygon.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalFenestrationRestore { pub create: crate::CreateFenestration, pub vertices_m: Vec<[f64;3]> }

/// 🏷️ Retained access to the original name.
pub struct OriginalName;
impl RowFieldSource for OriginalName {
 type Payload=StateFenestration;type Value=String;
 fn field(p:RetainedCloneRef<'_,Self::Payload>)->RetainedCloneRef<'_,String>{p.project(0,|p|p.name.get())}
}
/// 📐️ Retained access to the original authored ring.
pub struct OriginalVertices;
impl RowFieldSource for OriginalVertices {
 type Payload=StateFenestration;type Value=Vec<[f64;3]>;
 fn field(p:RetainedCloneRef<'_,Self::Payload>)->RetainedCloneRef<'_,Self::Value>{p.project(1,|p|p.vertices_m.get())}
}
/// 🧳️ Captures both original variable fields through the funded row-birth service.
pub struct OriginalFenestrationCapture;
impl RowBirthSpec for OriginalFenestrationCapture {
 type Payload=StateFenestration;type Context=usize;type Row=OriginalFenestrationRestore;
 type Fields=RowFieldsPair<Self::Payload,OwnedRowField<OriginalName>,OwnedRowField<OriginalVertices>>;
 fn validate_context(rank:usize)->Result<(),ValueError>{u32::try_from(rank).map(|_|()).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"an original aperture rank exceeds its inverse field"))}
 fn finish(p:RetainedCloneRef<'_,Self::Payload>,(name,vertices_m):<Self::Fields as RowFieldsPreparation<Self::Payload>>::Fields,rank:usize)->Result<Self::Row,ValueError>{
  let row=p.get();let index=u32::try_from(rank).map_err(|_|semio_s_artifact_energy_model_native_mutations::scalar::invalid())?;
  Ok(OriginalFenestrationRestore{create:crate::CreateFenestration{id:row.id,name,surface_id:row.surface_id,u_value_w_m2k:row.u_value_w_m2k,shgc:row.shgc,vlt:row.vlt,area_m2:row.area_m2,height_m:row.height_m,sill_height_m:row.sill_height_m,frame_conductance_w_k:row.frame_conductance_w_k,divider_conductance_w_k:row.divider_conductance_w_k,overhang_depth_m:row.overhang_depth_m,overhang_offset_m:row.overhang_offset_m,fin_depth_m:row.fin_depth_m,fin_offset_m:row.fin_offset_m,glazing_construction_id:*row.glazing_construction_id.get(),index:Some(index)},vertices_m})
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn restore_capture_retains_rank_bounds() {
  assert!(OriginalFenestrationCapture::validate_context(0).is_ok());
  assert!(OriginalFenestrationCapture::validate_context(u32::MAX as usize).is_ok());
  if let Some(rank)=(u32::MAX as usize).checked_add(1) { assert!(OriginalFenestrationCapture::validate_context(rank).is_err()); }
 }
}
