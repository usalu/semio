//! 🧩️ Funded reassembly of the selected IFC Name staged carrier.
use super::*;
use semio_framework_job::{admit_original_construction_settled,original_construction_settled_quote,OriginalConstructionAdmission,OriginalConstructionDemand};

const VALIDATION_BYTES:usize=4096;
const MAX_NAME_CHARS: usize = 255;
const MAX_NAME_BYTES: usize = MAX_NAME_CHARS * 4;

pub(super) fn fits_name(value: &str) -> bool {
    value.len() <= MAX_NAME_BYTES && value.chars().count() <= MAX_NAME_CHARS
}

fn build_demand(value:&str)->Result<OriginalConstructionDemand,ValueError>{
 if !fits_name(value){return Err(invalid("name.value-limit"))}
 let parts=semio_plugin::action_staging::StagedTextParts::from_text(value).ok_or_else(||invalid("name.parts-size"))?;
 let bytes=value.len();let slots=parts.as_slice().len();let key="nameParts";
 Ok(OriginalConstructionDemand{items:slots+2,copy_bytes:bytes+key.len()+slots*size_of::<DslValue>()+size_of::<(String,DslValue)>(),capacity_bytes:bytes+key.len()+slots*size_of::<DslValue>(),release_bytes:0,depth:2})
}
fn inspect_parts(value:&DslValue)->Result<([&str;3],usize,usize),ValueError>{
 let DslValue::Array(parts)=value else{return Err(invalid("name.parts-array"))};
 if parts.is_empty()||parts.len()>3{return Err(invalid("name.parts-count"))}
 let mut borrowed=["";3];for(index,part)in parts.iter().enumerate(){borrowed[index]=part.as_str().ok_or_else(||invalid("name.parts-string"))?;}
 let validated=semio_plugin::action_staging::StagedTextParts::from_parts(&borrowed[..parts.len()]).ok_or_else(||invalid("name.parts-size"))?;
 let bytes=validated.as_slice().iter().map(|text|text.len()).sum::<usize>();
 if bytes>MAX_NAME_BYTES||validated.as_slice().iter().map(|text|text.chars().count()).sum::<usize>()>MAX_NAME_CHARS{return Err(invalid("name.value-limit"))}
 Ok((borrowed,parts.len(),bytes))
}
fn join_demand(value:&DslValue)->Result<OriginalConstructionDemand,ValueError>{
 let (_,_,bytes)=inspect_parts(value)?;
 Ok(OriginalConstructionDemand{items:1,copy_bytes:bytes+size_of::<String>(),capacity_bytes:bytes,release_bytes:0,depth:1})
}
fn quote<O>(demand:OriginalConstructionDemand)->Result<(OriginalConstructionDemand,u64),ValueError>{
 let (mut settled,fuel)=original_construction_settled_quote::<O>(demand,1)?;
 settled.copy_bytes=settled.copy_bytes.checked_add(VALIDATION_BYTES).ok_or_else(||invalid("name.parts-quote"))?;
 settled.items=settled.items.checked_add(1).ok_or_else(||invalid("name.parts-quote"))?;
 Ok((settled,fuel.checked_add(1).ok_or_else(||invalid("name.parts-quote"))?))
}
#[allow(dead_code)]
pub(super) fn build_quote(value:&str)->Result<(OriginalConstructionDemand,u64),ValueError>{quote::<(String,DslValue)>(build_demand(value)?)}
#[allow(dead_code)]
pub(super) fn join_quote(value:&DslValue)->Result<(OriginalConstructionDemand,u64),ValueError>{quote::<String>(join_demand(value)?)}

#[allow(dead_code)]
pub(super) fn build(value:&str,target:&mut Option<(String,DslValue)>,admission:&mut OriginalConstructionAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.parts-cancelled").into())}
 let (required,fuel)=build_quote(value)?;if cx.should_yield()||cx.fuel_remaining()<fuel||!required.fits(cx.retained_grant()){return Ok(false)}
 let validation=fixed(VALIDATION_BYTES);if !fits(cx,validation){return Ok(false)}pay(cx,validation)?;
 let demand=build_demand(value)?;let parts=semio_plugin::action_staging::StagedTextParts::from_text(value).ok_or_else(||invalid("name.parts-size"))?;
 let slots=parts.as_slice().len();let key="nameParts";
 admit_original_construction_settled(cx,admission,target,demand,1,|_,_|crate::details::costed((||{
  let mut key_owned=String::new();key_owned.try_reserve_exact(key.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.parts-key"))?;key_owned.push_str(key);
  let mut values=Vec::new();values.try_reserve_exact(slots).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.parts-array"))?;let mut capacity=key_owned.capacity()+values.capacity()*size_of::<DslValue>();
  for part in parts.as_slice(){let mut text=String::new();text.try_reserve_exact(part.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.parts-text"))?;text.push_str(part);capacity+=text.capacity();values.push(DslValue::String(text));}
  let progress=RetainedCloneProgress{copied_items:demand.items,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()};Ok(((key_owned,DslValue::Array(values)),progress))
 })()))
}

#[allow(dead_code)]
pub(super) fn join(value:&DslValue,target:&mut Option<String>,admission:&mut OriginalConstructionAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"name.parts-cancelled").into())}
 let (required,fuel)=join_quote(value)?;if cx.should_yield()||cx.fuel_remaining()<fuel||!required.fits(cx.retained_grant()){return Ok(false)}
 let validation=fixed(VALIDATION_BYTES);if !fits(cx,validation){return Ok(false)}pay(cx,validation)?;
 let (borrowed,count,bytes)=inspect_parts(value)?;
 let demand=OriginalConstructionDemand{items:1,copy_bytes:bytes+size_of::<String>(),capacity_bytes:bytes,release_bytes:0,depth:1};
 admit_original_construction_settled(cx,admission,target,demand,1,|_,_|crate::details::costed((||{
  let mut output=String::new();output.try_reserve_exact(bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"name.parts-allocation"))?;
  for part in &borrowed[..count]{output.push_str(part);}
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:output.capacity(),..Default::default()};Ok((output,progress))
 })()))
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
 #[test]
 fn dynamic_quotes_include_validation_and_settlement(){
  let value="😀".repeat(255);let split=semio_plugin::action_staging::StagedTextParts::from_text(&value).unwrap();
  let carrier=DslValue::Array(split.as_slice().iter().map(|text|DslValue::String((*text).into())).collect());
  let (build,build_fuel)=build_quote(&value).unwrap();let (quoted,fuel)=original_construction_settled_quote::<(String,DslValue)>(build_demand(&value).unwrap(),1).unwrap();
  assert_eq!(build.copy_bytes,quoted.copy_bytes+VALIDATION_BYTES);assert_eq!(build.items,quoted.items+1);assert_eq!(build_fuel,fuel+1);assert_eq!(build.capacity_bytes,quoted.capacity_bytes);assert_eq!(build.depth,quoted.depth);
  let (join,join_fuel)=join_quote(&carrier).unwrap();let (quoted,fuel)=original_construction_settled_quote::<String>(join_demand(&carrier).unwrap(),1).unwrap();
  assert_eq!(join.copy_bytes,quoted.copy_bytes+VALIDATION_BYTES);assert_eq!(join.items,quoted.items+1);assert_eq!(join_fuel,fuel+1);assert_eq!(join.capacity_bytes,quoted.capacity_bytes);assert_eq!(join.depth,quoted.depth);
  assert!(build_quote(&"a".repeat(256)).is_err());
 }
 #[test]
 fn funded_name_part_build_matches_neutral_vectors(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-parts-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let value=format!("{}{}",row["prefix"].as_str().unwrap(),row["unit"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize));
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(928),semio_framework_job::Generation(1));let mut admission=OriginalConstructionAdmission::default();let mut result=None;
   if row["accepted"].as_bool().unwrap(){let (quote,fuel)=build_quote(&value).unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:quote.copy_bytes-1,..grant()};assert!(!caller.work_turn(denied,1_000_000,|cx|build(&value,&mut result,&mut admission,cx)).unwrap());assert!(!caller.work_turn(grant(),fuel-1,|cx|build(&value,&mut result,&mut admission,cx)).unwrap());assert!(result.is_none());assert!(admission.terminal_is_empty());}
   let mut complete=false;let mut rejected=false;for _ in 0..100_000{match caller.work_turn(grant(),1_000_000,|cx|build(&value,&mut result,&mut admission,cx)){Ok(true)=>{complete=true;break},Ok(false)=>{},Err(_)=>{rejected=true;break}}}
   assert_eq!(complete,row["accepted"].as_bool().unwrap(),"{}",row["id"]);assert_eq!(rejected,!row["accepted"].as_bool().unwrap());
   if complete{let (key,DslValue::Array(parts))=result.as_ref().unwrap()else{panic!("name parts")};assert_eq!(key,"nameParts");let lengths=parts.iter().map(|part|part.as_str().unwrap().len()).collect::<Vec<_>>();let expected=row["partBytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize).collect::<Vec<_>>();assert_eq!(lengths,expected);assert_eq!(parts.iter().map(|part|part.as_str().unwrap()).collect::<String>(),value);}
   caller.retire_owned(result,grant());caller.retire_owned(admission,grant());caller.finish();
  }
 }
 #[test]
 fn funded_name_part_join_matches_neutral_vectors(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("name-parts-cases.json")).unwrap();
  for row in fixture["cases"].as_array().unwrap(){
   let value=format!("{}{}",row["prefix"].as_str().unwrap(),row["unit"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize));
   let mut offset=0;let parts=row["partBytes"].as_array().unwrap().iter().map(|size|{let end=offset+size.as_u64().unwrap() as usize;let part=DslValue::String(value[offset..end].into());offset=end;part}).collect();let carrier=DslValue::Array(parts);
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(924),semio_framework_job::Generation(1));let mut admission=OriginalConstructionAdmission::default();let mut result=None;
   if row["accepted"].as_bool().unwrap(){let (quote,fuel)=join_quote(&carrier).unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:quote.copy_bytes-1,..grant()};assert!(!caller.work_turn(denied,1_000_000,|cx|join(&carrier,&mut result,&mut admission,cx)).unwrap());assert!(!caller.work_turn(grant(),fuel-1,|cx|join(&carrier,&mut result,&mut admission,cx)).unwrap());assert!(result.is_none());assert!(admission.terminal_is_empty());}
   let mut complete=false;let mut rejected=false;for _ in 0..100_000{match caller.work_turn(grant(),1_000_000,|cx|join(&carrier,&mut result,&mut admission,cx)){Ok(true)=>{complete=true;break},Ok(false)=>{},Err(_)=>{rejected=true;break}}}
   assert_eq!(complete,row["accepted"].as_bool().unwrap(),"{}",row["id"]);assert_eq!(rejected,!row["accepted"].as_bool().unwrap());
   if complete{assert_eq!(result.as_deref(),Some(value.as_str()));}
   caller.retire_owned(result,grant());caller.retire_owned(carrier,grant());caller.retire_owned(admission,grant());caller.finish();
  }
 }
 #[test]
 fn rejects_malformed_name_parts_without_allocating(){
  for carrier in [DslValue::Array(vec![]),DslValue::Array(vec![DslValue::String(String::new()),DslValue::String("x".into())]),DslValue::Array(vec![DslValue::Null]),DslValue::Array(vec![DslValue::String("x".repeat(513))])]{
   let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(925),semio_framework_job::Generation(1));let mut admission=OriginalConstructionAdmission::default();let mut result=None;
   assert!(caller.work_turn(grant(),1_000_000,|cx|join(&carrier,&mut result,&mut admission,cx)).is_err());assert!(result.is_none());
   caller.retire_owned(carrier,grant());caller.retire_owned(admission,grant());caller.finish();
  }
 }
}
