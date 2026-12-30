//! 📦 Bounded candidate for one rectangular beam's source-unit affine bounds.
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcEntity,IfcSnapshot,IfcValue};
use super::beam_resize::SortedRosterProof;

const MAX_NODES:usize=256;
const MAX_DEPTH:usize=64;
type Point=[f64;3];
type Matrix=[[f64;4];4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AffineError{Unsupported,Limit,Duplicate,Missing,Invalid,NonFinite,Degenerate,Stale,Cancelled}
#[derive(Clone,Copy,Debug)]
pub struct AffineQuery{pub beam:u64,pub body:u64,pub solid:u64,pub profile:u64,pub revision:[u8;32],pub instance:u32,pub length:f64,pub width:f64,pub height:f64}
#[derive(Clone,Copy,Debug)]
pub struct AffineBounds{pub min:Point,pub max:Point,pub corners:[Point;8]}
pub struct AffineWork{query:AffineQuery,source:usize,source_len:usize,ids:[u64;MAX_NODES],rows:[usize;MAX_NODES],count:usize,node:usize,cursor:usize,found:Option<usize>,sorted:Option<SortedRosterProof>,low:usize,high:usize,phase:u8,visited:[u64;MAX_DEPTH],axes:[Matrix;MAX_DEPTH],depth:usize,context_id:u64,placement_id:Option<u64>,context:Matrix,product:Matrix,compose:usize}
semio_framework_value::artifact_retire_leaf!(AffineQuery,AffineBounds,AffineWork);

impl AffineWork{
 pub fn progress(&self)->(usize,usize,usize,usize){(self.node,self.count,self.cursor,self.source_len)}
 pub fn new(source:&IfcSnapshot,query:AffineQuery)->Result<Self,AffineError>{
  if [query.length,query.width,query.height].iter().any(|v|!v.is_finite()||*v<=0.){return Err(AffineError::Invalid)}
  let mut work=Self{query,source:source as *const _ as usize,source_len:source.entities.len(),ids:[0;MAX_NODES],rows:[0;MAX_NODES],count:0,node:0,cursor:0,found:None,sorted:None,low:0,high:source.entities.len(),phase:0,visited:[0;MAX_DEPTH],axes:[identity();MAX_DEPTH],depth:0,context_id:0,placement_id:None,context:identity(),product:identity(),compose:0};
  for id in [query.beam,query.body,query.solid,query.profile]{work.enqueue(id)?}Ok(work)
 }
 pub fn with_sorted(mut self,source:&IfcSnapshot,proof:Option<SortedRosterProof>)->Result<Self,AffineError>{if proof.is_some_and(|p|!p.matches(source,self.query.revision,self.query.instance)){return Err(AffineError::Stale)}self.sorted=proof;Ok(self)}
 pub fn step(&mut self,source:&IfcSnapshot,revision:[u8;32],instance:u32,cancelled:bool)->Result<Option<AffineBounds>,AffineError>{
  if cancelled{return Err(AffineError::Cancelled)}
  if self.source!=source as *const _ as usize||source.entities.len()!=self.source_len||revision!=self.query.revision||instance!=self.query.instance||self.sorted.is_some_and(|p|!p.matches(source,revision,instance)){return Err(AffineError::Stale)}
  match self.phase{
   0=>{self.scan(source)?;Ok(None)},
   1=>{self.context_step(source)?;Ok(None)},
   2=>{self.placement_step(source)?;Ok(None)},
   3=>{if self.compose>0{self.compose-=1;self.product=mul(self.product,self.axes[self.compose])?}else{self.phase=4}Ok(None)},
   4=>{self.phase=5;self.resolve(source).map(Some)},
   _=>Err(AffineError::Invalid),
  }
 }
 fn enqueue(&mut self,id:u64)->Result<(),AffineError>{if id==0{return Err(AffineError::Invalid)}if self.ids[..self.count].contains(&id){return Ok(())}if self.count==MAX_NODES{return Err(AffineError::Limit)}self.ids[self.count]=id;self.count+=1;Ok(())}
 fn scan(&mut self,source:&IfcSnapshot)->Result<(),AffineError>{
  if self.node==self.count{let beam=self.entity(source,self.query.beam,"IFCBEAM",9)?;let body=self.entity(source,self.query.body,"IFCSHAPEREPRESENTATION",4)?;self.placement_id=optional(&beam.args[5])?;self.context_id=reference(&body.args[0])?;self.phase=1;return Ok(())}
  if self.sorted.is_some()&&self.found.is_none(){if self.low>=self.high{return Err(AffineError::Missing)}let middle=self.low+(self.high-self.low)/2;let id=source.entities[middle].id;let wanted=self.ids[self.node];if id==wanted{self.found=Some(middle);self.cursor=self.source_len}else if id<wanted{self.low=middle+1}else{self.high=middle}return Ok(())}
  if self.sorted.is_none(){if let Some(row)=source.entities.get(self.cursor){if row.id==self.ids[self.node]&&self.found.replace(self.cursor).is_some(){return Err(AffineError::Duplicate)}self.cursor+=1;return Ok(())}}
  let index=self.found.take().ok_or(AffineError::Missing)?;self.rows[self.node]=index;let row=&source.entities[index];if !row.complex.is_empty(){return Err(AffineError::Unsupported)}
  let a=&row.args;let refs=match (row.name.as_str(),a.len()){
   ("IFCBEAM",9)=>[optional(&a[5])?,None,None],("IFCSHAPEREPRESENTATION",4)=>[Some(reference(&a[0])?),None,None],
   ("IFCEXTRUDEDAREASOLID",4)=>[optional(&a[1])?,Some(reference(&a[2])?),None],("IFCRECTANGLEPROFILEDEF",5)=>[optional(&a[2])?,None,None],
   ("IFCLOCALPLACEMENT",2)=>[optional(&a[0])?,Some(reference(&a[1])?),None],
   ("IFCGEOMETRICREPRESENTATIONCONTEXT",6)=>[Some(reference(&a[4])?),None,None],("IFCGEOMETRICREPRESENTATIONSUBCONTEXT",10)=>[Some(reference(&a[6])?),None,None],
   ("IFCAXIS2PLACEMENT3D",3)=>[Some(reference(&a[0])?),optional(&a[1])?,optional(&a[2])?],("IFCAXIS2PLACEMENT2D",2)=>[Some(reference(&a[0])?),optional(&a[1])?,None],
   ("IFCCARTESIANPOINT",1)|("IFCDIRECTION",1)=>[None,None,None],_=>return Err(AffineError::Unsupported),
  };for id in refs.into_iter().flatten(){self.enqueue(id)?}self.node+=1;self.cursor=0;self.low=0;self.high=self.source_len;Ok(())
 }
 fn entity<'a>(&self,source:&'a IfcSnapshot,id:u64,name:&str,arity:usize)->Result<&'a IfcEntity,AffineError>{
  let index=self.ids[..self.node].iter().position(|v|*v==id).ok_or(AffineError::Missing)?;let row=&source.entities[self.rows[index]];
  if !row.complex.is_empty()||row.name!=name||row.args.len()!=arity{return Err(AffineError::Unsupported)}Ok(row)
 }
 fn point(&self,source:&IfcSnapshot,id:u64,direction:bool,dimensions:usize)->Result<Point,AffineError>{
  let row=self.entity(source,id,if direction{"IFCDIRECTION"}else{"IFCCARTESIANPOINT"},1)?;
  let IfcValue::Aggregate(values)=&row.args[0]else{return Err(AffineError::Invalid)};if values.len()!=dimensions{return Err(AffineError::Invalid)}
  let mut point=[0.;3];for (i,value) in values.iter().enumerate(){point[i]=number(value)?}Ok(point)
 }
 fn axis(&self,source:&IfcSnapshot,id:u64,dimension:usize)->Result<Matrix,AffineError>{
  let row=self.entity(source,id,if dimension==2{"IFCAXIS2PLACEMENT2D"}else{"IFCAXIS2PLACEMENT3D"},if dimension==2{2}else{3})?;
  let origin=self.point(source,reference(&row.args[0])?,false,dimension)?;
  let a=optional(&row.args[1])?;
  let (x,y,z)=if dimension==2{
   let x=normalize(if let Some(id)=a{self.point(source,id,true,2)?}else{[1.,0.,0.]})?;(x,[-x[1],x[0],0.],[0.,0.,1.])
  }else{
   let b=optional(&row.args[2])?;if a.is_some()!=b.is_some(){return Err(AffineError::Invalid)}
   let z=normalize(if let Some(id)=a{self.point(source,id,true,3)?}else{[0.,0.,1.]})?;
   let hint=if let Some(id)=b{self.point(source,id,true,3)?}else if z[0].abs()<0.9{[1.,0.,0.]}else{[0.,1.,0.]};
   let x=normalize(sub(hint,scale(z,dot(hint,z))))?;(x,cross(z,x),z)
  };
  let result=[[x[0],y[0],z[0],origin[0]],[x[1],y[1],z[1],origin[1]],[x[2],y[2],z[2],origin[2]],[0.,0.,0.,1.]];finite_matrix(result)
 }
 fn visit(&mut self,id:u64)->Result<(),AffineError>{if self.depth==MAX_DEPTH{return Err(AffineError::Limit)}if self.visited[..self.depth].contains(&id){return Err(AffineError::Invalid)}self.visited[self.depth]=id;self.depth+=1;Ok(())}
 fn context_step(&mut self,source:&IfcSnapshot)->Result<(),AffineError>{
  let id=self.context_id;self.visit(id)?;let index=self.ids[..self.node].iter().position(|v|*v==id).ok_or(AffineError::Missing)?;let row=&source.entities[self.rows[index]];
  match row.name.as_str(){"IFCGEOMETRICREPRESENTATIONCONTEXT"=>{let row=self.entity(source,id,"IFCGEOMETRICREPRESENTATIONCONTEXT",6)?;self.context=self.axis(source,reference(&row.args[4])?,3)?;self.depth=0;self.phase=2;Ok(())},"IFCGEOMETRICREPRESENTATIONSUBCONTEXT"=>{let row=self.entity(source,id,"IFCGEOMETRICREPRESENTATIONSUBCONTEXT",10)?;self.context_id=reference(&row.args[6])?;Ok(())},_=>Err(AffineError::Unsupported)}
 }
 fn placement_step(&mut self,source:&IfcSnapshot)->Result<(),AffineError>{
  let Some(id)=self.placement_id else{self.phase=4;return Ok(())};self.visit(id)?;let row=self.entity(source,id,"IFCLOCALPLACEMENT",2)?;let axis=self.axis(source,reference(&row.args[1])?,3)?;let parent=optional(&row.args[0])?;self.axes[self.depth-1]=axis;
  if let Some(parent)=parent{self.placement_id=Some(parent)}else{self.product=axis;self.compose=self.depth-1;self.phase=3}Ok(())
 }
 fn resolve(&self,source:&IfcSnapshot)->Result<AffineBounds,AffineError>{
  let q=self.query;let body=self.entity(source,q.body,"IFCSHAPEREPRESENTATION",4)?;let solid=self.entity(source,q.solid,"IFCEXTRUDEDAREASOLID",4)?;let profile=self.entity(source,q.profile,"IFCRECTANGLEPROFILEDEF",5)?;
  if reference(&solid.args[0])?!=q.profile||!matches!(&profile.args[0],IfcValue::Enum(v) if v=="AREA")||!matches!(&body.args[1],IfcValue::String(v) if v=="Body")||!matches!(&body.args[2],IfcValue::String(v) if v=="SweptSolid")||!matches!(&body.args[3],IfcValue::Aggregate(v) if matches!(v.as_slice(),[IfcValue::Reference(id)] if *id==q.solid)){return Err(AffineError::Invalid)}
  let mut transform=mul(self.context,self.product)?;if let Some(id)=optional(&solid.args[1])?{transform=mul(transform,self.axis(source,id,3)?)?}
  let profile_axis=match optional(&profile.args[2])?{Some(id)=>self.axis(source,id,2)?,None=>identity()};
  let direction=normalize(self.point(source,reference(&solid.args[2])?,true,3)?)?;if direction[2].abs()<1e-12{return Err(AffineError::Invalid)}
  let (x,y)=(q.width*0.5,q.height*0.5);if x==0.||y==0.{return Err(AffineError::Degenerate)}
  let mut corners=[[0.;3];8];for i in 0..4{let local=[if (i^(i>>1))&1==0{-x}else{x},if i&2==0{-y}else{y},0.];let point=transform_point(profile_axis,local)?;corners[i]=transform_point(transform,point)?;corners[i+4]=transform_point(transform,add(point,scale(direction,q.length)))?;}
  for i in 0..8{for j in 0..i{if corners[i]==corners[j]{return Err(AffineError::Degenerate)}}}
  for (a,b,c) in [(0,1,2),(4,5,6),(0,1,4),(1,2,5),(2,3,6),(3,0,7)]{let u=sub(corners[b],corners[a]);let v=sub(corners[c],corners[a]);let n=cross(normalize(u)?,normalize(v)?);if n.iter().any(|v|!v.is_finite())||n.iter().all(|v|*v==0.){return Err(AffineError::Degenerate)}}
  let mut min=[f64::INFINITY;3];let mut max=[f64::NEG_INFINITY;3];for point in corners{for i in 0..3{min[i]=min[i].min(point[i]);max[i]=max[i].max(point[i]);if !(max[i]-min[i]).is_finite(){return Err(AffineError::NonFinite)}}}Ok(AffineBounds{min,max,corners})
 }
}
fn reference(v:&IfcValue)->Result<u64,AffineError>{match v{IfcValue::Reference(id) if *id>0=>Ok(*id),_=>Err(AffineError::Invalid)}}
fn optional(v:&IfcValue)->Result<Option<u64>,AffineError>{if matches!(v,IfcValue::Unset){Ok(None)}else{reference(v).map(Some)}}
fn number(v:&IfcValue)->Result<f64,AffineError>{let n=match v{IfcValue::Real(n)=>*n,IfcValue::Integer(n) if n.unsigned_abs()<=9_007_199_254_740_992=>*n as f64,_=>return Err(AffineError::Invalid)};if n.is_finite(){Ok(n)}else{Err(AffineError::NonFinite)}}
fn add(a:Point,b:Point)->Point{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn sub(a:Point,b:Point)->Point{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn scale(a:Point,s:f64)->Point{a.map(|v|v*s)}
fn dot(a:Point,b:Point)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:Point,b:Point)->Point{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn normalize(a:Point)->Result<Point,AffineError>{let largest=a.map(f64::abs).into_iter().fold(0.,f64::max);if !largest.is_finite()||largest==0.{return Err(AffineError::Degenerate)}let unit=a.map(|v|v/largest);let length=unit[0].hypot(unit[1]).hypot(unit[2]);Ok(unit.map(|v|v/length))}
fn identity()->Matrix{[[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]}
fn finite_matrix(m:Matrix)->Result<Matrix,AffineError>{if m.iter().flatten().all(|v|v.is_finite()){Ok(m)}else{Err(AffineError::NonFinite)}}
fn mul(a:Matrix,b:Matrix)->Result<Matrix,AffineError>{let mut out=[[0.;4];4];for i in 0..4{for j in 0..4{out[i][j]=(0..4).map(|k|a[i][k]*b[k][j]).sum();}}finite_matrix(out)}
fn transform_point(m:Matrix,p:Point)->Result<Point,AffineError>{let p=[m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2]+m[0][3],m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2]+m[1][3],m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]+m[2][3]];if p.iter().all(|v|v.is_finite()){Ok(p)}else{Err(AffineError::NonFinite)}}

#[cfg(test)]
#[path="ifc-native-beam-affine-tests.rs"]
mod tests;
