//! 🎨️ Reusable world-space painted contours carry their preparation precision explicitly.
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap, StrokeJoin};
use crate::picking::PaintedPathStroke;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneError;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_2d::{flatten::{PathFlattenJob,PathFlattenInput,PathFlattenRetirement,FlatContour},stroke::{StrokeOutlineJob,StrokeOutlineInput,StrokeOutlineRetirement,StrokeGeometryStyle,StrokeGeometryCap,StrokeGeometryJoin,StrokeContour},booleans::{BooleanJob,BooleanInput,BooleanOperand,BooleanOperation,BooleanFillRule,BooleanRetirement}};
type Point=[f64;2];
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PaintedRegionLimits{pub max_segments:usize,pub max_points:usize,pub max_contours:usize,pub max_work:u64}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PaintedPathPreparation{pub outline:bool,pub transform:[f64;6],pub flatness:f64,pub fill:bool,pub fill_rule:FillRule,pub stroke:Option<PaintedPathStroke>,pub limits:PaintedRegionLimits}
#[derive(Clone,Debug,PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PaintedPathRegions{pub flatness:f64,pub fill_rule:FillRule,pub fill:Vec<Vec<Point>>,pub stroke:Vec<Vec<Point>>,pub bounds:Option<[f64;4]>,pub points:usize,pub contours:usize,pub lines:Vec<Vec<Point>>,pub closed:Vec<bool>,pub half:f64,pub miter_limit:f64,pub cap:u8,pub join:u8,pub matrix:[f64;6]}
impl PaintedPathRegions{
 /// 🔢️ How many piece slots the centre line `line` has.
 pub fn line_slots(&self,line:usize)->usize{self.lines.get(line).map_or(0,|points|points.len()*2)}
 /// 📍️ Where the centre line `line` starts, in the world.
 pub fn line_start(&self,line:usize)->Option<Point>{self.lines.get(line).and_then(|points|points.first()).map(|&point|map(point,self.matrix))}
 /// 🧩️ Piece `slot` of the thick centre line `line`, in the world. Lines are stored unmapped, so the stroke maps with its object.
 pub fn line_piece(&self,line:usize,slot:usize)->Option<thick_line::Piece>{
  let points=self.lines.get(line)?;
  let cap=match self.cap{1=>StrokeGeometryCap::Round,2=>StrokeGeometryCap::Square,_=>StrokeGeometryCap::Butt};
  let join=match self.join{1=>StrokeGeometryJoin::Round,2=>StrokeGeometryJoin::Bevel,_=>StrokeGeometryJoin::Miter};
  thick_line::ThickLine{points,closed:self.closed.get(line).copied().unwrap_or(false),half:self.half,cap,join,miter_limit:self.miter_limit}.piece(slot).map(|piece|piece.mapped(self.matrix))
 }
}
#[derive(Clone,Copy,Debug)]
pub struct PaintedPreparationProgress{pub phase:&'static str,pub work:u64,pub done:bool}
#[derive(Clone,Copy,Debug)]
pub struct PreparedQueryProgress{pub phase:&'static str,pub work:u64,pub done:bool}
fn valid(v:f64)->bool{v.is_finite()&&v.abs()<=1e9}
fn precision(v:f64)->bool{v.is_finite()&&(1e-6..=16.0).contains(&v)}
fn map(p:Point,m:[f64;6])->Point{[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]]}
fn paint_slot<T>(values:&mut Vec<T>,limit:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{if values.len()>=limit{return Err(DocumentSceneError::literal("Painted retained frontier exceeds limit"));}if values.len()==values.capacity(){let target=values.capacity().saturating_mul(2).max(1).min(limit);if !work.reserve_vec(values,target,effect.actual()).map_err(DocumentSceneError::literal)?{return Ok(false);}}work.vec_slot(values).map_err(DocumentSceneError::literal)}
fn paint_push<T:Into<PaintRefused>>(values:&mut Vec<T>,value:T,work:&mut RetainedWorkLedger,refused:&mut Option<PaintRefused>)->Result<(),DocumentSceneError>{match work.vec_push(values,value){Ok(())=>Ok(()),Err((message,value))=>{*refused=Some(value.into());Err(DocumentSceneError::literal(message))}}}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
enum PaintRefused{Point(Point),Segment(semio_framework_2d::PathSegment),Points(Vec<Point>),Contours(Vec<Vec<Point>>),Operand(BooleanOperand),BooleanClose(BooleanRetirement),Contour(StrokeContour),Flag(bool)}
impl From<bool> for PaintRefused{fn from(value:bool)->Self{Self::Flag(value)}}
macro_rules! paint_refused{($type:ty,$variant:ident)=>{impl From<$type> for PaintRefused{fn from(value:$type)->Self{Self::$variant(value)}}};}
paint_refused!(Point,Point);paint_refused!(semio_framework_2d::PathSegment,Segment);paint_refused!(Vec<Point>,Points);paint_refused!(Vec<Vec<Point>>,Contours);paint_refused!(BooleanOperand,Operand);paint_refused!(BooleanRetirement,BooleanClose);paint_refused!(StrokeContour,Contour);
fn union_input(epsilon:f64,max_work:u64,operands:Vec<BooleanOperand>)->BooleanInput{BooleanInput{operation:BooleanOperation::Union,operands,epsilon,max_edges:262144,max_parameters:1048576,max_atomic_edges:262144,max_segments:327680,max_work}}
/// 📐️ Boolean budgets scale with the input edge count within the kernel maxima; atomic edges, parameters and segments follow it.
fn scaled_union_input(epsilon:f64,max_work:u64,points:usize,operands:Vec<BooleanOperand>)->BooleanInput{let edges=points.clamp(1,262144);let atomic=edges.saturating_mul(32).clamp(65536,262144);BooleanInput{operation:BooleanOperation::Union,operands,epsilon,max_edges:edges,max_parameters:atomic*4,max_atomic_edges:atomic,max_segments:atomic+atomic/4,max_work}}
#[derive(semio_framework_value::RetireOwned)]
struct StrokeRegion{contours:Vec<Vec<Point>>,points:usize}
impl Default for StrokeRegion{fn default()->Self{Self{contours:Vec::new(),points:0}}}
/// 🪵️ Every primitive contour is positively oriented, so one Nonzero union pass yields the exact stroke region.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct StrokeCanonicalJob{
 source:Vec<Vec<Point>>,operands:Vec<BooleanOperand>,child:Option<BooleanJob>,child_retirement:Option<BooleanRetirement>,owned_operands:Vec<BooleanOperand>,segments:Vec<semio_framework_2d::PathSegment>,pending_points:Vec<Point>,region:StrokeRegion,
 phase:&'static str,points:usize,emitted:usize,work:u64,max_work:u64,epsilon:f64,cancelled:bool,failure:Option<DocumentSceneError>,refused:Option<PaintRefused>,pending:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,child_cpu:u64,child_semantic:u64,step_prepared:bool,
}
impl StrokeCanonicalJob{
 fn new(source:Vec<Vec<Point>>,epsilon:f64,max_work:u64)->Self{let points=source.iter().map(Vec::len).sum();Self{source,operands:Vec::new(),child:None,child_retirement:None,owned_operands:Vec::new(),segments:Vec::new(),pending_points:Vec::new(),region:Default::default(),phase:"operand",points,emitted:0,work:0,max_work,epsilon,cancelled:false,failure:None,refused:None,pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,child_cpu:0,child_semantic:0,step_prepared:false}}
 fn reserve(&self,points:usize,contours:usize)->Result<(),DocumentSceneError>{if self.region.points+points>262144||self.region.contours.len()+contours>65536{return Err("drawing.operation.painted-stroke-union-exceeds-frontier-limit".into());}Ok(())}
 fn step(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{let mut semantic=false;match self.phase{
  "operand"=>{if !paint_slot(&mut self.operands,1,work,effect)?{return Ok(false);}let operand=BooleanOperand{contours:std::mem::take(&mut self.source),fill_rule:BooleanFillRule::Nonzero};paint_push(&mut self.operands,operand,work,&mut self.refused)?;self.phase="unionBirth";},
  "unionBirth"=>{self.child=Some(BooleanJob::new(scaled_union_input(self.epsilon,self.max_work,self.points,std::mem::take(&mut self.operands))));self.phase="canonicalizing";},
  "canonicalizing"=>{if self.child.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(retirement,operands,output)=self.child.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.child_retirement=Some(retirement);self.owned_operands=operands;self.segments=output.ok_or_else(DocumentSceneError::held)?;self.phase="canonicalCleanup";self.step_prepared=true;return Ok(false);}let child=self.child.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.child_cpu=child.last_turn_work();self.child_semantic=child.last_turn_semantic_work();result.map_err(DocumentSceneError::from)?;return Ok(false);},
  "canonicalCleanup"=>{self.emitted=0;self.phase="canonicalContours";},
  "canonicalContours"=>{if let Some(s)=self.segments.get(self.emitted).cloned(){let start=matches!(s,semio_framework_2d::PathSegment::Move{..});let point=match s{semio_framework_2d::PathSegment::Move{to}|semio_framework_2d::PathSegment::Line{to}=>Some(to),_=>None};if start{if !paint_slot(&mut self.region.contours,65536,work,effect)?{return Ok(false);}if let Some(to)=point{if !paint_slot(&mut self.pending_points,262144,work,effect)?{return Ok(false);}self.reserve(1,1)?;paint_push(&mut self.pending_points,to,work,&mut self.refused)?;}else{self.reserve(0,1)?;}paint_push(&mut self.region.contours,std::mem::take(&mut self.pending_points),work,&mut self.refused)?;}else if let Some(to)=point{if !paint_slot(self.region.contours.last_mut().ok_or_else(DocumentSceneError::held)?,262144,work,effect)?{return Ok(false);}self.reserve(1,0)?;paint_push(self.region.contours.last_mut().ok_or_else(DocumentSceneError::held)?,to,work,&mut self.refused)?;}if point.is_some(){self.region.points+=1;}self.emitted+=1;semantic=true;}else{self.phase="complete";}},
  "complete"=>return Ok(false),_=>return Err(DocumentSceneError::literal("Drawing scene paint phase is invalid")),
 }self.step_prepared=true;Ok(semantic)}
 fn failure_pending(&self)->bool{self.failure.is_some()||self.child.as_ref().is_some_and(BooleanJob::failure_pending)}
 pub fn settlement_pending(&self)->bool{matches!(self.phase,"canonicalCleanup"|"complete")||self.phase=="canonicalizing"&&self.child.as_ref().is_some_and(BooleanJob::settlement_pending)}
 fn advance(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{self.last_turn_work=0;self.last_turn_semantic_work=0;if self.cancelled{return Err("Painted stroke union cancelled".into());}if let Some(error)=&self.failure{return Err(error.clone());}if self.phase=="complete"{return Ok(true);}if !work.admits_absolute(self.pending){work.require_absolute(self.pending);return Ok(false);}let Some(root)=work.enter()else{self.pending=work.next_demand();return Ok(false);};let before=work.receipt();let settling=self.failure_pending();self.child_cpu=0;self.child_semantic=0;self.step_prepared=false;let exhausted=self.work>=self.max_work&&!settling&&!self.settlement_pending();let result=if exhausted{Err("drawing.operation.painted-stroke-union-exceeds-work-limit".into())}else{self.step(work,effect)};let semantic=if settling||exhausted{0}else if self.child_semantic>0{self.child_semantic}else{u64::from(matches!(result,Ok(true))||result.is_err())};let cpu=self.child_cpu.max(u64::from(work.receipt()!=before||semantic>0||self.step_prepared||result.is_err()));if cpu>0{work.note_source(root);}work.exit();self.pending=work.next_demand();self.last_turn_work=cpu;self.last_turn_semantic_work=semantic;self.work+=semantic;if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}Ok(self.phase=="complete")}
 fn into_retirement(mut self)->(StrokeCanonicalRetirement,Option<Vec<Vec<Point>>>){let output=if !self.cancelled&&self.failure.is_none()&&self.phase=="complete"{Some(std::mem::take(&mut self.region.contours))}else{None};self.cancelled=true;(StrokeCanonicalRetirement::new(self),output)}
}
semio_framework_2d::physical_work_retirement!(StrokeCanonicalRetirement,StrokeCanonicalJob);
semio_framework_2d::physical_work_retirement!(PaintedRegionsCloseJob,PaintedPathRegions);
/// 🧱️ Preparation admits borrowed source segments and retains completed children until explicit retirement.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PaintedPathPrepareJob{
 input:PaintedPathPreparation,style:Option<StrokeGeometryStyle>,pending_segment:Option<semio_framework_2d::PathSegment>,source_ended:bool,step_prepared:bool,segments:Vec<semio_framework_2d::PathSegment>,pub flat:Vec<FlatContour>,contours:Vec<StrokeContour>,polygons:Vec<Vec<Point>>,
 pub flatten:Option<PathFlattenJob>,pub flatten_retirement:Option<PathFlattenRetirement>,pub outline:Option<StrokeOutlineJob>,pub outline_retirement:Option<StrokeOutlineRetirement>,
 canonical:Option<BooleanJob>,pub canonical_retirement:Option<BooleanRetirement>,canonical_operands:Vec<BooleanOperand>,union_operands:Vec<BooleanOperand>,pending_points:Vec<Point>,refused:Option<PaintRefused>,child_cpu:u64,child_semantic:u64,canonical_segments:Vec<semio_framework_2d::PathSegment>,pub stroke_canonical:Option<StrokeCanonicalJob>,pub stroke_canonical_retirement:Option<StrokeCanonicalRetirement>,raw_points:usize,raw_contours:usize,magnitude:f64,
 pub phase:&'static str,work:u64,pending:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,next:usize,at:usize,point:usize,regions:Option<PaintedPathRegions>,failure:Option<DocumentSceneError>,cancelled:bool,
}
impl PaintedPathPrepareJob{
 pub fn next_work_demand(&self)->RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn failure_pending(&self)->bool{self.failure.is_some()||self.flatten.as_ref().is_some_and(PathFlattenJob::failure_pending)||self.outline.as_ref().is_some_and(StrokeOutlineJob::failure_pending)||self.canonical.as_ref().is_some_and(BooleanJob::failure_pending)||self.stroke_canonical.as_ref().is_some_and(StrokeCanonicalJob::failure_pending)}
 /// 🧱️ Retains original source attributes, including refused contracts, without cloning owned dash backing.
 pub fn new(mut input:PaintedPathPreparation)->Self{
  let l=&input.limits;let failure=if !input.transform.into_iter().all(valid)||!precision(input.flatness)||l.max_segments==0||l.max_segments>65536||l.max_points==0||l.max_points>262144||l.max_contours==0||l.max_contours>65536||l.max_work==0||l.max_work>1000000000{Some(DocumentSceneError::literal("Invalid painted preparation contract"))}else if input.stroke.as_ref().is_some_and(|s|!valid(s.width)||s.width<0.0||s.dash.len()>1024||!s.dash.iter().all(|v|valid(*v)&&*v>=0.0)){Some(DocumentSceneError::literal("Invalid painted preparation stroke"))}else{None};
  let style=input.stroke.as_mut().map(|s|StrokeGeometryStyle{width:s.width,cap:match s.cap{StrokeCap::Butt=>StrokeGeometryCap::Butt,StrokeCap::Round=>StrokeGeometryCap::Round,StrokeCap::Square=>StrokeGeometryCap::Square},join:match s.join{StrokeJoin::Miter=>StrokeGeometryJoin::Miter,StrokeJoin::Round=>StrokeGeometryJoin::Round,StrokeJoin::Bevel=>StrokeGeometryJoin::Bevel},miter_limit:s.miter_limit.unwrap_or(semio_s_artifact_draw_drawing_model::stroke::DEFAULT_MITER_LIMIT),dash:std::mem::take(&mut s.dash),dash_offset:s.dash_offset.unwrap_or(0.0)});
  let regions=PaintedPathRegions{flatness:input.flatness,fill_rule:input.fill_rule.clone(),fill:Vec::new(),stroke:Vec::new(),bounds:None,points:0,contours:0,lines:Vec::new(),closed:Vec::new(),half:0.0,miter_limit:1.0,cap:0,join:0,matrix:input.transform};
  Self{input,style,pending_segment:None,source_ended:false,step_prepared:false,segments:Vec::new(),flat:Vec::new(),contours:Vec::new(),polygons:Vec::new(),flatten:None,flatten_retirement:None,outline:None,outline_retirement:None,canonical:None,canonical_retirement:None,canonical_operands:Vec::new(),union_operands:Vec::new(),pending_points:Vec::new(),refused:None,child_cpu:0,child_semantic:0,canonical_segments:Vec::new(),stroke_canonical:None,stroke_canonical_retirement:None,raw_points:0,raw_contours:0,magnitude:1.0,phase:"admitting",work:0,next:0,at:0,point:0,regions:Some(regions),failure,cancelled:false,pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0}
 }
 fn begin(&mut self,stroke:bool,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{if self.raw_contours>=65536{return Err("drawing.operation.painted-preparation-exceeds-raw-contour-limit".into());}let r=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;let target=if stroke{&mut r.stroke}else{&mut r.fill};if !paint_slot(target,65536,work,effect)?{return Ok(false);}paint_push(target,Vec::new(),work,&mut self.refused)?;self.raw_contours+=1;Ok(true)}
 fn append(&mut self,stroke:bool,local:Point,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{let p=map(local,self.input.transform);if !p.into_iter().all(valid){return Err("drawing.operation.painted-preparation-exceeds-coordinate-limit".into());}if self.raw_points>=262144{return Err("drawing.operation.painted-preparation-exceeds-raw-point-limit".into());}let r=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;let target=if stroke{r.stroke.last_mut().ok_or_else(DocumentSceneError::held)?}else{r.fill.last_mut().ok_or_else(DocumentSceneError::held)?};if !paint_slot(target,262144,work,effect)?{return Ok(false);}paint_push(target,p,work,&mut self.refused)?;self.raw_points+=1;self.magnitude=self.magnitude.max(p[0].abs()).max(p[1].abs());Ok(true)}
 fn topology_epsilon(&self)->Result<f64,DocumentSceneError>{let epsilon=1e-12_f64.max(self.magnitude*f64::EPSILON*32.0);if epsilon>self.input.flatness/16.0{return Err("drawing.operation.painted-topology-exceeds-coordinate-precision".into());}Ok(epsilon)}
 fn account_point(&mut self,p:Point)->Result<(),DocumentSceneError>{let r=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;if r.points>=self.input.limits.max_points{return Err("drawing.operation.painted-preparation-exceeds-point-limit".into());}r.points+=1;if let Some(b)=&mut r.bounds{b[0]=b[0].min(p[0]);b[1]=b[1].min(p[1]);b[2]=b[2].max(p[0]);b[3]=b[3].max(p[1]);}else{r.bounds=Some([p[0],p[1],p[0],p[1]]);}Ok(())}
 fn account_contour(&mut self)->Result<(),DocumentSceneError>{let r=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;if r.contours>=self.input.limits.max_contours{return Err("drawing.operation.painted-preparation-exceeds-contour-limit".into());}r.contours+=1;Ok(())}
    /// 🎯️ A path that is only stroked is flattened for hit tests no finer than a sixteenth of its width where it is drawn.
    fn hit_tolerance(&self)->f64{if self.input.fill{return self.input.flatness;}self.style.as_ref().map_or(self.input.flatness,|style|{let[a,b,c,d,..]=self.input.transform;let scale=(a*d-b*c).abs()/a.hypot(b).max(c.hypot(d)).max(f64::MIN_POSITIVE);(style.width*scale/16.0).min(16.0).max(self.input.flatness)})}
 fn begin_canonical(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{let epsilon=self.topology_epsilon()?;if !paint_slot(&mut self.union_operands,1,work,effect)?{return Ok(false);}let rule=if self.input.fill_rule==FillRule::Evenodd{BooleanFillRule::Evenodd}else{BooleanFillRule::Nonzero};let source=std::mem::take(&mut self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.fill);paint_push(&mut self.union_operands,BooleanOperand{contours:source,fill_rule:rule},work,&mut self.refused)?;self.canonical=Some(BooleanJob::new(union_input(epsilon,self.input.limits.max_work,std::mem::take(&mut self.union_operands))));self.at=0;self.point=0;self.phase="canonicalizing";Ok(true)}
 fn step(&mut self,source:&mut impl FnMut(usize)->Option<PathSegment>,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{match self.phase{
  "admitting"=>{if self.pending_segment.is_none()&&!self.source_ended{if let Some(segment)=source(self.next){self.pending_segment=Some(semio_s_artifact_draw_drawing_geometry::to_kernel_segment(&segment));if self.next>=self.input.limits.max_segments{return Err("drawing.operation.painted-preparation-exceeds-segment-limit".into());}}else{self.source_ended=true;}self.step_prepared=true;return Ok(false);}if self.pending_segment.is_some(){if !paint_slot(&mut self.segments,self.input.limits.max_segments,work,effect)?{return Ok(false);}paint_push(&mut self.segments,self.pending_segment.take().ok_or_else(DocumentSceneError::held)?,work,&mut self.refused)?;self.next+=1;}else{self.flatten=Some(PathFlattenJob::new(PathFlattenInput{segments:std::mem::take(&mut self.segments),transform:self.input.transform,tolerance:self.hit_tolerance()}));self.phase="flattening";}self.step_prepared=true;return Ok(false);},
  "flattening"=>{if self.flatten.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,output)=self.flatten.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.flatten_retirement=Some(close);self.flat=output.ok_or_else(DocumentSceneError::held)?;self.phase="flattenCleanup";self.step_prepared=true;return Ok(false);}let child=self.flatten.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.child_cpu=child.last_turn_work();self.child_semantic=child.last_turn_semantic_work();result.map_err(DocumentSceneError::from)?;return Ok(false);},
  "flattenCleanup"=>{self.phase="fill";self.step_prepared=true;return Ok(false);},
  "fill"=>{if let Some(c)=self.flat.get(self.at){if !self.input.fill||c.points.len()<2{self.at+=1;self.point=0;}else if self.point==0{if !self.begin(false,work,effect)?{return Ok(false);}self.point+=1;}else if self.point<=c.points.len(){let p=c.points[self.point-1];if !self.append(false,p,work,effect)?{return Ok(false);}self.point+=1;}else{self.at+=1;self.point=0;}}else{return self.begin_canonical(work,effect);}},
  "contours"=>{if self.style.is_none(){self.phase="cleanup";}else if !self.input.outline{
   let regions=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;
   if let Some(c)=self.flat.get(self.at){
    if self.point==0{if !paint_slot(&mut regions.lines,65536,work,effect)?||!paint_slot(&mut regions.closed,65536,work,effect)?{return Ok(false);}paint_push(&mut regions.lines,Vec::new(),work,&mut self.refused)?;paint_push(&mut regions.closed,c.closed,work,&mut self.refused)?;self.point=1;}
    else if self.point<=c.points.len(){let p=c.points[self.point-1];if !p.into_iter().all(valid){return Err("drawing.operation.painted-preparation-exceeds-coordinate-limit".into());}let target=regions.lines.last_mut().ok_or_else(DocumentSceneError::held)?;if !paint_slot(target,262144,work,effect)?{return Ok(false);}paint_push(target,p,work,&mut self.refused)?;self.point+=1;}
    else{self.at+=1;self.point=0;}
   }else{
    let style=self.style.as_ref().ok_or_else(DocumentSceneError::held)?;
    regions.half=style.width/2.0;regions.miter_limit=style.miter_limit;
    regions.cap=match style.cap{StrokeGeometryCap::Butt=>0,StrokeGeometryCap::Round=>1,StrokeGeometryCap::Square=>2};
    regions.join=match style.join{StrokeGeometryJoin::Miter=>0,StrokeGeometryJoin::Round=>1,StrokeGeometryJoin::Bevel=>2};
    self.at=0;self.point=0;self.phase="lineAccount";
   }
  }else if let Some(c)=self.flat.get(self.at){
   let count=c.points.len();let(vertex,slot)=(self.point/14,self.point%14);
   if vertex>=count{self.at+=1;self.point=0;}else{
    let style=self.style.as_ref().ok_or_else(DocumentSceneError::held)?;
    let(half,round,square)=(style.width/2.0,matches!(style.cap,StrokeGeometryCap::Round),matches!(style.cap,StrokeGeometryCap::Square));
    let closed=c.closed&&count>2;let a=c.points[vertex];
    let quad=c.points.get(vertex+1).or_else(||c.points.first().filter(|_|closed)).and_then(|&b|{let(dx,dy)=(b[0]-a[0],b[1]-a[1]);let length=dx.hypot(dy);(length>1e-12&&half>0.0).then(||{let(ux,uy)=(dx/length,dy/length);let before=if square&&!closed&&vertex==0{half}else{0.0};let after=if square&&!closed&&vertex+2==count{half}else{0.0};let(s,e)=([a[0]-ux*before,a[1]-uy*before],[b[0]+ux*after,b[1]+uy*after]);let(nx,ny)=(-uy*half,ux*half);[[s[0]+nx,s[1]+ny],[s[0]-nx,s[1]-ny],[e[0]-nx,e[1]-ny],[e[0]+nx,e[1]+ny]]})});
    let interior=closed||vertex>0&&vertex+1<count;let sharp=interior&&{let(before,after)=(c.points[(vertex+count-1)%count],c.points[(vertex+1)%count]);let(px,py,qx,qy)=(a[0]-before[0],a[1]-before[1],after[0]-a[0],after[1]-a[1]);let lengths=px.hypot(py)*qx.hypot(qy);lengths<=1e-24||px*qx+py*qy<0.6*lengths};
    let disc=half>0.0&&(sharp||!interior&&round);
    let wanted=if slot<5{quad.is_some()}else{disc};
    if !wanted{self.point=if slot<5{vertex*14+5}else{(vertex+1)*14};}
    else if slot==0||slot==5{if !paint_slot(&mut self.polygons,65536,work,effect)?{return Ok(false);}paint_push(&mut self.polygons,Vec::new(),work,&mut self.refused)?;self.point+=1;}
    else{let point=if slot<5{quad.ok_or_else(DocumentSceneError::held)?[slot-1]}else{let angle=(slot-6) as f64*std::f64::consts::FRAC_PI_4;[a[0]+half*angle.cos(),a[1]+half*angle.sin()]};let target=self.polygons.last_mut().ok_or_else(DocumentSceneError::held)?;if !paint_slot(target,16,work,effect)?{return Ok(false);}paint_push(target,point,work,&mut self.refused)?;self.point+=1;}
   }
  }else{self.phase="strokeCleanup";}self.step_prepared=true;return Ok(false);},
  "stroke"=>{if self.outline.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,output)=self.outline.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.outline_retirement=Some(close);self.polygons=output.ok_or_else(DocumentSceneError::held)?;self.phase="strokeCleanup";self.step_prepared=true;return Ok(false);}let child=self.outline.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.child_cpu=child.last_turn_work();self.child_semantic=child.last_turn_semantic_work();result.map_err(DocumentSceneError::from)?;return Ok(false);},
  "strokeCleanup"=>{self.at=0;self.point=0;self.phase="polygons";self.step_prepared=true;return Ok(false);},
  "polygons"=>{if let Some(p)=self.polygons.get(self.at){if self.point==0{if !self.begin(true,work,effect)?{return Ok(false);}self.point+=1;}else if self.point<=p.len(){let p=p[self.point-1];if !self.append(true,p,work,effect)?{return Ok(false);}self.point+=1;}else{self.at+=1;self.point=0;}}else{self.at=0;self.point=0;self.phase="strokeAccount";}},
  "strokeCanonical"=>{if self.stroke_canonical.as_ref().ok_or_else(DocumentSceneError::held)?.phase=="complete"{let(close,output)=self.stroke_canonical.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.stroke_canonical_retirement=Some(close);self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.stroke=output.ok_or_else(DocumentSceneError::held)?;self.at=0;self.point=0;self.phase="strokeAccount";self.step_prepared=true;return Ok(false);}let child=self.stroke_canonical.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(work,effect);self.child_cpu=child.last_turn_work;self.child_semantic=child.last_turn_semantic_work;result?;return Ok(false);},

  "lineAccount"=>{let limits=(self.input.limits.max_points,self.input.limits.max_contours);let regions=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?;
   if self.at>=regions.lines.len(){self.phase="cleanup";self.step_prepared=true;return Ok(false);}
   if self.point==0{regions.contours+=1;regions.points+=regions.lines[self.at].len();if regions.points>limits.0{return Err("drawing.operation.painted-preparation-exceeds-point-limit".into());}if regions.contours>limits.1{return Err("drawing.operation.painted-preparation-exceeds-contour-limit".into());}self.point=1;}
   else if self.point<=regions.line_slots(self.at){if let Some(piece)=regions.line_piece(self.at,self.point-1){for &[x,y] in piece.corners(){regions.bounds=Some(regions.bounds.map_or([x,y,x,y],|b|[b[0].min(x),b[1].min(y),b[2].max(x),b[3].max(y)]));}}self.point+=1;}
   else{self.at+=1;self.point=0;}},
  "strokeAccount"=>{if let Some(c)=self.regions.as_ref().ok_or_else(DocumentSceneError::held)?.stroke.get(self.at){if self.point==0{self.account_contour()?;self.point+=1;}else if self.point<=c.len(){let p=c[self.point-1];self.account_point(p)?;self.point+=1;}else{self.at+=1;self.point=0;}}else{self.phase="cleanup";self.step_prepared=true;return Ok(false);}},
  "canonicalizing"=>{if self.canonical.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,operands,output)=self.canonical.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.canonical_retirement=Some(close);self.canonical_operands=operands;self.canonical_segments=output.ok_or_else(DocumentSceneError::held)?;self.phase="canonicalCleanup";self.step_prepared=true;return Ok(false);}let child=self.canonical.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.child_cpu=child.last_turn_work();self.child_semantic=child.last_turn_semantic_work();result.map_err(DocumentSceneError::from)?;return Ok(false);},

  "canonicalCleanup"=>{self.at=0;self.phase="canonicalContours";self.step_prepared=true;return Ok(false);},
  "canonicalContours"=>{if let Some(s)=self.canonical_segments.get(self.at).cloned(){let start=matches!(s,semio_framework_2d::PathSegment::Move{..});let point=match s{semio_framework_2d::PathSegment::Move{to}|semio_framework_2d::PathSegment::Line{to}=>Some(to),_=>None};if start{if !paint_slot(&mut self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.fill,self.input.limits.max_contours,work,effect)?{return Ok(false);}if let Some(to)=point{if !paint_slot(&mut self.pending_points,self.input.limits.max_points,work,effect)?{return Ok(false);}self.account_point(to)?;paint_push(&mut self.pending_points,to,work,&mut self.refused)?;}self.account_contour()?;paint_push(&mut self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.fill,std::mem::take(&mut self.pending_points),work,&mut self.refused)?;}else if let Some(to)=point{let target=self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.fill.last_mut().ok_or_else(DocumentSceneError::held)?;if !paint_slot(target,self.input.limits.max_points,work,effect)?{return Ok(false);}self.account_point(to)?;paint_push(self.regions.as_mut().ok_or_else(DocumentSceneError::held)?.fill.last_mut().ok_or_else(DocumentSceneError::held)?,to,work,&mut self.refused)?;}self.at+=1;}else{self.phase="canonicalSourceCleanup";self.step_prepared=true;return Ok(false);}},
  "canonicalSourceCleanup"=>{self.raw_points=0;self.raw_contours=0;self.at=0;self.point=0;self.phase="contours";self.step_prepared=true;return Ok(false);},
  "cleanup"=>{self.phase="complete";self.step_prepared=true;return Ok(false);},"complete"=>return Ok(false),_=>return Err(DocumentSceneError::literal("Drawing scene paint phase is invalid")),}Ok(true)}
 pub fn settlement_pending(&self)->bool{match self.phase{"flattening"=>self.flatten.as_ref().is_some_and(PathFlattenJob::settlement_pending),"stroke"=>self.outline.as_ref().is_some_and(StrokeOutlineJob::settlement_pending),"canonicalizing"=>self.canonical.as_ref().is_some_and(BooleanJob::settlement_pending),"strokeCanonical"=>self.stroke_canonical.as_ref().is_some_and(StrokeCanonicalJob::settlement_pending),"contours" if self.style.is_none()=>true,"canonicalContours" if self.at>=self.canonical_segments.len()=>true,"lineAccount" if self.regions.as_ref().is_none_or(|regions|self.at>=regions.lines.len())=>true,"strokeAccount" if self.regions.as_ref().is_none_or(|regions|regions.stroke.get(self.at).is_none())=>true,"flattenCleanup"|"strokeCleanup"|"canonicalCleanup"|"canonicalSourceCleanup"|"cleanup"|"complete"=>true,_=>false}}
 pub fn advance(&mut self,items:usize,mut source:impl FnMut(usize)->Option<PathSegment>,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<PaintedPreparationProgress,DocumentSceneError>{self.last_turn_work=0;self.last_turn_semantic_work=0;if items==0||items as u128>9007199254740991{return Err("Invalid painted preparation work grant".into());}if self.cancelled{return Err("Painted preparation cancelled".into());}if let Some(error)=&self.failure{return Err(error.clone());}if !work.admits_absolute(self.pending){work.require_absolute(self.pending);return Ok(self.progress());}for _ in 0..items{if self.phase=="complete"{break;}let Some(root)=work.enter()else{break;};let before=work.receipt();let settling=self.failure_pending();self.child_cpu=0;self.child_semantic=0;self.step_prepared=false;let exhausted=self.work>=self.input.limits.max_work&&!settling&&!self.settlement_pending();let result=if exhausted{Err("drawing.operation.painted-preparation-exceeds-work-limit".into())}else{self.step(&mut source,work,effect)};let semantic=if settling||exhausted{0}else if self.child_semantic>0{self.child_semantic}else{u64::from(matches!(result,Ok(true))||result.is_err())};let cpu=self.child_cpu.max(u64::from(work.receipt()!=before||semantic>0||self.step_prepared||result.is_err()));if cpu>0{work.note_source(root);}work.exit();self.pending=work.next_demand();self.last_turn_work+=cpu;self.last_turn_semantic_work+=semantic;self.work+=semantic;if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}if work.blocked()||cpu==0{break;}}Ok(self.progress())}
 fn progress(&self)->PaintedPreparationProgress{PaintedPreparationProgress{phase:self.phase,work:self.work,done:self.phase=="complete"}}
 pub fn result(&self)->Result<&PaintedPathRegions,DocumentSceneError>{if self.cancelled{return Err("Painted preparation cancelled".into());}if let Some(error)=&self.failure{return Err(error.clone());}if self.phase!="complete"{return Err("Painted preparation incomplete".into());}Ok(self.regions.as_ref().ok_or_else(DocumentSceneError::held)?)}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn into_retirement(mut self)->(PaintedPreparationRetirement,Option<PaintedPathRegions>){let output=if self.phase=="complete"&&!self.cancelled&&self.failure.is_none(){self.regions.take()}else{None};self.cancelled=true;(PaintedPreparationRetirement::new(self),output)}

}
semio_framework_2d::physical_work_retirement!(PaintedPreparationRetirement,PaintedPathPrepareJob);
fn distance(p:Point,a:Point,b:Point)->f64{let dx=b[0]-a[0];let dy=b[1]-a[1];let length=dx.hypot(dy);let t=if length>0.0{(((p[0]-a[0])*dx+(p[1]-a[1])*dy)/length).clamp(0.0,length)}else{0.0};(p[0]-a[0]-if length>0.0{dx*t/length}else{0.0}).hypot(p[1]-a[1]-if length>0.0{dy*t/length}else{0.0})}
/// 🪪️ A fixed stamp identifies the exact immutable cache entry and its preparation precision.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PreparedRegionStamp{pub source:semio_s_artifact_draw_drawing_scene::identity::SceneIdentity,pub build:u64,pub entry:usize,pub flatness:f64}
impl PreparedRegionStamp{
 fn valid(self)->bool{self.source.matches(self.source)&&self.build!=0&&self.entry<1024&&precision(self.flatness)}
 fn matches(self,live:Self)->bool{self.valid()&&live.valid()&&self==live}
}
/// 🎯️ Only cursor metadata survives a turn; completed geometry is borrowed separately per grant.
pub struct PreparedRegionQueryJob{stamp:PreparedRegionStamp,point:Point,tolerance:f64,phase:&'static str,at:usize,edge:usize,pub work:u64,winding:i64,boundary:bool,contains:bool,cancelled:bool,failure:Option<&'static str>}
impl PreparedRegionQueryJob{
 pub fn new(stamp:PreparedRegionStamp,point:Point,tolerance:f64,required_flatness:f64)->Result<Self,DocumentSceneError>{if !stamp.valid()||!point.into_iter().all(valid)||!valid(tolerance)||tolerance<0.0||!precision(required_flatness){return Err("Invalid prepared region query contract".into());}if stamp.flatness>required_flatness{return Err("drawing.operation.prepared-region-precision-is-insufficient".into());}Ok(Self{stamp,point,tolerance,phase:"fill",at:0,edge:0,work:0,winding:0,boundary:false,contains:false,cancelled:false,failure:None})}
 fn authority(&self,live:PreparedRegionStamp)->Result<(),DocumentSceneError>{if self.cancelled{return Err("Prepared region query cancelled".into());}if let Some(error)=self.failure{return Err(error.into());}if !self.stamp.matches(live){return Err("Prepared region query authority changed".into());}Ok(())}
 fn line(&mut self,a:Point,b:Point){let p=self.point;let rounding=a.into_iter().chain(b).chain(p).fold(1.0_f64,|s,v|s.max(v.abs()))*f64::EPSILON*8.0;self.boundary|=distance(p,a,b)<=self.tolerance+rounding;if (a[1]<=p[1]&&b[1]>p[1])||(b[1]<=p[1]&&a[1]>p[1]){let t=(p[1]-a[1])/(b[1]-a[1]);if a[0]*(1.0-t)+b[0]*t>p[0]{self.winding+=if b[1]>a[1]{1}else{-1};}}}
 fn step(&mut self,regions:&PaintedPathRegions){if self.phase=="lines"{if self.at>=regions.lines.len(){self.phase="complete";}else if self.edge<regions.line_slots(self.at){if let Some(piece)=regions.line_piece(self.at,self.edge){let rounding=self.point.into_iter().fold(1.0_f64,|s,v|s.max(v.abs()))*f64::EPSILON*8.0;self.contains|=piece.covers(self.point,self.tolerance+rounding);}self.edge+=1;}else{self.at+=1;self.edge=0;}return;}let contours=if self.phase=="fill"{&regions.fill}else{&regions.stroke};if let Some(c)=contours.get(self.at){if self.edge<c.len(){self.line(c[self.edge],c[(self.edge+1)%c.len()]);self.edge+=1;}else{self.at+=1;self.edge=0;}}else if self.phase=="fill"{self.contains=self.boundary||if regions.fill_rule==FillRule::Evenodd{self.winding%2!=0}else{self.winding!=0};self.winding=0;self.boundary=false;self.at=0;self.edge=0;self.phase="stroke";}else{self.contains|=self.boundary||self.winding!=0;self.at=0;self.edge=0;self.phase=if regions.lines.is_empty(){"complete"}else{"lines"};}}
 pub fn advance(&mut self,regions:&PaintedPathRegions,live:PreparedRegionStamp,grant:usize)->Result<PreparedQueryProgress,DocumentSceneError>{if grant==0||grant as u128>9007199254740991{return Err("Invalid prepared query work grant".into());}self.authority(live).map_err(|error|{if !self.cancelled&&self.failure.is_none(){self.failure=Some("Prepared region query authority changed");}error})?;if regions.flatness!=self.stamp.flatness{let message="Prepared region cache precision changed";self.failure=Some(message);return Err(message.into());}for _ in 0..grant{if self.phase=="complete"{break;}self.step(regions);self.work+=1;}Ok(PreparedQueryProgress{phase:self.phase,work:self.work,done:self.phase=="complete"})}
 pub fn result(&self,live:PreparedRegionStamp)->Result<bool,DocumentSceneError>{self.authority(live)?;if self.phase!="complete"{return Err("Prepared region query incomplete".into());}Ok(self.contains)}
 pub fn cancel(&mut self){self.cancelled=true;}
}

#[path="📋️prepare/🦀️.rs"]
pub mod scene;
#[path="../../🧮️geometry/🎯️picking/🎨️paint/🦀️.rs"]
pub mod picking;
#[path="../../🧮️geometry/🎯️picking/〰️thick-line/🦀️.rs"]
pub mod thick_line;
#[path="../📍️placement/🦀️.rs"]
pub mod placement;
#[path="🪡️region-operations/🦀️.rs"]
pub mod region_operations;

#[cfg(test)]
#[path="🧪️tests/🖊️stroke/🦀️.rs"]
mod stroke_custody_tests;

#[cfg(test)]
extern crate self as semio_s_artifact_draw_drawing_scene_paint;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
