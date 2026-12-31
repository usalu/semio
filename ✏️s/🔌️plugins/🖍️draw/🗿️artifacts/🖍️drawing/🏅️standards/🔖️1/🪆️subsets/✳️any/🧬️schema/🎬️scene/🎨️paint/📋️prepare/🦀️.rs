//! 🎬️ Owned vector plans and indexed painted caches publish as one completed scene.
use super::{PaintedPathPrepareJob,PaintedPathPreparation,PaintedPathRegions,PaintedRegionLimits,PaintedPreparationRetirement};
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene,SceneUnit,DocumentScenePlan,DocumentSceneNode,DocumentSceneContent,DocumentSceneError};
use crate::picking::PaintedPathStroke;
use semio_s_artifact_draw_drawing_scene::preparation::id_order::IdOrder;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_job::StepContext;

type Point=[f64;2];type Bounds=[f64;4];
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PaintedSceneLimits{pub max_nodes:usize,pub max_segments:usize,pub max_points:usize,pub max_contours:usize,pub max_work:u64}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct PreparedSceneCounts{pub nodes:usize,pub segments:usize,pub points:usize,pub contours:usize}
#[derive(Debug,PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub enum PreparedPaint{Empty,Path(PaintedPathRegions),Image([Point;4])}
#[derive(Debug,PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PreparedGeometry{pub geometry_bounds:Option<Bounds>,pub bounds:Option<Bounds>,pub paint:PreparedPaint}
#[derive(Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PreparedScene{pub plan:DocumentScenePlan,pub geometry:Vec<PreparedGeometry>,pub flatness:f64,pub counts:PreparedSceneCounts}
#[derive(Clone,Copy,Debug)]
pub struct ScenePaintProgress{pub phase:&'static str,pub work:u64,pub nodes:usize,pub segments:usize,pub points:usize,pub contours:usize,pub done:bool}
fn valid(v:f64)->bool{v.is_finite()&&v.abs()<=1e9}
fn union(a:Option<Bounds>,b:Bounds)->Bounds{a.map_or(b,|a|[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])])}
fn rectangle(x:f64,y:f64,w:f64,h:f64,m:[f64;6])->Result<PreparedGeometry,DocumentSceneError>{let mut corners=[[x,y],[x+w,y],[x+w,y+h],[x,y+h]];let mut bounds=None;for p in &mut corners{*p=[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]];if !p.iter().copied().all(valid){return Err(DocumentSceneError::literal("Painted scene coordinate limit exceeded"));}bounds=Some(union(bounds,[p[0],p[1],p[0],p[1]]));}Ok(PreparedGeometry{geometry_bounds:bounds,bounds,paint:PreparedPaint::Image(corners)})}
type Bits=[u64;16];
#[derive(Clone,Copy,Debug,PartialEq)]
struct ReuseBits(Bits);
semio_framework_value::artifact_retire_leaf!(ReuseBits);
const REUSE_BITS:usize=1024;
fn bit(set:&Bits,at:usize)->bool{at<REUSE_BITS&&set[at/64]>>(at%64)&1==1}
fn claim(set:&mut Bits,at:usize){if at<REUSE_BITS{set[at/64]|=1<<(at%64);}}
/// 🔑️ The painted geometry of a visible path node is a pure function of exactly these plan fields; ids, colors, opacity and blend never reach it.
fn same_paint(a:&DocumentSceneNode,b:&DocumentSceneNode)->bool{
 a.visible&&b.visible&&a.transform.iter().zip(&b.transform).all(|(x,y)|x.to_bits()==y.to_bits())&&match(&a.content,&b.content){
  (DocumentSceneContent::Path{segments:s,fill_rule:r,fill:f,stroke:t},DocumentSceneContent::Path{segments:s2,fill_rule:r2,fill:f2,stroke:t2})|(DocumentSceneContent::Glyphs{segments:s,fill_rule:r,fill:f,stroke:t,..},DocumentSceneContent::Glyphs{segments:s2,fill_rule:r2,fill:f2,stroke:t2,..})=>s==s2&&r==r2&&f.is_some()==f2.is_some()&&t.as_ref().map(|t|(t.width.to_bits(),&t.cap,&t.join,&t.dash,t.miter_limit.map(f64::to_bits),t.dash_offset.map(f64::to_bits)))==t2.as_ref().map(|t|(t.width.to_bits(),&t.cap,&t.join,&t.dash,t.miter_limit.map(f64::to_bits),t.dash_offset.map(f64::to_bits))),
  _=>false}
}
/// 🔎️ The first unclaimed source node of equal id and equal paint key whose geometry is a painted path; the same call decides at paint time and at adoption.
fn reuse_lookup(plan:&DocumentScenePlan,at:usize,flatness:f64,source:&PreparedScene,taken:&Bits,order:&mut IdOrder)->Option<usize>{
 let node=plan.nodes.get(at)?;
 if source.flatness.to_bits()!=flatness.to_bits()||source.geometry.len()!=source.plan.nodes.len(){return None}
 let fits=|j:usize|j<REUSE_BITS&&!bit(taken,j)&&source.plan.nodes.get(j).is_some_and(|old|old.id==node.id&&same_paint(node,old))&&matches!(source.geometry.get(j),Some(PreparedGeometry{paint:PreparedPaint::Path(_),..}));
 if fits(at){return Some(at)}
 let count=source.plan.nodes.len().min(REUSE_BITS);let id=|j:usize|source.plan.nodes[j].id.as_str();
 if order.len()!=count{order.fill(count,id);}
 order.matching(&node.id,id).find(|j|fits(*j))
}
/// 🩺️ Objects whose geometry was refused since the program started; each is named on standard error.
pub static REFUSED_GEOMETRIES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
fn placeholder(old:&PreparedGeometry)->Option<PreparedGeometry>{let PreparedPaint::Path(r)=&old.paint else{return None};Some(PreparedGeometry{geometry_bounds:old.geometry_bounds,bounds:old.bounds,paint:PreparedPaint::Path(PaintedPathRegions{flatness:r.flatness,fill_rule:r.fill_rule.clone(),fill:Vec::new(),stroke:Vec::new(),bounds:r.bounds,points:r.points,contours:r.contours,lines:Vec::new(),closed:Vec::new(),half:r.half,miter_limit:r.miter_limit,cap:r.cap,join:r.join,matrix:r.matrix})})}
fn same_counts(a:&PreparedGeometry,b:&PreparedGeometry)->bool{matches!((&a.paint,&b.paint),(PreparedPaint::Path(x),PreparedPaint::Path(y)) if x.points==y.points&&x.contours==y.contours)}
/// 🔑️ Geometry is a pure function of exactly these plan fields, so equal fields keep the painted regions valid.
fn same_geometry(a:&DocumentSceneNode,b:&DocumentSceneNode)->bool{
 a.visible==b.visible&&(!a.visible||match(&a.content,&b.content){
  (DocumentSceneContent::Path{..},DocumentSceneContent::Path{..})|(DocumentSceneContent::Glyphs{..},DocumentSceneContent::Glyphs{..})=>same_paint(a,b),
  (DocumentSceneContent::Image{width,height,..},DocumentSceneContent::Image{width:other_width,height:other_height,..})=>width==other_width&&height==other_height&&a.transform.iter().zip(&b.transform).all(|(x,y)|x.to_bits()==y.to_bits()),
  (DocumentSceneContent::Group{..},DocumentSceneContent::Group{..})=>true,
  _=>false})
}
impl PreparedScene{
 /// 🫥️ Whether a drawn object has no hit area because the hit cache was full: it is painted and kept, but a click passes it.
 pub fn unpicked(&self)->bool{self.plan.nodes.iter().zip(&self.geometry).any(|(node,geometry)|node.visible&&matches!(node.content,DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..})&&matches!(geometry.paint,PreparedPaint::Empty))}
 /// 🩹️ Moves freshly prepared nodes into the places of the given roots of this complete scene, in place and without allocating the scene again: `plan` holds the nodes of exactly those roots in ascending order, `geometry` their repainted regions or `None` when every node keeps its painted geometry. Everything is validated first and nothing changes when a root run differs in length, a kept geometry would no longer match, or the totals would exceed `limits`. The replaced nodes and regions stay behind in `plan` and `geometry` for funded retirement.
 pub fn patch_roots(&mut self,roots:&[usize],plan:&mut DocumentScenePlan,mut geometry:Option<&mut Vec<PreparedGeometry>>,limits:&PaintedSceneLimits)->bool{
  let count=self.plan.nodes.len();
  if self.geometry.len()!=count||geometry.as_ref().is_some_and(|geometry|geometry.len()!=plan.nodes.len()){return false}
  let first=|node:&DocumentSceneNode|node.source_path.first().map_or(usize::MAX,|root|usize::from(*root));
  let mut runs=Vec::with_capacity(roots.len());let mut at=0;
  for&root in roots{while at<count&&first(&self.plan.nodes[at])<root{at+=1;}let start=at;while at<count&&first(&self.plan.nodes[at])==root{at+=1;}runs.push((start,at-start));}
  let mut next=0;
  for(&root,&(start,length))in roots.iter().zip(&runs){
   let Some(fresh)=plan.nodes.get(next..next+length)else{return false};
   if length==0||fresh.iter().any(|node|first(node)!=root)||geometry.is_none()&&!fresh.iter().zip(&self.plan.nodes[start..start+length]).all(|(new,old)|same_geometry(old,new)){return false}
   next+=length;
  }
  if next!=plan.nodes.len(){return false}
  let tally=|nodes:&[DocumentSceneNode]|nodes.iter().map(|node|match &node.content{DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=>segments.len(),_=>0}).sum::<usize>();
  let spots=|regions:&[PreparedGeometry]|regions.iter().fold((0usize,0usize),|(points,contours),item|match &item.paint{PreparedPaint::Empty=>(points,contours),PreparedPaint::Path(path)=>(points+path.points,contours+path.contours),PreparedPaint::Image(_)=>(points+4,contours+1)});
  let(mut old_segments,mut old_points,mut old_contours)=(0usize,0usize,0usize);
  for&(start,length)in &runs{old_segments+=tally(&self.plan.nodes[start..start+length]);let(points,contours)=spots(&self.geometry[start..start+length]);old_points+=points;old_contours+=contours;}
  let segments=self.counts.segments.saturating_sub(old_segments)+tally(&plan.nodes);
  let(points,contours)=match geometry.as_deref(){Some(regions)=>{let(points,contours)=spots(regions);(self.counts.points.saturating_sub(old_points)+points,self.counts.contours.saturating_sub(old_contours)+contours)},None=>(self.counts.points,self.counts.contours)};
  if segments>limits.max_segments||points>limits.max_points||contours>limits.max_contours{return false}
  let mut next=0;
  for&(start,length)in &runs{
   for offset in 0..length{std::mem::swap(&mut self.plan.nodes[start+offset],&mut plan.nodes[next+offset]);}
   if let Some(regions)=geometry.as_deref_mut(){for offset in 0..length{std::mem::swap(&mut self.geometry[start+offset],&mut regions[next+offset]);}}
   next+=length;
  }
  self.counts.segments=segments;self.counts.points=points;self.counts.contours=contours;true
 }
}
semio_framework_2d::physical_work_retirement!(PreparedSceneCloseJob,PreparedScene);
/// 🧱️ Constructor adoption preserves every actual owner until funded publication or controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct ScenePaintJob{
 pub plan:Option<DocumentScenePlan>,pub outline:bool,limits:PaintedSceneLimits,flatness:f64,geometry:Vec<PreparedGeometry>,counts:PreparedSceneCounts,pub phase:&'static str,work:u64,validated:bool,index:usize,segment:usize,pen:Point,origin:Point,bounds:Option<Bounds>,
 reused:ReuseBits,taken:ReuseBits,order:IdOrder,no_reuse:bool,redo_scene:Option<PreparedSceneCloseJob>,retired_scenes:Vec<PreparedSceneCloseJob>,pub path:Option<PaintedPathPrepareJob>,retired_paths:Vec<PaintedPreparationRetirement>,path_retirement:Option<PaintedPreparationRetirement>,pending:Option<PreparedGeometry>,output:Option<PreparedScene>,dash:Vec<f64>,dash_at:usize,cancelled:bool,failure:Option<DocumentSceneError>,demand:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,step_semantic_work:u64,
}
impl ScenePaintJob{
 pub fn new(plan:DocumentScenePlan,flatness:f64,limits:PaintedSceneLimits)->Self{Self{plan:Some(plan),outline:false,limits,flatness,reused:ReuseBits([0;16]),taken:ReuseBits([0;16]),order:IdOrder::EMPTY,no_reuse:false,redo_scene:None,retired_scenes:Vec::new(),geometry:Vec::new(),counts:Default::default(),phase:"nodes",work:0,validated:false,index:0,segment:0,pen:[0.;2],origin:[0.;2],bounds:None,path:None,retired_paths:Vec::new(),path_retirement:None,pending:None,output:None,dash:Vec::new(),dash_at:0,cancelled:false,failure:None,demand:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,step_semantic_work:0}}
 fn validate(&mut self)->Result<(),DocumentSceneError>{let l=&self.limits;if !self.flatness.is_finite()||!(1e-6..=16.).contains(&self.flatness)||l.max_nodes==0||l.max_nodes>1024||l.max_segments==0||l.max_segments>65536||l.max_points==0||l.max_points>262144||l.max_contours==0||l.max_contours>65536||l.max_work==0||l.max_work>1000000000{return Err(DocumentSceneError::literal("Invalid painted scene contract"));}if self.plan.as_ref().ok_or_else(DocumentSceneError::held)?.nodes.len()>l.max_nodes{return Err(DocumentSceneError::literal("Painted scene node limit exceeded"));}self.validated=true;Ok(())}
 fn admit(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(),DocumentSceneError>{
  let reused=bit(&self.reused.0,self.index);let g=self.pending.as_mut().ok_or_else(DocumentSceneError::held)?;let(mut points,mut contours)=match &g.paint{PreparedPaint::Empty=>(0,0),PreparedPaint::Path(r)=>(r.points,r.contours),_=>(4,1)};if !reused&&(self.counts.points+points>self.limits.max_points||self.counts.contours+contours>self.limits.max_contours){g.paint=PreparedPaint::Empty;(points,contours)=(0,0);}
  let needed=self.geometry.len()+1;let target=if self.geometry.capacity()>=needed{needed}else{needed.max(self.geometry.capacity().saturating_mul(2).min(self.limits.max_nodes))};if !work.reserve_vec(&mut self.geometry,target,effect.actual()).map_err(DocumentSceneError::literal)?||!work.vec_slot(&mut self.geometry).map_err(DocumentSceneError::literal)?{return Ok(());}
  work.vec_push(&mut self.geometry,self.pending.take().ok_or_else(DocumentSceneError::held)?).map_err(|(message,value)|{self.pending=Some(value);DocumentSceneError::literal(message)})?;self.counts.points+=points;self.counts.contours+=contours;self.counts.nodes+=1;self.index+=1;self.phase="nodes";self.step_semantic_work=1;Ok(())
 }
 fn step(&mut self,source:Option<&PreparedScene>,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(),DocumentSceneError>{
  if self.path_retirement.is_some(){let needed=self.retired_paths.len()+1;let target=if self.retired_paths.capacity()>=needed{needed}else{needed.max(self.retired_paths.capacity().saturating_mul(2).min(self.limits.max_nodes))};if !work.reserve_vec(&mut self.retired_paths,target,effect.actual()).map_err(DocumentSceneError::literal)?||!work.vec_slot(&mut self.retired_paths).map_err(DocumentSceneError::literal)?{return Ok(());}work.vec_push(&mut self.retired_paths,self.path_retirement.take().ok_or_else(DocumentSceneError::held)?).map_err(|(message,value)|{self.path_retirement=Some(value);DocumentSceneError::literal(message)})?;return Ok(());}
  if self.redo_scene.is_some(){let needed=self.retired_scenes.len()+1;let target=if self.retired_scenes.capacity()>=needed{needed}else{needed.max(self.retired_scenes.capacity().saturating_mul(2).min(self.limits.max_nodes))};if !work.reserve_vec(&mut self.retired_scenes,target,effect.actual()).map_err(DocumentSceneError::literal)?||!work.vec_slot(&mut self.retired_scenes).map_err(DocumentSceneError::literal)?{return Ok(());}work.vec_push(&mut self.retired_scenes,self.redo_scene.take().ok_or_else(DocumentSceneError::held)?).map_err(|(message,value)|{self.redo_scene=Some(value);DocumentSceneError::literal(message)})?;return Ok(());}
  if !self.validated{self.step_semantic_work=1;return self.validate();}
  let node=self.plan.as_ref().ok_or_else(DocumentSceneError::held)?.nodes.get(self.index);match self.phase{
   "nodes"=>{
    let Some(node)=node else{if !work.copy_bytes(0){return Ok(());}self.output=Some(PreparedScene{plan:self.plan.take().ok_or_else(DocumentSceneError::held)?,geometry:std::mem::take(&mut self.geometry),flatness:self.flatness,counts:self.counts});self.phase="complete";return Ok(());};
    if !node.transform.into_iter().all(valid){return Err(DocumentSceneError::literal("Painted scene transform limit exceeded"));}
    if matches!(node.content,DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..}){return Err(DocumentSceneError::literal("Unresolved algorithm in painted scene"));}
    let reuse=match(source,self.plan.as_ref()){(Some(source),Some(plan))=>reuse_lookup(plan,self.index,self.flatness,source,&self.taken.0,&mut self.order).map(|from|(source,from)),_=>None};
    if (reuse.is_some()||!node.visible||matches!(node.content,DocumentSceneContent::Group{..}|DocumentSceneContent::Image{..}))&&!work.copy_bytes(std::mem::size_of::<PreparedGeometry>()){return Ok(());}
    if let DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=&node.content{if self.counts.segments+segments.len()>self.limits.max_segments{return Err(DocumentSceneError::literal("Painted scene segment limit exceeded"));}self.counts.segments+=segments.len();}
    self.bounds=None;self.segment=0;self.dash_at=0;self.pen=[0.;2];self.origin=self.pen;
    if let Some((source,from))=reuse{self.pending=Some(placeholder(&source.geometry[from]).ok_or_else(DocumentSceneError::held)?);claim(&mut self.taken.0,from);claim(&mut self.reused.0,self.index);self.phase="pathCleanup";}
    else if !node.visible||matches!(node.content,DocumentSceneContent::Group{..}){self.pending=Some(PreparedGeometry{geometry_bounds:None,bounds:None,paint:PreparedPaint::Empty});self.phase="pathCleanup";}
    else{match &node.content{
     DocumentSceneContent::Path{stroke,..}|DocumentSceneContent::Glyphs{stroke,..}=>{if stroke.as_ref().and_then(|s|s.dash.as_ref()).is_some_and(|d|d.len()>1024){return Err(DocumentSceneError::literal("Painted scene stroke limit exceeded"));}self.phase="bounds";self.step_semantic_work=1;}
     DocumentSceneContent::Image{width,height,..}=>{self.pending=Some(rectangle(0.,0.,*width,*height,node.transform)?);self.phase="pathCleanup";}
     DocumentSceneContent::Text{..}=>return Err(DocumentSceneError::literal("Unresolved semantic text in painted scene")),_=>return Err(DocumentSceneError::literal("Drawing scene content kind is not paintable"))
    }}
   }
   "bounds"=>{
    let node=node.ok_or_else(DocumentSceneError::held)?;let(DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..})=&node.content else{unreachable!()};
    if let Some(s)=segments.get(self.segment){
     if !matches!(s,semio_s_artifact_draw_drawing_model::PathSegment::Close)||self.bounds.is_some(){let b=semio_s_artifact_draw_drawing_geometry::segment_bounds(s,self.pen,self.origin,node.transform);let world=[b[0],b[1],b[0]+b[2],b[1]+b[3]];if !world.into_iter().all(valid){return Err(DocumentSceneError::literal("Painted scene bounds limit exceeded"));}self.bounds=Some(union(self.bounds,world));}
     match s{semio_s_artifact_draw_drawing_model::PathSegment::Move{to}=>{self.pen=*to;self.origin=*to},semio_s_artifact_draw_drawing_model::PathSegment::Close=>self.pen=self.origin,semio_s_artifact_draw_drawing_model::PathSegment::Line{to}|semio_s_artifact_draw_drawing_model::PathSegment::Quad{to,..}|semio_s_artifact_draw_drawing_model::PathSegment::Cubic{to,..}|semio_s_artifact_draw_drawing_model::PathSegment::Arc{to,..}=>self.pen=*to}self.segment+=1;self.step_semantic_work=1;
    }else{self.phase="pathInput";}
   }
   "pathInput"=>{
    let node=node.ok_or_else(DocumentSceneError::held)?;let(DocumentSceneContent::Path{fill,fill_rule,stroke,..}|DocumentSceneContent::Glyphs{fill,fill_rule,stroke,..})=&node.content else{unreachable!()};
    if let Some(dash)=stroke.as_ref().and_then(|s|s.dash.as_ref()){if self.dash_at<dash.len(){if !work.reserve_vec(&mut self.dash,dash.len(),effect.actual()).map_err(DocumentSceneError::literal)?||!work.vec_slot(&mut self.dash).map_err(DocumentSceneError::literal)?{return Ok(());}work.vec_push(&mut self.dash,dash[self.dash_at]).map_err(|_|DocumentSceneError::literal("Painted scene stroke copy authority lost"))?;self.dash_at+=1;return Ok(());}}
    let bytes=std::mem::size_of::<[f64;6]>()+std::mem::size_of::<bool>()+std::mem::size_of::<semio_s_artifact_draw_drawing_model::fill_rule::FillRule>()+stroke.as_ref().map_or(0,|s|std::mem::size_of_val(&s.width)+std::mem::size_of_val(&s.cap)+std::mem::size_of_val(&s.join));if !work.copy_bytes(bytes){return Ok(());}
    let stroke=stroke.as_ref().map(|s|PaintedPathStroke{miter_limit:s.miter_limit,dash_offset:s.dash_offset,width:s.width,cap:s.cap.clone(),join:s.join.clone(),dash:std::mem::take(&mut self.dash)});
    self.path=Some(PaintedPathPrepareJob::new(PaintedPathPreparation{outline:self.outline,transform:node.transform,flatness:self.flatness,fill:fill.is_some(),fill_rule:fill_rule.clone(),stroke,limits:PaintedRegionLimits{max_segments:65536,max_points:262144,max_contours:65536,max_work:self.limits.max_work-self.work}}));self.phase="path";
   }
   "path"=>{
    let node=node.ok_or_else(DocumentSceneError::held)?;let(DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..})=&node.content else{unreachable!()};
    if self.path.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){
     let child=self.path.as_ref().ok_or_else(DocumentSceneError::held)?;let bytes=usize::from(self.bounds.is_some())*std::mem::size_of::<Bounds>()+usize::from(child.result()?.bounds.is_some())*std::mem::size_of::<Bounds>();if !work.copy_bytes(bytes){return Ok(());}
     let(close,output)=self.path.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.path_retirement=Some(close);let regions=output.ok_or_else(DocumentSceneError::held)?;self.pending=Some(PreparedGeometry{geometry_bounds:self.bounds,bounds:regions.bounds,paint:PreparedPaint::Path(regions)});self.phase="pathCleanup";
    }else{let child=self.path.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,|index|segments.get(index).cloned(),work,effect);self.last_turn_work+=child.last_turn_work();self.step_semantic_work+=child.last_turn_semantic_work();if let Err(error)=result{REFUSED_GEOMETRIES.fetch_add(1,std::sync::atomic::Ordering::Relaxed);eprintln!("[WARN] drawing scene: object {} has no hit area, its geometry was refused: {error:?}",node.id);let(close,_)=self.path.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.path_retirement=Some(close);self.pending=Some(PreparedGeometry{geometry_bounds:self.bounds,bounds:self.bounds,paint:PreparedPaint::Path(PaintedPathRegions{flatness:self.flatness,fill_rule:semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero,fill:Vec::new(),stroke:Vec::new(),bounds:self.bounds,points:0,contours:0,lines:Vec::new(),closed:Vec::new(),half:0.0,miter_limit:1.0,cap:0,join:0,matrix:node.transform})});self.phase="pathCleanup";}}
   }
   "pathCleanup"=>self.admit(work,effect)?,"complete"=>{},_=>return Err(DocumentSceneError::literal("Drawing scene prepare phase is invalid"))
  }Ok(())
 }
 fn semantic_step_pending(&self)->bool{if !self.validated{return true}if self.path_retirement.is_some()||self.redo_scene.is_some(){return false}match self.phase{"nodes"=>self.plan.as_ref().is_some_and(|plan|self.index<plan.nodes.len()),"pathInput"=>false,"pathCleanup"=>true,"bounds"=>self.plan.as_ref().and_then(|plan|plan.nodes.get(self.index)).is_some_and(|node|match &node.content{DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=>self.segment<segments.len(),_=>false}),_=>false}}
 pub fn next_work_demand(&self)->RetirementDemand{self.demand}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn failure_pending(&self)->bool{self.failure.is_some()||self.path.as_ref().is_some_and(PaintedPathPrepareJob::failure_pending)}
 pub fn settlement_pending(&self)->bool{if self.cancelled||self.failure.is_some(){return false}if self.phase=="path"&&self.path_retirement.is_none(){return self.path.as_ref().is_some_and(|child|child.result().is_ok()||child.settlement_pending())}!self.semantic_step_pending()}
 pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<ScenePaintProgress,DocumentSceneError>{self.advance_reusing(None,budget,work,effect)}
 /// 🔁️ Advances like `advance`, skipping every path node whose paint key equals an unclaimed node of the complete `source` scene; skipped nodes carry placeholders until `adopt_reused` moves the source geometry in.
 pub fn advance_reusing(&mut self,source:Option<&PreparedScene>,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<ScenePaintProgress,DocumentSceneError>{
  let source=source.filter(|_|!self.no_reuse);self.last_turn_work=0;self.last_turn_semantic_work=0;if budget==0||budget as u128>9007199254740991{return Err(DocumentSceneError::literal("Invalid painted scene work grant"));}if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}
  for _ in 0..budget{
   if self.phase=="complete"{break}let d=self.demand;if !work.admits_absolute(d){work.require_absolute(d);break}
   if self.validated&&self.semantic_step_pending()&&self.work>=self.limits.max_work&&!self.failure_pending(){let error=DocumentSceneError::literal("Painted scene work limit exceeded");self.failure=Some(error.clone());return Err(error)}
   let settling=self.failure_pending();let semantic_pending=self.semantic_step_pending();let structural=self.phase!="path"||self.path_retirement.is_some()||self.path.as_ref().is_some_and(|child|child.result().is_ok());let before=work.receipt();let before_cpu=self.last_turn_work;
   let Some(root)=work.enter()else{self.demand=work.next_demand();break};
   self.step_semantic_work=0;let result=self.step(source,work,effect);if structural&&semantic_pending&&result.is_err()&&!work.blocked()&&self.step_semantic_work==0{self.step_semantic_work=1;}let changed=work.receipt()!=before;let actual=self.last_turn_work>before_cpu||changed||(structural&&!work.blocked());
   if actual{work.note_source(root);if self.last_turn_work==before_cpu{self.last_turn_work+=1;}if !settling{self.work+=self.step_semantic_work;self.last_turn_semantic_work+=self.step_semantic_work;}}work.exit();
   self.demand=work.next_demand();if let Err(error)=result{self.failure=Some(error.clone());return Err(error)}if work.blocked()||!actual{break}
  }Ok(ScenePaintProgress{phase:self.phase,work:self.work,nodes:self.counts.nodes,segments:self.counts.segments,points:self.counts.points,contours:self.counts.contours,done:self.phase=="complete"})
 }
 pub fn advance_original(&mut self,cx:&mut StepContext<'_>)->Result<ScenePaintProgress,semio_framework_job::OriginalWorkFailure<DocumentSceneError>>{self.advance_original_reusing(cx,None)}
 /// 🔁️ Original-step form of `advance_reusing`.
 pub fn advance_original_reusing(&mut self,cx:&mut StepContext<'_>,source:Option<&PreparedScene>)->Result<ScenePaintProgress,semio_framework_job::OriginalWorkFailure<DocumentSceneError>>{
  self.last_turn_work = 0;
  self.last_turn_semantic_work = 0;
  let idle = ScenePaintProgress { phase: self.phase, work: self.work, nodes: self.counts.nodes, segments: self.counts.segments, points: self.counts.points, contours: self.counts.contours, done: self.phase == "complete" };
  let turn=advance_original_scene(cx, idle, |work, effect| {
   let result = self.advance_reusing(source, 1, work, effect);
   SceneUnit::new(result, self.last_turn_work, self.last_turn_semantic_work, |progress| progress.done)
  });
  turn.settle(&mut self.last_turn_work,&mut self.last_turn_semantic_work)
 }
 /// 🩹️ Patches the completed scene of this job into the complete `base` scene: its nodes and repainted regions take the places of the given roots of `base`, which keeps every other node and region untouched. The job then owns the replaced parts. Returns false and changes nothing when the roots do not fit.
 pub fn patch_into(&mut self,base:&mut PreparedScene,roots:&[usize],limits:&PaintedSceneLimits)->bool{
  let Some(scene)=self.output.as_mut().filter(|scene|scene.flatness.to_bits()==base.flatness.to_bits())else{return false};
  base.patch_roots(roots,&mut scene.plan,Some(&mut scene.geometry),limits)
 }
 /// 🔢️ Number of nodes whose geometry still has to be moved in from the source scene.
 pub fn reused_count(&self)->usize{self.reused.0.iter().map(|word|word.count_ones() as usize).sum()}
 /// 🚚️ Swaps the source geometry of every skipped node into the completed scene without allocating; the source keeps the empty placeholders. Validates every pair first and changes nothing when one is missing.
 pub fn adopt_reused(&mut self,source:&mut PreparedScene)->bool{
  if self.reused.0==[0;16]{return true}
  let Some(scene)=self.output.as_mut()else{return false};
  for swap in [false,true]{let mut taken=[0;16];for at in 0..scene.geometry.len().min(REUSE_BITS){if !bit(&self.reused.0,at){continue}
   let Some(from)=reuse_lookup(&scene.plan,at,scene.flatness,source,&taken,&mut self.order)else{return false};claim(&mut taken,from);
   if swap{std::mem::swap(&mut scene.geometry[at],&mut source.geometry[from]);}else if !same_counts(&scene.geometry[at],&source.geometry[from]){return false}}}
  self.reused=ReuseBits([0;16]);true
 }
 /// 🔄️ Gives up reuse after completion: the placeholder scene retires through the funded ladder and every node is painted again from its plan, exactly like a job that never saw a source.
 pub fn forgo_reuse(&mut self)->bool{
  let Some(mut scene)=self.output.take()else{return false};
  self.plan=Some(std::mem::take(&mut scene.plan));self.redo_scene=Some(PreparedSceneCloseJob::new(scene));
  self.geometry=Vec::new();self.counts=Default::default();self.index=0;self.segment=0;self.bounds=None;self.pen=[0.;2];self.origin=[0.;2];self.reused=ReuseBits([0;16]);self.taken=ReuseBits([0;16]);self.no_reuse=true;self.phase="nodes";true
 }
 pub fn result(&self)->Result<&PreparedScene,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled)}if let Some(error)=&self.failure{return Err(error.clone())}if self.phase!="complete"{return Err(DocumentSceneError::Incomplete)}Ok(self.output.as_ref().ok_or_else(DocumentSceneError::held)?)}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn into_retirement(mut self)->(ScenePaintRetirement,Option<PreparedScene>){let output=if self.result().is_ok(){self.output.take()}else{None};self.cancelled=true;(ScenePaintRetirement::new(self),output)}
}
semio_framework_2d::physical_work_retirement!(ScenePaintRetirement,ScenePaintJob);
semio_framework_value::artifact_retire_leaf!(PreparedSceneCounts,ScenePaintProgress);

#[path="🎯️query/🦀️.rs"]
pub mod query;
