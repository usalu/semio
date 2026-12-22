//! 🔣 Retained validation and assembly of native intrinsic values.
use super::super::super::{index, invalid, RasterNativeItem, RasterNativeMember, RasterNativeValue};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_dsl_record::receiving::owned::allocate_empty_vec;
use semio_framework_value::{DslValue, Number};

const BIRTH_ITEM_COUNTS:u8=0;
const BIRTH_MEMBER_COUNTS:u8=1;
const INITIALIZE_COUNTS:u8=2;
const CHECK_ITEMS:u8=3;
const CHECK_MEMBERS:u8=4;
const BIRTH_ITEM_GROUPS:u8=5;
const BIRTH_MEMBER_GROUPS:u8=6;
const BIRTH_ITEM_GROUP:u8=7;
const BIRTH_MEMBER_GROUP:u8=8;
const GROUP_ITEMS:u8=9;
const GROUP_MEMBERS:u8=10;
const BIRTH_OUTPUT:u8=11;
const INITIALIZE_OUTPUT:u8=12;
const CONSTRUCT_VALUE:u8=13;
const ATTACH_CHILD:u8=14;
const PUBLISH_VALUE:u8=15;
const READY:u8=16;
const TAKEN:u8=17;

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct RasterPagedValues {
 rows: Vec<RasterNativeValue>, items: Vec<RasterNativeItem>, members: Vec<RasterNativeMember>,
 item_counts: Vec<usize>, member_counts: Vec<usize>, item_groups:Vec<Vec<RasterNativeItem>>, member_groups:Vec<Vec<RasterNativeMember>>, output:Vec<Option<DslValue>>, current:Option<DslValue>, phase: u8, cursor: usize, edge:usize,
}
impl RasterPagedValues {
 pub(super) fn new(rows:Vec<RasterNativeValue>,items:Vec<RasterNativeItem>,members:Vec<RasterNativeMember>)->Self { Self{rows,items,members,item_counts:Vec::new(),member_counts:Vec::new(),item_groups:Vec::new(),member_groups:Vec::new(),output:Vec::new(),current:None,phase:BIRTH_ITEM_COUNTS,cursor:0,edge:0} }
 pub(super) fn demand(&self,_body:usize)->Result<RetirementDemand,ValueError>{
  let size=match self.phase {
   BIRTH_ITEM_COUNTS|BIRTH_MEMBER_COUNTS=>self.rows.len().checked_mul(std::mem::size_of::<usize>()),
   BIRTH_ITEM_GROUPS=>self.rows.len().checked_mul(std::mem::size_of::<Vec<RasterNativeItem>>()),
   BIRTH_MEMBER_GROUPS=>self.rows.len().checked_mul(std::mem::size_of::<Vec<RasterNativeMember>>()),
   BIRTH_ITEM_GROUP if self.cursor<self.rows.len()=>self.item_counts[self.cursor].checked_mul(std::mem::size_of::<RasterNativeItem>()),
   BIRTH_MEMBER_GROUP if self.cursor<self.rows.len()=>self.member_counts[self.cursor].checked_mul(std::mem::size_of::<RasterNativeMember>()),
   BIRTH_OUTPUT=>self.rows.len().checked_mul(std::mem::size_of::<Option<DslValue>>()),
   CONSTRUCT_VALUE if self.cursor>0&&self.rows[self.cursor-1].kind=="array"=>self.item_groups[self.cursor-1].len().checked_mul(std::mem::size_of::<DslValue>()),
   CONSTRUCT_VALUE if self.cursor>0&&self.rows[self.cursor-1].kind=="object"=>self.member_groups[self.cursor-1].len().checked_mul(std::mem::size_of::<(String,DslValue)>()),
   _=>Some(0),
  };
  let capacity_bytes=size.ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"Raster intrinsic group capacity overflow"))?;
  let copy_bytes=match self.phase{BIRTH_ITEM_COUNTS|BIRTH_MEMBER_COUNTS=>std::mem::size_of::<Vec<usize>>(),INITIALIZE_COUNTS=>2*std::mem::size_of::<usize>(),BIRTH_ITEM_GROUPS|BIRTH_ITEM_GROUP=>std::mem::size_of::<Vec<RasterNativeItem>>(),BIRTH_MEMBER_GROUPS|BIRTH_MEMBER_GROUP=>std::mem::size_of::<Vec<RasterNativeMember>>(),GROUP_ITEMS=>2*std::mem::size_of::<RasterNativeItem>(),GROUP_MEMBERS=>2*std::mem::size_of::<RasterNativeMember>(),BIRTH_OUTPUT=>std::mem::size_of::<Vec<Option<DslValue>>>(),INITIALIZE_OUTPUT|CONSTRUCT_VALUE|ATTACH_CHILD|PUBLISH_VALUE=>4*std::mem::size_of::<DslValue>(),_=>std::mem::size_of::<usize>()};
  Ok(RetirementDemand{copy_bytes,capacity_bytes,depth:1,..Default::default()})
 }
 pub(super) fn select_work(&self,available:u64)->Result<u64,ValueError>{Ok(u64::from(available>0))}
 pub(super) fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let demand=self.demand(effect.grant().maximum_copy_bytes)?;if !effect.funds(demand,1)?{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Raster intrinsic work refused"))}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
  let result=(||->Result<(),ValueError>{match self.phase{
   BIRTH_ITEM_COUNTS|BIRTH_MEMBER_COUNTS=>{let output=allocate_empty_vec::<usize>(self.rows.len(),effect.actual())?;progress.retained_capacity_bytes=output.capacity()*std::mem::size_of::<usize>();if self.phase==BIRTH_ITEM_COUNTS{self.item_counts=output}else{self.member_counts=output}self.phase=if self.phase==BIRTH_ITEM_COUNTS{BIRTH_MEMBER_COUNTS}else{INITIALIZE_COUNTS};}
   INITIALIZE_COUNTS if self.cursor<self.rows.len()=>{self.item_counts.push(0);self.member_counts.push(0);self.cursor+=1;}
   INITIALIZE_COUNTS=>{self.cursor=0;self.phase=CHECK_ITEMS;}
   CHECK_ITEMS if self.cursor<self.items.len()=>{let row=&self.items[self.cursor];let parent=index(row.array,self.rows.len())?;let child=index(row.value,self.rows.len())?;if child<=parent||self.rows[parent].kind!="array"{return Err(invalid("Raster native array ownership"))}if usize::try_from(row.ordinal).map_err(|_|invalid("Raster native ordinal exceeds the platform word"))?!=self.item_counts[parent]{return Err(invalid("Raster native array order"))}self.item_counts[parent]=self.item_counts[parent].checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"Raster item count overflow"))?;self.cursor+=1;}
   CHECK_ITEMS=>{self.cursor=0;self.phase=CHECK_MEMBERS;}
   CHECK_MEMBERS if self.cursor<self.members.len()=>{let row=&self.members[self.cursor];let parent=index(row.object,self.rows.len())?;let child=index(row.value,self.rows.len())?;if child<=parent||self.rows[parent].kind!="object"{return Err(invalid("Raster native object ownership"))}if usize::try_from(row.ordinal).map_err(|_|invalid("Raster native ordinal exceeds the platform word"))?!=self.member_counts[parent]{return Err(invalid("Raster native object order"))}self.member_counts[parent]=self.member_counts[parent].checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"Raster member count overflow"))?;self.cursor+=1;}
   CHECK_MEMBERS=>{self.cursor=0;self.phase=BIRTH_ITEM_GROUPS;}
   BIRTH_ITEM_GROUPS=>{let v=allocate_empty_vec::<Vec<RasterNativeItem>>(self.rows.len(),effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<Vec<RasterNativeItem>>();self.item_groups=v;self.phase=BIRTH_MEMBER_GROUPS;}
   BIRTH_MEMBER_GROUPS=>{let v=allocate_empty_vec::<Vec<RasterNativeMember>>(self.rows.len(),effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<Vec<RasterNativeMember>>();self.member_groups=v;self.phase=BIRTH_ITEM_GROUP;}
   BIRTH_ITEM_GROUP if self.cursor<self.rows.len()=>{let v=allocate_empty_vec::<RasterNativeItem>(self.item_counts[self.cursor],effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<RasterNativeItem>();self.item_groups.push(v);self.cursor+=1;}
   BIRTH_ITEM_GROUP=>{self.cursor=0;self.phase=BIRTH_MEMBER_GROUP;}
   BIRTH_MEMBER_GROUP if self.cursor<self.rows.len()=>{let v=allocate_empty_vec::<RasterNativeMember>(self.member_counts[self.cursor],effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<RasterNativeMember>();self.member_groups.push(v);self.cursor+=1;}
   BIRTH_MEMBER_GROUP=>{self.cursor=0;self.phase=GROUP_ITEMS;}
   GROUP_ITEMS if self.cursor<self.items.len()=>{let parent=index(self.items[self.cursor].array,self.rows.len())?;let row=std::mem::replace(&mut self.items[self.cursor],RasterNativeItem{array:0,ordinal:0,value:0});self.item_groups[parent].push(row);self.cursor+=1;}
   GROUP_ITEMS=>{self.cursor=0;self.phase=GROUP_MEMBERS;}
   GROUP_MEMBERS if self.cursor<self.members.len()=>{let parent=index(self.members[self.cursor].object,self.rows.len())?;let row=std::mem::replace(&mut self.members[self.cursor],RasterNativeMember{object:0,ordinal:0,key:String::new(),value:0});self.member_groups[parent].push(row);self.cursor+=1;}
   GROUP_MEMBERS=>{self.cursor=0;self.phase=BIRTH_OUTPUT;}
   BIRTH_OUTPUT=>{let v=allocate_empty_vec::<Option<DslValue>>(self.rows.len(),effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<Option<DslValue>>();self.output=v;self.phase=INITIALIZE_OUTPUT;}
   INITIALIZE_OUTPUT if self.cursor<self.rows.len()=>{self.output.push(None);self.cursor+=1;}
   INITIALIZE_OUTPUT=>{self.cursor=self.rows.len();self.phase=CONSTRUCT_VALUE;}
   CONSTRUCT_VALUE if self.cursor==0=>{self.phase=READY;}
   CONSTRUCT_VALUE=>{
    let i=self.cursor-1;let row=&mut self.rows[i];
    let present=usize::from(row.boolean.is_some())+usize::from(row.signed.is_some())+usize::from(row.unsigned.is_some())+usize::from(row.float.is_some())+usize::from(row.text.is_some())+usize::from(row.bytes.is_some());
    let composite=matches!(row.kind.as_str(),"null"|"array"|"object");if present!=usize::from(!composite){return Err(invalid("Raster intrinsic variant fields"))}
    self.current=Some(match row.kind.as_str(){
     "null"=>DslValue::Null,"boolean"=>DslValue::Bool(row.boolean.ok_or_else(||invalid("Raster boolean body"))?),
     "signed"=>DslValue::Number(Number::Int(row.signed.ok_or_else(||invalid("Raster signed body"))?)),
     "unsigned"=>DslValue::Number(Number::UInt(row.unsigned.ok_or_else(||invalid("Raster unsigned body"))?)),
     "float"=>DslValue::Number(Number::Float(row.float.ok_or_else(||invalid("Raster float body"))?)),
     "text"=>DslValue::String(row.text.take().ok_or_else(||invalid("Raster text body"))?),
     "bytes"=>DslValue::Bytes(row.bytes.take().ok_or_else(||invalid("Raster bytes body"))?),
     "array"=>{let v=allocate_empty_vec::<DslValue>(self.item_groups[i].len(),effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<DslValue>();DslValue::Array(v)},
     "object"=>{let v=allocate_empty_vec::<(String,DslValue)>(self.member_groups[i].len(),effect.actual())?;progress.retained_capacity_bytes=v.capacity()*std::mem::size_of::<(String,DslValue)>();DslValue::Object(v)},
     _=>return Err(invalid("Raster intrinsic variant")),
    });self.edge=0;self.phase=ATTACH_CHILD;
   }
   ATTACH_CHILD=>{let i=self.cursor-1;match self.current.as_mut().ok_or_else(||invalid("Raster intrinsic current"))?{
    DslValue::Array(v) if self.edge<self.item_groups[i].len()=>{let child=index(self.item_groups[i][self.edge].value,self.rows.len())?;let value=self.output[child].take().ok_or_else(||invalid("Raster duplicate array child"))?;v.push(value);self.edge+=1;}
    DslValue::Object(v) if self.edge<self.member_groups[i].len()=>{let row=&mut self.member_groups[i][self.edge];let child=index(row.value,self.rows.len())?;let value=self.output[child].take().ok_or_else(||invalid("Raster duplicate object child"))?;v.push((std::mem::take(&mut row.key),value));self.edge+=1;}
    _=>self.phase=PUBLISH_VALUE,
   }}
   PUBLISH_VALUE=>{self.cursor-=1;self.output[self.cursor]=self.current.take();self.phase=CONSTRUCT_VALUE;}
   _=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Raster intrinsic assembly not complete")),
  }Ok(())})();result.map_err(|error|error.with_retained_progress(progress))?;Ok(progress)
 }
 pub(super) fn is_ready(&self)->bool{self.phase==READY}
 pub(super) fn take_ready(&mut self)->Option<Vec<Option<DslValue>>>{if self.is_ready(){self.phase=TAKEN;Some(std::mem::take(&mut self.output))}else{None}}
}

#[cfg(test)]
mod tests {
 use super::*;
 fn row(kind:&str)->RasterNativeValue{RasterNativeValue{kind:kind.into(),boolean:None,signed:None,unsigned:None,float:None,text:None,bytes:None}}
 fn grant()->semio_framework_value::RetainedCloneGrant{semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
 fn turn<T>(credit:semio_framework_value::RetainedCloneGrant, f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(64,u64::MAX,semio_framework_job::default_now_us,credit).unwrap();turn.with_effect(f).unwrap().expect("funded intrinsic test turn").0}
 fn advance(owner:&mut RasterPagedValues)->Result<(),ValueError>{for _ in 0..256{if owner.is_ready(){return Ok(())}turn(grant(),|effect|owner.step(effect))?;}Err(ValueError::invariant("intrinsic test did not complete"))}
 #[test]
 fn array_agrees_with_json_oracle(){
  let mut boolean=row("boolean");boolean.boolean=Some(true);let mut text=row("text");text.text=Some("ok".into());
  let mut owner=RasterPagedValues::new(vec![row("array"),boolean,text],vec![RasterNativeItem{array:1,ordinal:0,value:2},RasterNativeItem{array:1,ordinal:1,value:3}],vec![]);
  advance(&mut owner).unwrap();let mut result=owner.take_ready().unwrap();let DslValue::Array(values)=result[0].take().unwrap() else {panic!("array")};
  let actual=serde_json::Value::Array(values.into_iter().map(|value|match value{DslValue::Bool(v)=>serde_json::Value::Bool(v),DslValue::String(v)=>serde_json::Value::String(v),_=>panic!("unexpected value")}).collect());
  let expected:serde_json::Value=serde_json::from_str(r#"[true,"ok"]"#).unwrap();assert_eq!(actual,expected);assert!(result.into_iter().all(|v|v.is_none()));
 }
 #[test]
 fn rejects_out_of_order_edges(){
  let mut owner=RasterPagedValues::new(vec![row("array"),row("null")],vec![RasterNativeItem{array:1,ordinal:1,value:2}],vec![]);
  assert!(advance(&mut owner).is_err());
 }
 #[test]
 fn rejects_multiply_owned_child(){
  let mut owner=RasterPagedValues::new(vec![row("array"),row("null")],vec![RasterNativeItem{array:1,ordinal:0,value:2},RasterNativeItem{array:1,ordinal:1,value:2}],vec![]);
  assert!(advance(&mut owner).is_err());
 }
 #[test]
 fn object_member_agrees_with_json_oracle(){
  let mut value=row("unsigned");value.unsigned=Some(7);
  let mut owner=RasterPagedValues::new(vec![row("object"),value],vec![],vec![RasterNativeMember{object:1,ordinal:0,key:"a".into(),value:2}]);
  advance(&mut owner).unwrap();let mut result=owner.take_ready().unwrap();let DslValue::Object(members)=result[0].take().unwrap() else {panic!("object")};
  let actual=serde_json::Value::Object(members.into_iter().map(|(key,value)|(key,match value{DslValue::Number(Number::UInt(v))=>serde_json::json!(v),_=>panic!("unexpected value")})).collect());
  let expected:serde_json::Value=serde_json::from_str(r#"{"a":7}"#).unwrap();assert_eq!(actual,expected);
 }
 #[test]
 fn denied_capacity_does_not_advance(){
  let mut owner=RasterPagedValues::new(vec![row("null")],vec![],vec![]);let mut credit=grant();credit.maximum_capacity_bytes=0;
  let progress=turn(credit,|effect|owner.step(effect)).unwrap();assert_eq!(progress,RetainedCloneProgress::default());assert_eq!(owner.phase,BIRTH_ITEM_COUNTS);
 }
}
