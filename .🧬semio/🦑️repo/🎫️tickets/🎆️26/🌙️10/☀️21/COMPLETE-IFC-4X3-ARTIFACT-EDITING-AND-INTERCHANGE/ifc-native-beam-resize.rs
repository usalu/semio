//! 📐 Cooperative, revision-fenced plan for an exclusively owned rectangular beam.
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcEntity,IfcSnapshot,IfcValue};
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::{IfcMutation,set_entity_arg::SetEntityArg};

const MAX_ENTITIES:usize=1_000_000;
const MAX_VALUES:usize=4_000_000;
const MAX_DEPTH:usize=64;
#[derive(Clone,Copy,Debug)]
pub struct ResizeRectangularBeam {pub entity_id:u64,pub expected_revision:[u8;32],pub instance_id:u32,pub length:f64,pub width:f64,pub height:f64}
#[derive(Clone,Copy,Debug)]
pub struct BeamResizeQuery {pub entity_id:u64,pub expected_revision:[u8;32],pub instance_id:u32}
#[derive(Clone,Copy,Debug)]
pub struct BeamResizeAdmission {pub length:f64,pub width:f64,pub height:f64,source:usize,query:BeamResizeQuery,body:u64,solid:u64,profile:u64,sorted:bool,source_len:usize}
#[derive(Clone,Copy,Debug)]
pub struct SortedRosterProof{source:usize,revision:[u8;32],instance:u32,len:usize}
impl SortedRosterProof{pub fn matches(&self,source:&IfcSnapshot,revision:[u8;32],instance:u32)->bool{self.source==source as *const _ as usize&&self.len==source.entities.len()&&self.revision==revision&&self.instance==instance}}
pub const ACTION:&str="resizeRectangularBeam";

pub struct BeamResizePlan {
 query:BeamResizeQuery,source:usize,phase:u8,cursor:usize,found:Option<usize>,wanted:u64,
 chain:[u64;5],current:[f64;3],counts:[u8;4],scan_row:usize,scan_group:usize,path:[usize;MAX_DEPTH],depth:usize,values:usize,previous:Option<u64>,sorted:bool,
}
semio_framework_value::artifact_retire_leaf!(ResizeRectangularBeam,BeamResizeQuery,BeamResizeAdmission,BeamResizePlan,SortedRosterProof);
impl BeamResizePlan {
 pub fn new(source:&IfcSnapshot,query:BeamResizeQuery)->Result<Self,&'static str>{
  if query.entity_id==0{return Err("beam.input")}
  if source.entities.len()>MAX_ENTITIES{return Err("beam.entity-limit")}
  if !matches!(source.header.file_schema.as_slice(),[IfcValue::Aggregate(v)] if matches!(v.as_slice(),[IfcValue::String(s)] if s=="IFC4X3_ADD2")){return Err("beam.schema")}
  Ok(Self{query,source:source as *const _ as usize,phase:0,cursor:0,found:None,wanted:query.entity_id,chain:[0;5],current:[0.0;3],counts:[0;4],scan_row:0,scan_group:0,path:[0;MAX_DEPTH],depth:0,values:0,previous:None,sorted:true})
 }
 pub fn step(&mut self,source:&IfcSnapshot,revision:[u8;32],instance:u32,cancelled:bool)->Result<Option<BeamResizeAdmission>,&'static str>{
  if cancelled{return Err("beam.cancelled")}
  if self.source!=source as *const _ as usize||revision!=self.query.expected_revision||instance!=self.query.instance_id{return Err("beam.stale")}
  if self.phase<5{return self.lookup(source)}
  if self.phase==5{if self.scan(source)?{self.phase=6}return Ok(None)}
  if self.phase!=6{return Err("beam.finished")}
  self.phase=7;
  Ok(Some(BeamResizeAdmission{length:self.current[0],width:self.current[1],height:self.current[2],source:self.source,query:self.query,body:self.chain[2],solid:self.chain[3],profile:self.chain[4],sorted:self.sorted,source_len:source.entities.len()}))
 }
 fn lookup(&mut self,source:&IfcSnapshot)->Result<Option<BeamResizeAdmission>,&'static str>{
  if let Some(row)=source.entities.get(self.cursor){if row.id==self.wanted{if self.found.replace(self.cursor).is_some(){return Err("beam.duplicate-id")}}self.cursor+=1;return Ok(None)}
  let row=&source.entities[self.found.ok_or("beam.missing")?];if !row.complex.is_empty(){return Err("beam.complex")}
  let next=match self.phase {
   0=>{exact(row,"IFCBEAM",9)?;reference(&row.args[6])?},
   1=>{exact(row,"IFCPRODUCTDEFINITIONSHAPE",3)?;single(&row.args[2])?},
   2=>{exact(row,"IFCSHAPEREPRESENTATION",4)?;if !matches!(&row.args[1],IfcValue::String(v) if v=="Body")||!matches!(&row.args[2],IfcValue::String(v) if v=="SweptSolid"){return Err("beam.body")}single(&row.args[3])?},
   3=>{exact(row,"IFCEXTRUDEDAREASOLID",4)?;self.current[0]=positive(&row.args[3])?;reference(&row.args[0])?},
   4=>{exact(row,"IFCRECTANGLEPROFILEDEF",5)?;if !matches!(&row.args[0],IfcValue::Enum(v) if v=="AREA"){return Err("beam.profile")}self.current[1]=positive(&row.args[3])?;self.current[2]=positive(&row.args[4])?;0},
   _=>return Err("beam.phase"),
  };
  self.chain[self.phase as usize]=row.id;self.phase+=1;self.wanted=next;self.cursor=0;self.found=None;Ok(None)
 }
 fn scan(&mut self,source:&IfcSnapshot)->Result<bool,&'static str>{
  let n=source.entities.len();
  let (owner,root)=if let Some(row)=source.entities.get(self.scan_row){
   if self.scan_group==0{if self.depth==0{if self.previous.is_some_and(|id|id>=row.id){self.sorted=false}self.previous=Some(row.id)}(row.id,Some(row.args.as_slice()))}else if let Some(part)=row.complex.get(self.scan_group-1){(row.id,Some(part.args.as_slice()))}else{self.scan_row+=1;self.scan_group=0;self.depth=0;return Ok(false)}
  }else{match self.scan_row-n{0=>(0,Some(source.header.file_description.as_slice())),1=>(0,Some(source.header.file_name.as_slice())),2=>(0,Some(source.header.file_schema.as_slice())),_=>{if self.counts!=[1;4]{return Err("beam.owner")}return Ok(true)}}};
  let root=root.ok_or("beam.scan")?;
  if self.depth==0{self.depth=1;self.path[0]=0;}
  let mut slice=root;
  for level in 0..self.depth-1{slice=children(slice.get(self.path[level]).ok_or("beam.walk")?).ok_or("beam.walk")?;}
  if self.path[self.depth-1]>=slice.len(){self.depth-=1;if self.depth==0{self.scan_group+=1;if self.scan_row>=n{self.scan_row+=1;self.scan_group=0;}}else{self.path[self.depth-1]+=1}return Ok(false)}
  let value=&slice[self.path[self.depth-1]];self.values+=1;if self.values>MAX_VALUES{return Err("beam.value-limit")}
  if let IfcValue::Reference(id)=value{for index in 0..4{if *id==self.chain[index+1]{if owner!=self.chain[index]||self.counts[index]!=0{return Err("beam.owner")}self.counts[index]=1;}}}
  if let Some(next)=children(value){if !next.is_empty(){if self.depth==MAX_DEPTH{return Err("beam.depth-limit")}self.path[self.depth]=0;self.depth+=1;return Ok(false)}}
  self.path[self.depth-1]+=1;Ok(false)
 }
}
impl BeamResizeAdmission {
 pub fn affine_ids(&self)->(u64,u64,u64){(self.body,self.solid,self.profile)}
 pub fn sorted_roster(&self)->Option<SortedRosterProof>{self.sorted.then_some(SortedRosterProof{source:self.source,revision:self.query.expected_revision,instance:self.query.instance_id,len:self.source_len})}
 pub fn mutations(&self,source:&IfcSnapshot,command:ResizeRectangularBeam,revision:[u8;32],instance:u32,cancelled:bool)->Result<[IfcMutation;3],&'static str>{
  if cancelled{return Err("beam.cancelled")}
  if self.source!=source as *const _ as usize||revision!=self.query.expected_revision||instance!=self.query.instance_id||command.entity_id!=self.query.entity_id||command.expected_revision!=revision||command.instance_id!=instance{return Err("beam.stale")}
  if [command.length,command.width,command.height].iter().any(|v|!v.is_finite()||*v<=0.0){return Err("beam.input")}
  let half_width=command.width*0.5;let half_height=command.height*0.5;let area=command.width*command.height;let volume=area*command.length;
  if [half_width,half_height,area,volume].iter().any(|v|!v.is_finite()||*v<=0.0){return Err("beam.local-extent")}
  let set=|id,index,value|IfcMutation::SetEntityArg(SetEntityArg{id,index,value:IfcValue::Real(value)});
  Ok([set(self.solid,3,command.length),set(self.profile,3,command.width),set(self.profile,4,command.height)])
 }
}
fn exact(row:&IfcEntity,name:&str,arity:usize)->Result<(),&'static str>{if row.name!=name||row.args.len()!=arity{Err("beam.shape")}else{Ok(())}}
fn reference(value:&IfcValue)->Result<u64,&'static str>{match value{IfcValue::Reference(id) if *id>0=>Ok(*id),_=>Err("beam.reference")}}
fn single(value:&IfcValue)->Result<u64,&'static str>{match value{IfcValue::Aggregate(values) if values.len()==1=>reference(&values[0]),_=>Err("beam.reference")}}
fn positive(value:&IfcValue)->Result<f64,&'static str>{match value{IfcValue::Real(v) if v.is_finite()&&*v>0.0=>Ok(*v),IfcValue::Integer(v) if *v>0&&*v<=9_007_199_254_740_992=>Ok(*v as f64),_=>Err("beam.dimension")}}
fn children(value:&IfcValue)->Option<&[IfcValue]>{match value{IfcValue::Aggregate(values)=>Some(values),IfcValue::TypedValue(typed)=>Some(&typed.items),_=>None}}

#[cfg(test)]
#[path="ifc-native-beam-resize-tests.rs"]
mod tests;
