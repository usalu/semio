//! 📋️ Complete authored documents become private typed plans under work grants.
use semio_framework_value::paged::Utf8Text;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_job::{ClockStride,StepContext,OriginalWorkFailure};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, StrokeStyle, PathSegment};
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingSceneGroup, DrawingSceneEffect, DrawingSceneShadow};
use semio_s_artifact_draw_drawing_geometry::shape_path_segment;
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use crate::raster::{RasterSceneAsset, RasterSceneNode, RasterSceneContent, RasterSceneInput};
use crate::picture::{PicturePixels,ScenePicture};
use semio_framework_pixels::retirement::{PagedRasterLease,RasterLease};
use semio_s_artifact_draw_drawing_model::picture_pixels::{self,AssetPixelsJob};
use crate::retirement::ScenePlanCloseJob;
use semio_framework_2d::retirement::WorkRetirementProgress;
pub type DocumentSceneRetirementProgress=WorkRetirementProgress;
pub type DocumentVectorRetirementProgress=WorkRetirementProgress;
use std::{collections::VecDeque,sync::Arc};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor,arc_custody::ArcLease,controlled::ControlledRetirement};
use semio_framework_value::{OriginalRetirementPoll, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub struct OwnedTable<K:RetireOwned+Eq,V:RetireOwned>{values:Vec<(K,V)>,retired_keys:Vec<K>,retired_values:Vec<V>}
impl<K:RetireOwned+Eq,V:RetireOwned> OwnedTable<K,V>{
 pub fn new()->Self{Self{values:Vec::new(),retired_keys:Vec::new(),retired_values:Vec::new()}}
 pub fn get<Q:Eq+?Sized>(&self,key:&Q)->Option<&V>where K:std::borrow::Borrow<Q>{self.values.iter().find(|(id,_)|id.borrow()==key).map(|(_,value)|value)}
 pub fn contains_key<Q:Eq+?Sized>(&self,key:&Q)->bool where K:std::borrow::Borrow<Q>{self.get(key).is_some()}
 pub fn insert(&mut self,key:K,value:V){if let Some(at)=self.values.iter().position(|(id,_)|id==&key){self.retired_keys.push(key);self.retired_values.push(std::mem::replace(&mut self.values[at].1,value));}else{self.values.push((key,value));}}
 pub fn remove<Q:Eq+?Sized>(&mut self,key:&Q)->Option<V>where K:std::borrow::Borrow<Q>{let at=self.values.iter().position(|(id,_)|id.borrow()==key)?;let(key,value)=self.values.swap_remove(at);self.retired_keys.push(key);Some(value)}
}
impl<K:RetireOwned+Eq+std::borrow::Borrow<Q>,V:RetireOwned,Q:Eq+?Sized> std::ops::Index<&Q> for OwnedTable<K,V>{type Output=V;fn index(&self,key:&Q)->&V{self.get(key).expect("admitted scene key")}}
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub struct OwnedSet<T:RetireOwned+Eq>{values:Vec<T>,retired:Vec<T>,generations:Vec<Vec<T>>}
impl<T:RetireOwned+Eq> OwnedSet<T>{
 pub fn new()->Self{Self{values:Vec::new(),retired:Vec::new(),generations:Vec::new()}}
 pub fn contains(&self,value:&T)->bool{self.values.contains(value)}
 pub fn insert(&mut self,value:T)->bool{if self.contains(&value){self.retired.push(value);false}else{self.values.push(value);true}}
 pub fn remove(&mut self,value:&T)->bool{if let Some(at)=self.values.iter().position(|item|item==value){self.retired.push(self.values.swap_remove(at));true}else{false}}
 pub fn reset(&mut self){self.generations.push(std::mem::take(&mut self.values));}
}
#[path="🗂️id-order/🦀️.rs"]
pub mod id_order;
use id_order::IdOrder;
#[path="🧭️selection/🦀️.rs"]
pub mod selection;
pub use selection::{scene_selection_relation,SceneSelectionRelation};
#[derive(Clone,Copy,Debug)]
pub struct DocumentSceneLimits{pub max_nodes:usize,pub max_depth:usize,pub max_segments:usize,pub max_references:usize,pub max_source_bytes:usize,pub pictures:PicturePixels}
impl Default for DocumentSceneLimits{fn default()->Self{Self{max_nodes:1024,max_depth:32,max_segments:65536,max_references:32768,max_source_bytes:268439552,pictures:PicturePixels::Screen}}}
/// 🧵️ The baseline a prepared text follows: the referenced layer, its geometry in that layer's coordinates and the matrix into the text's coordinates, both filled by text resolution (empty while unresolved or when the layer is gone).
#[derive(Clone,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub struct SceneTextPath{pub layer_id:String,pub start_offset:f64,pub side:semio_s_artifact_draw_drawing_model::text_path::DrawingTextPathSide,pub matrix:[f64;6],pub segments:Vec<PathSegment>}
#[derive(Clone,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub enum DocumentSceneContent{
 Path{segments:Vec<PathSegment>,fill_rule:FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},
 Image{asset:String,width:f64,height:f64,crop:Option<[f64;4]>},Group{children:Vec<String>,isolation:bool},
 Text{content:String,x:f64,y:f64,size:f64,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily,typography:Option<semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography>,path:Option<SceneTextPath>,fill_rule:FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},
 Glyphs{content:String,x:f64,y:f64,size:f64,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily,typography:Option<semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography>,lines:Vec<[usize;2]>,path:Option<SceneTextPath>,segments:Vec<PathSegment>,fill_rule:FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},
 Boolean{operation:String,children:Vec<String>,reference_transform:[f64;6],fill_rule:FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},
 Trace{source:String,threshold:f64,simplify_epsilon:f64,fill_rule:FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},
}
impl DocumentSceneContent{
 fn paint(&mut self)->Option<(&mut Option<FillStyle>,&mut Option<StrokeStyle>)>{match self{Self::Path{fill,stroke,..}|Self::Glyphs{fill,stroke,..}|Self::Text{fill,stroke,..}|Self::Boolean{fill,stroke,..}|Self::Trace{fill,stroke,..}=>Some((fill,stroke)),_=>None}}
 fn children(&self)->&[String]{match self{Self::Group{children,..}|Self::Boolean{children,..}=>children,_=>&[]}}
 /// 🎨️ Optional fill and stroke paint in drawing order.
 pub fn paint_styles(&self)->[Option<&FillStyle>;2]{
  match self{
   Self::Path{fill,stroke,..}|Self::Glyphs{fill,stroke,..}|Self::Text{fill,stroke,..}|Self::Boolean{fill,stroke,..}|Self::Trace{fill,stroke,..}=>[fill.as_ref(),stroke.as_ref().and_then(|stroke|stroke.paint.as_ref())],
   _=>[None,None],
  }
 }
 /// 🧱️ Asset keys the fill and stroke patterns repeat.
 pub fn pattern_assets(&self)->[Option<&semio_framework_value::paged::PagedUtf8<{usize::MAX}>>;2]{
  self.paint_styles().map(|paint|match paint{Some(FillStyle::Pattern{asset,..})=>Some(asset),_=>None})
 }
}
#[derive(Clone,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub struct DocumentSceneNode{pub source_path:Vec<u16>,pub locked_ancestors:u32,pub id:String,pub groups:Vec<DrawingSceneGroup>,pub transform:[f64;6],pub opacity:f64,pub blend_mode:String,pub visible:bool,pub content:DocumentSceneContent}
#[derive(Clone,Debug,Default,semio_framework_value::RetireOwned)]
pub struct DocumentScenePlan{pub assets:Vec<RasterSceneAsset>,pub nodes:Vec<DocumentSceneNode>}
/// 🧭️ Validate the bounded authored address and the exact unsigned lock-mask width.
pub fn validate_scene_source_address(path:&[u16],locks:u32)->Result<(),DocumentSceneError>{if path.is_empty()||path.len()>32||locks.checked_shr(path.len()as u32).is_some_and(|bits|bits!=0){return Err(invalid("Invalid scene source ancestry"));}Ok(())}
#[derive(Clone,Debug)]
pub struct DocumentSceneProgress{pub phase:&'static str,pub layers:usize,pub assets:usize,pub segments:usize,pub references:usize,pub source_bytes:usize,pub work:u64,pub done:bool}
pub use semio_s_artifact_draw_drawing_scene_support::error::{DocumentSceneError, DocumentSceneMessage};

pub fn invalid(message:impl Into<DocumentSceneMessage>)->DocumentSceneError{DocumentSceneError::Invalid(message.into())}
fn coordinate(n:f64)->Result<f64,DocumentSceneError>{if n.is_finite()&&n.abs()<=1e9{Ok(n)}else{Err(invalid("Invalid authored scene coordinate"))}}
fn positive(n:f64)->Result<f64,DocumentSceneError>{coordinate(n)?;if n>0.0{Ok(n)}else{Err(invalid("Expected positive authored scene dimension"))}}
pub fn unit(n:f64)->Result<f64,DocumentSceneError>{if n.is_finite()&&(0.0..=1.0).contains(&n){Ok(n)}else{Err(invalid("Expected unit paint or opacity"))}}
pub fn id(s:&(impl Utf8Text + ?Sized))->Result<(),DocumentSceneError>{if s.text_bytes()>0&&s.text_bytes()<=4096{Ok(())}else{Err(invalid("Invalid scene identity"))}}
fn text_scalar(source:&(impl Utf8Text + ?Sized),chunk:&mut usize,offset:&mut usize)->Result<Option<char>,DocumentSceneError>{
 let value=source.text_chunk(*chunk).ok_or_else(||invalid("Captured scene source changed"))?;
 if *offset==value.len(){*chunk+=1;*offset=0;return Ok(None);}
 let character=value.get(*offset..).and_then(|tail|tail.chars().next()).ok_or_else(||invalid("Captured scene UTF8 cursor changed"))?;
 *offset+=character.len_utf8();Ok(Some(character))
}
fn color(c:[f64;4])->Result<[f64;4],DocumentSceneError>{for n in c{unit(n)?;}Ok(c)}
fn matrix(a:[f64;6],b:[f64;6])->Result<[f64;6],DocumentSceneError>{let mut m=semio_s_artifact_draw_drawing_geometry::multiply(a,b);for n in &mut m{coordinate(*n)?;if *n==0.0{*n=0.0;}}Ok(m)}
fn validate_segment(s:&PathSegment)->Result<(),DocumentSceneError>{let p=|v:[f64;2]|{coordinate(v[0])?;coordinate(v[1])?;Ok::<(),DocumentSceneError>(())};match s{PathSegment::Move{to}|PathSegment::Line{to}=>p(*to)?,PathSegment::Quad{ctrl,to}=>{p(*ctrl)?;p(*to)?},PathSegment::Cubic{ctrl1,ctrl2,to}=>{p(*ctrl1)?;p(*ctrl2)?;p(*to)?},PathSegment::Arc{rx,ry,rotation,to,..}=>{coordinate(*rx)?;coordinate(*ry)?;coordinate(*rotation)?;p(*to)?},PathSegment::Close=>{}}Ok(())}
/// 👁️ Scene preparation borrows actual root and asset owners separately in each turn.
pub trait DrawingSceneSource{
 fn root_count(&self)->usize;
 fn root(&self,index:usize)->Option<&DrawingLayerNode>;
 fn asset_count(&self)->usize;
 fn asset_at(&self,index:usize)->Option<(&dyn Utf8Text,&semio_s_artifact_draw_drawing_model::DrawingImageAsset)>;
 fn asset(&self,key:&str)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>;
 fn root_visible(&self,_index:usize)->bool{true}
 /// 🧭️ The index a root has in the complete document when this source shows only a subset of it.
 fn root_origin(&self,index:usize)->usize{index}
}
impl DrawingSceneSource for DrawingSnapshot{
 fn root_count(&self)->usize{self.layers.len()}
 fn root(&self,index:usize)->Option<&DrawingLayerNode>{self.layers.get(index)}
 fn asset_count(&self)->usize{self.assets.len()}
 fn asset_at(&self,index:usize)->Option<(&dyn Utf8Text,&semio_s_artifact_draw_drawing_model::DrawingImageAsset)>{self.assets.retained_entries().get(index).map(|(key,asset)|(key as &dyn Utf8Text,asset))}
 fn asset(&self,key:&str)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{self.assets.get(key)}
}
fn scene_layer_at<'d>(document:&'d impl DrawingSceneSource,path:&[usize])->Result<&'d DrawingLayerNode,DocumentSceneError>{let mut node=document.root(*path.first().ok_or_else(||invalid("Missing scene cursor path"))?).ok_or_else(||invalid("Captured scene root disappeared"))?;for at in &path[1..]{let DrawingLayerNode::Group(group)=node else{return Err(invalid("Captured scene group changed"));};node=group.children.get(*at).ok_or_else(||invalid("Captured scene layer disappeared"))?;}Ok(node)}
fn scene_layer_count(document:&impl DrawingSceneSource,path:&[usize])->Result<usize,DocumentSceneError>{if path.is_empty(){return Ok(document.root_count());}let DrawingLayerNode::Group(group)=scene_layer_at(document,path)? else{return Err(invalid("Captured scene group changed"));};Ok(group.children.len())}
fn scene_child_at<'d>(document:&'d impl DrawingSceneSource,path:&[usize],index:usize)->Result<&'d DrawingLayerNode,DocumentSceneError>{if path.is_empty(){return document.root(index).ok_or_else(||invalid("Captured scene root disappeared"));}let DrawingLayerNode::Group(group)=scene_layer_at(document,path)? else{return Err(invalid("Captured scene group changed"));};group.children.get(index).ok_or_else(||invalid("Captured scene layer disappeared"))}
fn scene_source_key(key:&dyn Utf8Text)->Result<String,DocumentSceneError>{id(key)?;let mut result=String::with_capacity(key.text_bytes());for at in 0..key.text_chunk_count(){result.push_str(key.text_chunk(at).ok_or_else(||invalid("Captured asset key changed"))?);}Ok(result)}
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub struct Frame{path:[usize;32],depth:usize,at:usize,matrix:[f64;6],visible:bool,locks:u32,groups:[usize;32],group_count:usize,mask:usize,luminance:bool,clip_mask:bool,clip:bool}
impl Frame{const EMPTY:Self=Self{path:[0;32],depth:0,at:0,matrix:[1.0,0.0,0.0,1.0,0.0,0.0],visible:true,locks:0,groups:[0;32],group_count:0,mask:usize::MAX,luminance:false,clip_mask:false,clip:false};}
/// 🎭️ A scope entry is the node index of its group; these bits turn it into the mask scope of that group.
const MASK_SCOPE:usize=1<<30;
const LUMINANCE_SCOPE:usize=1<<29;
const EFFECT_SCOPE:usize=1<<28;
const LEAF_SCOPE:usize=1<<27;
const SCOPE_INDEX:usize=LEAF_SCOPE-1;
/// ✨️ A layer's blur and shadow in document units: the offset follows the linear part of its world matrix, deviations its mean scale.
fn scene_effect(layer:&DrawingLayerNode,m:[f64;6])->Option<DrawingSceneEffect>{effect_in_document_units(layer_base(layer).attributes.compositing.as_ref()?,m)}
/// ✨️ The scope effect of a compositing facet under a layer's world matrix.
pub fn effect_in_document_units(facet:&semio_s_artifact_draw_drawing_model::compositing::DrawingCompositing,m:[f64;6])->Option<DrawingSceneEffect>{
 let blur=facet.blur.unwrap_or(0.0);if blur==0.0&&facet.shadow.is_none(){return None;}
 let scale=(m[0]*m[3]-m[1]*m[2]).abs().sqrt();let deviation=|value:f64|(value*scale).min(4096.0);
 Some(DrawingSceneEffect{blur:deviation(blur),shadow:facet.shadow.as_ref().map(|shadow|DrawingSceneShadow{dx:m[0]*shadow.dx+m[2]*shadow.dy,dy:m[1]*shadow.dx+m[3]*shadow.dy,blur:deviation(shadow.blur),color:shadow.color})})
}
/// ✨️ Brings a scope effect into output pixels: offsets follow each axis, deviations the mean scale.
pub fn scale_effect(effect:&mut DrawingSceneEffect,x:f64,y:f64){
 let mean=(x*y).sqrt();effect.blur=(effect.blur*mean).min(4096.0);
 if let Some(shadow)=&mut effect.shadow{shadow.dx*=x;shadow.dy*=y;shadow.blur=(shadow.blur*mean).min(4096.0);}
}
/// ✨️ Whether a layer authors a blur or a drop shadow.
fn has_effect(layer:&DrawingLayerNode)->bool{scene_effect(layer,[1.0,0.0,0.0,1.0,0.0,0.0]).is_some()}
/// 🎭️ Traversal order of a masked group: its mask source is visited last, so it composites over the finished content.
fn mask_order(position:usize,mask:usize,count:usize)->usize{if mask==usize::MAX||position<mask{position}else if position+1<count{position+1}else{mask}}
/// 🗂️ Bounded ordinals whose pictures need screen detail.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RasterDetailSelection([u64;16]);
impl RasterDetailSelection{
 pub const fn empty()->Self{Self([0;16])}
 pub fn insert(&mut self,ordinal:usize)->bool{if ordinal>=1024{return false}self.0[ordinal/64]|=1u64<<(ordinal%64);true}
 pub fn contains(self,ordinal:usize)->bool{ordinal<1024&&(self.0[ordinal/64]&(1u64<<(ordinal%64)))!=0}
 pub fn covers(self,other:Self)->bool{self.0.iter().zip(other.0).all(|(left,right)|*left&right==right)}
 pub fn union(mut self,other:Self)->Self{for(left,right)in self.0.iter_mut().zip(other.0){*left|=right}self}
}
/// 🧮️ Immutable, same-snapshot baseline held by the caller for every refinement turn.
#[derive(Clone,Copy)]
pub struct RasterRefinementBudget<'a>{pub baseline:&'a [RasterSceneAsset],pub additional_bytes:usize,pub selection:Option<RasterDetailSelection>}

/// 🧵️ Retains only the output payloads admitted by the original work ledger.
pub struct DocumentSceneCursor{
 pub limits:DocumentSceneLimits,pub frames:[Frame;33],pub frame_count:usize,pub path:[usize;32],pub depth:usize,pub parent:Frame,pub node:Option<DocumentSceneNode>,pub plan:DocumentScenePlan,pub output_taken:bool,
 asset_integrity:picture_pixels::AssetIntegrityCursor,pub asset_samples:semio_framework_pixels::PagedRaster,pub pending_asset:Option<RasterSceneAsset>,pub picture:Option<Arc<ScenePicture>>,pub picture_job:Option<AssetPixelsJob>,pub spent_jobs:Vec<AssetPixelsJob>,pub decoded:Option<RasterLease>,pub ready:Option<PagedRasterLease>,pub raster_only:bool,pub baseline_pictures:PicturePixels,pub traced:bool,pub composited:bool,pub asset_id:String,pub reference:String,pub group:Option<DrawingSceneGroup>,pub asset_char:usize,pub text_chunk:usize,
 pub phase:&'static str,pub layers:usize,pub assets:usize,pub segments:usize,pub references:usize,pub source_bytes:usize,pub additional_source_bytes:usize,pub refinement_binding:Option<Option<(usize,usize,usize,Option<RasterDetailSelection>)>>,pub work:u64,pub last_turn_work:u64,pub last_turn_semantic_work:u64,pub step_work:u64,pub pending:semio_framework_value::RetirementDemand,
 pub at:usize,pub stroke_at:usize,pub paint_at:usize,pub text_at:usize,pub text_chars:usize,pub text_chunk_offset:usize,pub group_at:usize,
 pub validate_at:usize,pub ref_at:usize,pub cycle_at:usize,pub graph:[(usize,usize);1024],pub graph_len:usize,pub visited:[bool;1024],pub visiting:[bool;1024],pub order:IdOrder,pub cancelled:bool,pub failure:Option<DocumentSceneError>,
}
type PaintStops=semio_framework_value_persistent::list::PagedList<semio_s_artifact_draw_drawing_model::GradientStop,{usize::MAX}>;
fn paint_stops(paint:&FillStyle)->Option<&PaintStops>{match paint{FillStyle::LinearGradient{stops,..}|FillStyle::RadialGradient{stops,..}|FillStyle::ConicGradient{stops,..}=>Some(stops),_=>None}}
fn paint_stops_mut(paint:&mut FillStyle)->Option<&mut PaintStops>{match paint{FillStyle::LinearGradient{stops,..}|FillStyle::RadialGradient{stops,..}|FillStyle::ConicGradient{stops,..}=>Some(stops),_=>None}}
/// 🎨️ The validated paint without its stops, which prepare copies one per turn.
fn paint_head(source:&FillStyle)->Result<FillStyle,DocumentSceneError>{
 if paint_stops(source).is_some_and(|stops|stops.is_empty()||stops.len()>64){return Err(preparation_invalid("Invalid scene gradient stops"));}
 Ok(match source{
  FillStyle::Solid{color:c}=>FillStyle::Solid{color:color(*c)?},
  FillStyle::LinearGradient{x1,y1,x2,y2,..}=>FillStyle::LinearGradient{x1:coordinate(*x1)?,y1:coordinate(*y1)?,x2:coordinate(*x2)?,y2:coordinate(*y2)?,stops:Default::default()},
  FillStyle::RadialGradient{cx,cy,r,..}=>FillStyle::RadialGradient{cx:coordinate(*cx)?,cy:coordinate(*cy)?,r:positive(*r)?,stops:Default::default()},
  FillStyle::ConicGradient{cx,cy,angle,..}=>FillStyle::ConicGradient{cx:coordinate(*cx)?,cy:coordinate(*cy)?,angle:coordinate(*angle)?,stops:Default::default()},
  FillStyle::Pattern{asset,width,height,transform,opacity}=>{for n in transform{coordinate(*n)?;}FillStyle::Pattern{asset:asset.clone(),width:positive(*width)?,height:positive(*height)?,transform:*transform,opacity:opacity.map(unit).transpose()?}},
 })
}
fn preparation_invalid(message:&'static str)->DocumentSceneError{DocumentSceneError::literal(message)}
pub fn close_progress(poll: OriginalRetirementPoll, complete: bool) -> OriginalRetirementPoll {
    match poll {
        RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result: turn.result.map(|step| {
                let progress = step.progress();
                if complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }
            }),
            work: turn.work,
        }),
        pending => pending,
    }
}

/// 🧮️ The most producer units one original effect batches: the most declared work units a calibrated clock stride answers from one reading, so a batch never outruns the deadline sampling.
pub const SCENE_BATCH_UNITS: usize = ClockStride::MAXIMUM_STRIDE as usize;

/// 🧩️ One producer unit: its result, the CPU and semantic work it reported, and whether the batch must stop after it.
pub struct SceneUnit<P> {
    pub result: Result<P, DocumentSceneError>,
    pub cpu: u64,
    pub semantic: u64,
    pub stop: bool,
}

impl<P> SceneUnit<P> {
    /// 🧩️ Stops after the unit when it failed or `done` accepts its progress.
    pub fn new(result: Result<P, DocumentSceneError>, cpu: u64, semantic: u64, done: impl FnOnce(&P) -> bool) -> Self {
        let stop = result.as_ref().map_or(true, done);
        Self { result, cpu, semantic, stop }
    }
}

/// 🧾️ One batched scene turn: the settled result and the exact work it spent.
pub struct SceneTurn<P> {
    pub result: Result<P, OriginalWorkFailure<DocumentSceneError>>,
    pub cpu: u64,
    pub semantic: u64,
}

impl<P> SceneTurn<P> {
    /// 🧾️ Publishes the spent work to the producer's turn counters and yields the result.
    pub fn settle(self, cpu: &mut u64, semantic: &mut u64) -> Result<P, OriginalWorkFailure<DocumentSceneError>> {
        *cpu = self.cpu;
        *semantic = self.semantic;
        self.result
    }
}

/// 🎟️ Applies one scene producer turn under the caller's issued allocation and work authority: one original effect and one receipt fold batch as many units as the fuel, the clock stride and the deadline admit.
pub fn advance_original_scene<P>(
    cx: &mut StepContext<'_>,
    idle: P,
    mut run: impl FnMut(&mut RetainedWorkLedger, &mut RetainedAllocationEffect<'_>) -> SceneUnit<P>,
) -> SceneTurn<P> {
    if let Err(error) = OriginalWorkFailure::qualify(cx) {
        return SceneTurn { result: Err(error), cpu: 0, semantic: 0 };
    }
    let grant = cx.retained_grant();
    let fuel = cx.fuel_remaining();
    let mut work = RetainedWorkLedger::new(grant);
    let mut idle = Some(idle);
    let mut turn = None;
    let effect = if cx.is_cancelled() {
        turn = Some((Err(DocumentSceneError::Cancelled), 0, 0));
        Ok(None)
    } else if cx.should_yield() {
        Ok(None)
    } else {
        cx.with_original_effect(grant, |cx, effect| {
            let (mut cpu, mut semantic) = (0u64, 0u64);
            let mut result = Ok(idle.take().expect("idle progress is taken once"));
            for _ in 0..SCENE_BATCH_UNITS {
                if cx.is_cancelled() {
                    result = Err(DocumentSceneError::Cancelled);
                    break;
                }
                if cpu >= fuel || cx.should_yield() || effect.actual().is_some() {
                    break;
                }
                let before = work.receipt();
                let performed = effect.performed_work();
                let remaining = work.remaining();
                let unit = run(&mut work, &mut effect.nested_within(remaining, fuel - cpu));
                let spent = unit.cpu.max(u64::try_from(effect.performed_work() - performed).unwrap_or(u64::MAX));
                semantic = semantic.saturating_add(unit.semantic);
                cpu = cpu.saturating_add(spent);
                let mut clock = cx.clock_stride();
                clock.note_work(spent);
                cx.restore_clock_stride(clock);
                result = unit.result;
                if result.is_err() || unit.stop || work.blocked() || spent == 0 && before == work.receipt() {
                    break;
                }
            }
            turn = Some((result, cpu, semantic));
        })
    };
    let (result, cpu, semantic) = turn.unwrap_or_else(|| (Ok(idle.take().expect("idle progress is taken once")), 0, 0));
    let refusal = effect.err();
    let result = match result {
        Ok(progress) => OriginalWorkFailure::fold_effect(cx, None, work.receipt(), cpu, refusal).map(|()| progress),
        Err(error) => Err(OriginalWorkFailure::fold_effect(cx, Some(error), work.receipt(), cpu, refusal).expect_err("an original scene failure remains owned")),
    };
    SceneTurn { result, cpu, semantic }
}

fn scene_vector_slot<T>(values:&mut Vec<T>,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{
 let target=if values.len()==values.capacity(){values.capacity().checked_mul(2).unwrap_or(usize::MAX).max(16)}else{values.len()+1};if !work.reserve_vec(values,target,effect.actual()).map_err(preparation_invalid)?{return Ok(false);}work.vec_slot(values).map_err(preparation_invalid)
}
fn scene_text_copy(source:&(impl Utf8Text+?Sized),target:&mut String,chunk:&mut usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,bool),DocumentSceneError>{
 if !work.reserve_string(target,source.text_bytes(),effect.actual()).map_err(preparation_invalid)?{if target.capacity()>=source.text_bytes(){work.require_child(semio_framework_value::RetirementDemand{copy_bytes:source.text_chunk(*chunk).map_or(0,str::len),depth:1,..Default::default()}).map_err(preparation_invalid)?;}return Ok((false,false));}
 if let Some(part)=source.text_chunk(*chunk){if !work.string_push(target,part).map_err(preparation_invalid)?{return Ok((false,false));}*chunk+=1;return Ok((false,true));}Ok((true,false))
}
/// 🧵️ Appends a scope suffix under the same funded string growth as a copy.
fn scene_text_append(target:&mut String,suffix:&str,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{
 if !work.reserve_string(target,target.len()+suffix.len(),effect.actual()).map_err(preparation_invalid)?{return Ok(false);}work.string_push(target,suffix).map_err(preparation_invalid)
}
impl DocumentSceneCursor{
 pub fn new(document:&impl DrawingSceneSource,limits:DocumentSceneLimits)->Result<Self,DocumentSceneError>{Self::construct(document,limits,false,false,PicturePixels::Screen)}
 /// 🖼️ Prepares a captured catalogue using its exact baseline trace and screen policies.
 pub fn new_rasters(document:&impl DrawingSceneSource,limits:DocumentSceneLimits,traced:bool,baseline_pictures:PicturePixels)->Result<Self,DocumentSceneError>{
  if !matches!(limits.pictures,PicturePixels::Screen|PicturePixels::ScreenSide(_))||!matches!(baseline_pictures,PicturePixels::Screen|PicturePixels::ScreenSide(_)){return Err(preparation_invalid("Raster-only preparation needs screen tiers"))}Self::construct(document,limits,true,traced,baseline_pictures)
 }
 fn construct(document:&impl DrawingSceneSource,limits:DocumentSceneLimits,raster_only:bool,traced:bool,baseline_pictures:PicturePixels)->Result<Self,DocumentSceneError>{
  if !(1..=1024).contains(&limits.max_nodes)||!(1..=32).contains(&limits.max_depth)||!(1..=65536).contains(&limits.max_segments)||!(1..=32768).contains(&limits.max_references)||!(1..=268439552).contains(&limits.max_source_bytes)||!raster_only&&document.root_count()>limits.max_nodes||document.asset_count()>1024{return Err(preparation_invalid("Invalid scene preparation limits or document"));}
  Ok(Self{limits,frames:[Frame::EMPTY;33],frame_count:usize::from(!raster_only),path:[0;32],depth:0,parent:Frame::EMPTY,node:None,plan:DocumentScenePlan::default(),output_taken:false,asset_integrity:Default::default(),asset_samples:semio_framework_pixels::PagedRaster::default(),pending_asset:None,picture:None,picture_job:None,spent_jobs:Vec::new(),decoded:None,ready:None,raster_only,baseline_pictures,traced,composited:false,asset_id:String::new(),reference:String::new(),group:None,asset_char:0,text_chunk:0,phase:if raster_only{"assets"}else{"layers"},layers:0,assets:0,segments:0,references:0,source_bytes:0,additional_source_bytes:0,refinement_binding:None,work:0,last_turn_work:0,last_turn_semantic_work:0,step_work:0,pending:semio_framework_value::RetirementDemand{depth:1,..Default::default()},at:0,stroke_at:0,paint_at:0,text_at:0,text_chars:0,text_chunk_offset:0,group_at:0,validate_at:0,ref_at:0,cycle_at:0,graph:[(0,0);1024],graph_len:0,visited:[false;1024],visiting:[false;1024],order:IdOrder::EMPTY,cancelled:false,failure:None})
 }
 fn layer<'d>(&self,document:&'d impl DrawingSceneSource)->Result<&'d DrawingLayerNode,DocumentSceneError>{scene_layer_at(document,&self.path[..self.depth])}
 fn transition(&mut self,phase:&'static str){self.phase=phase;self.text_chunk=0;}
 /// 📏️ Traced documents decode their pictures whole: a trace reads the authored pixels.
 fn picture_side(&self,refinement:Option<RasterRefinementBudget<'_>>)->Option<u32>{if self.traced{return None}let pictures=if refinement.and_then(|budget|budget.selection).is_some_and(|selection|!selection.contains(self.assets))&&matches!(self.limits.pictures,PicturePixels::Screen|PicturePixels::ScreenSide(_)){PicturePixels::Screen}else{self.limits.pictures};self.picture.as_ref().and_then(|picture|pictures.side_for(picture))}
 /// 📨️ A passed-on file is not decoded, unless a trace reads it or a page has to paint it into an effect or a mask.
 fn passes(&self,picture:&ScenePicture)->bool{!self.traced&&!(self.composited&&self.limits.pictures==PicturePixels::PageFiles)&&self.limits.pictures.passes(picture)}
 /// ⚖️ Counts the decoded bytes of one kept raster against the plan's bound.
 fn charge(&mut self,bytes:usize,refinement:Option<RasterRefinementBudget<'_>>,shared:bool)->Result<(),DocumentSceneError>{let additional=if shared{0}else{bytes};if bytes>self.limits.max_source_bytes.saturating_sub(self.source_bytes)||refinement.is_some_and(|budget|additional>budget.additional_bytes.saturating_sub(self.additional_source_bytes)){return Err(preparation_invalid("Invalid intrinsic image extent or sample byte limit"));}self.source_bytes+=bytes;self.additional_source_bytes+=additional;Ok(())}
 fn begin(&mut self,document:&impl DrawingSceneSource)->Result<(),DocumentSceneError>{
  let layer=self.layer(document)?;let b=layer_base(layer);id(&b.id)?;
  if self.layers>=self.limits.max_nodes{return Err(preparation_invalid("Duplicate scene identity or layer limit"));}
  for n in [b.transform.x,b.transform.y,b.transform.scale_x,b.transform.scale_y,b.transform.shear,b.transform.rotation]{coordinate(n)?;}
  let transform=matrix(self.parent.matrix,drawing_transform_to_matrix(&b.transform))?;let opacity=unit(b.opacity)?;
  if !semio_s_artifact_draw_drawing_model::DRAWING_BLEND_MODES.iter().any(|mode|b.blend_mode.eq_str(mode)){return Err(preparation_invalid("Invalid authored scene blend"));}
  let rule=b.attributes.fill_rule.clone();let content=match layer{
   DrawingLayerNode::Path(_)|DrawingLayerNode::Shape(_)=>DocumentSceneContent::Path{segments:Vec::new(),fill_rule:rule,fill:None,stroke:None},
   DrawingLayerNode::Image(v)=>{id(&v.image_key)?;DocumentSceneContent::Image{asset:String::new(),width:positive(v.width)?,height:positive(v.height)?,crop:v.crop.map(|crop|crop.rectangle())}},
   DrawingLayerNode::Group(v)=>{if v.children.len()>1024{return Err(preparation_invalid("Invalid scene group"));}DocumentSceneContent::Group{children:Vec::new(),isolation:v.isolation}},
   DrawingLayerNode::Text(v)=>{if v.content.len()>262144{return Err(preparation_invalid("Scene text exceeds limit"));}let path=match &v.path{Some(path)=>{id(&path.layer_id)?;Some(SceneTextPath{layer_id:String::new(),start_offset:coordinate(path.start_offset)?,side:path.side,matrix:[1.0,0.0,0.0,1.0,0.0,0.0],segments:Vec::new()})},None=>None};DocumentSceneContent::Text{content:String::new(),x:coordinate(v.x)?,y:coordinate(v.y)?,size:positive(v.size)?,font_family:v.font_family,typography:v.typography,path,fill_rule:rule,fill:None,stroke:None}},
   DrawingLayerNode::Boolean(v)=>{if !semio_s_artifact_draw_drawing_model::DRAWING_BOOLEAN_OPERATIONS.iter().any(|operation|v.operation.eq_str(operation))||v.children.len()>1024{return Err(preparation_invalid("Invalid boolean scene work"));}DocumentSceneContent::Boolean{operation:String::new(),children:Vec::new(),reference_transform:self.parent.matrix,fill_rule:rule,fill:None,stroke:None}},
   DrawingLayerNode::Trace(v)=>{id(&v.source_key)?;self.traced=true;let epsilon=coordinate(v.params.simplify_epsilon)?;if epsilon<0.0{return Err(preparation_invalid("Invalid trace epsilon"));}DocumentSceneContent::Trace{source:String::new(),threshold:unit(v.params.threshold)?,simplify_epsilon:epsilon,fill_rule:rule,fill:None,stroke:None}},
  };
  self.node=Some(DocumentSceneNode{source_path:Vec::new(),locked_ancestors:self.parent.locks|if b.locked{1u32<<(self.depth-1)}else{0},id:String::new(),groups:Vec::new(),transform,opacity,blend_mode:String::new(),visible:self.parent.visible&&b.visible,content});self.layers+=1;self.at=0;self.stroke_at=0;self.paint_at=0;self.text_at=0;self.text_chars=0;self.text_chunk_offset=0;self.group_at=0;self.transition("nodeIdentity");Ok(())
 }
 fn step(&mut self,document:&impl DrawingSceneSource,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<bool,DocumentSceneError>{
  match self.phase{
   "assets"=>{
    let Some((key,asset))=document.asset_at(self.assets)else{if work.can_step(){self.transition("validation");}return Ok(true);};
    id(key)?;let(complete,semantic)=scene_text_copy(key,&mut self.asset_id,&mut self.text_chunk,work,effect)?;if !complete{return Ok(semantic);}
    let Some(verified)=self.asset_integrity.verified(asset) else {
     let bytes=2*std::mem::size_of::<picture_pixels::AssetIntegrityCursor>()+picture_pixels::AssetIntegrityCursor::STEP_BYTES+64;
     if !work.copy_bytes(bytes){return Ok(false);}
     if self.asset_integrity.step(asset)==Some(false){return Err(preparation_invalid("Drawing image content hash does not match"));}
     return Ok(true);
    };
    if self.raster_only{
     let original=refinement.and_then(|budget|budget.baseline.get(self.assets)).ok_or_else(||preparation_invalid("Raster baseline asset missing"))?;
     let held=original.picture.as_ref().ok_or_else(||preparation_invalid("Raster baseline picture missing"))?;
     if original.id!=self.asset_id||[held.width,held.height]!=[asset.width,asset.height]||!asset.media_type.eq_str(held.media_type)||!held.matches_original(&verified){return Err(preparation_invalid("Raster baseline asset changed"))}
     let bytes=std::mem::size_of::<Option<Arc<ScenePicture>>>()+std::mem::size_of::<Option<PagedRasterLease>>()+5*std::mem::size_of::<usize>();
     if !work.copy_bytes(bytes){return Ok(false)}
     self.picture=Some(Arc::clone(held));let side=self.picture_side(refinement);
     let baseline_side=if self.traced{None}else{self.baseline_pictures.side_for(held)};
     if side==baseline_side{self.charge(original.image.samples.len().saturating_mul(4),refinement,true)?;self.ready=Some(PagedRasterLease(Arc::clone(&original.image)));self.transition("publish");return Ok(true)}
    }else{self.picture=Some(ScenePicture::of(&verified,self.limits.pictures).map_err(|fault|preparation_invalid(fault.code()))?);}
    let passed=self.passes(self.picture.as_ref().ok_or_else(DocumentSceneError::held)?);let side=self.picture_side(refinement);
    if passed{self.transition("publish");return Ok(true);}
    match picture_pixels::cached_pages(&verified,side){
     Some(raster)=>{let shared=refinement.and_then(|budget|budget.baseline.get(self.assets)).is_some_and(|asset|asset.id==self.asset_id&&Arc::ptr_eq(&asset.image,&raster));self.charge(raster.samples.len().saturating_mul(4),refinement,shared)?;self.ready=Some(PagedRasterLease(raster));self.transition("publish");},
     None=>{self.picture_job=Some(AssetPixelsJob::new(asset,side).map_err(|fault|preparation_invalid(fault.code()))?);self.transition("pixels");}
    }
   },
   "pixels"=>{
    let job=self.picture_job.as_mut().ok_or_else(DocumentSceneError::held)?;
    if let Some(image)=job.result(){
     if image.pixels.len()>self.limits.max_source_bytes.saturating_sub(self.source_bytes)||refinement.is_some_and(|budget|image.pixels.len()>budget.additional_bytes.saturating_sub(self.additional_source_bytes)){return Err(preparation_invalid("Invalid intrinsic image extent or sample byte limit"));}
     if !scene_vector_slot(&mut self.spent_jobs,work,effect)?{return Ok(false);}
     if let Some(job)=self.picture_job.take(){if let Err((error,job))=work.vec_push(&mut self.spent_jobs,job){self.picture_job=Some(job);return Err(preparation_invalid(error))}}
     self.asset_samples.width=image.width;self.asset_samples.height=image.height;self.decoded=Some(RasterLease(image));self.asset_char=0;self.transition("samples");
    }else{
     let grant=work.child_grant();let fault=|fault:picture_pixels::PictureFault|preparation_invalid(fault.code());
     let demand=semio_framework_value::RetirementDemand{copy_bytes:job.next_copy_byte_demand().map_err(fault)?,capacity_bytes:job.next_capacity_byte_demand().map_err(fault)?,depth:job.next_depth_demand().map_err(fault)?,..Default::default()};
     if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){work.require_child(demand).map_err(preparation_invalid)?;return Ok(false);}
     let maximum=effect.remaining_work_units().map_err(|_|preparation_invalid("Scene picture work refused"))?;
     let(_,progress)=job.advance(&mut effect.reborrow(grant,maximum).map_err(|_|preparation_invalid("Scene picture effect refused"))?).map_err(fault)?;
     work.consume_child(progress).map_err(preparation_invalid)?;
    }
   },
   "samples"=>{
    let image=self.decoded.as_ref().ok_or_else(DocumentSceneError::held)?;
    if let Some(sample)=image.pixels.get(self.asset_char*4..self.asset_char*4+4).and_then(|sample|<[u8;4]>::try_from(sample).ok()){if !work.slot(&mut self.asset_samples.samples,effect).map_err(|_|preparation_invalid("Scene sample page admission failed"))?{return Ok(false);}work.push(&mut self.asset_samples.samples,sample).map_err(|_|preparation_invalid("Scene sample page placement failed"))?;self.asset_char+=1;self.source_bytes+=4;self.additional_source_bytes+=4;return Ok(true);}
    if !work.arc_ready::<semio_framework_pixels::PagedRaster>().map_err(preparation_invalid)?{return Ok(false);}
    let image=match work.arc_new(std::mem::take(&mut self.asset_samples),effect.actual()){Ok(image)=>image,Err((error,raster))=>{self.asset_samples=raster;return Err(preparation_invalid(error))}};
    let (_,asset)=document.asset_at(self.assets).ok_or_else(||preparation_invalid("Captured scene asset disappeared"))?;
    let verified=self.asset_integrity.verified(asset).ok_or_else(||preparation_invalid("Captured scene asset changed"))?;
    picture_pixels::keep_pages(&verified,self.picture_side(refinement),&image);self.decoded=None;self.ready=Some(PagedRasterLease(image));self.transition("publish");
   },
   "publish"=>{
    if !scene_vector_slot(&mut self.plan.assets,work,effect)?||self.ready.is_none()&&!work.arc_ready::<semio_framework_pixels::PagedRaster>().map_err(preparation_invalid)?{return Ok(false);}
    let image=match self.ready.take(){Some(lease)=>lease.0,None=>work.arc_new(semio_framework_pixels::PagedRaster::default(),effect.actual()).map_err(|(error,_)|preparation_invalid(error))?};
    if let Err((error,asset))=work.vec_push(&mut self.plan.assets,RasterSceneAsset{id:std::mem::take(&mut self.asset_id),image,picture:self.picture.take()}){self.pending_asset=Some(asset);return Err(preparation_invalid(error))}self.assets+=1;self.asset_integrity=Default::default();self.transition("assets");
   },
   "layers"=>{
    if self.frame_count==0{if work.can_step(){self.transition("assets");}return Ok(true);}
    let f=self.frames[self.frame_count-1];let count=scene_layer_count(document,&f.path[..f.depth])?;
    if f.at==count{if work.can_step(){self.frame_count-=1;}return Ok(true);}
    if f.depth>=self.limits.max_depth{return Err(preparation_invalid("Scene depth limit exceeded"));}
    if !work.can_step(){return Ok(false);}
    let index=mask_order(f.at,f.mask,count);self.parent=f;self.path=f.path;self.path[f.depth]=index;self.depth=f.depth+1;self.frames[self.frame_count-1].at+=1;
    if index==f.mask{let mut kept=f.group_count;if kept>0&&f.groups[kept-1]&EFFECT_SCOPE!=0{kept-=1;}if kept==f.groups.len(){return Err(preparation_invalid("Scene depth limit exceeded"));}self.parent.groups[kept]=f.groups[kept-1]|MASK_SCOPE|if f.luminance{LUMINANCE_SCOPE}else{0};self.parent.group_count=kept+1;self.parent.clip|=f.clip_mask;}
     if !self.parent.clip{let layer=scene_layer_at(document,&self.path[..self.depth])?;if !matches!(layer,DrawingLayerNode::Group(_))&&has_effect(layer){if self.parent.group_count==self.parent.groups.len(){return Err(preparation_invalid("Scene depth limit exceeded"));}self.parent.groups[self.parent.group_count]=EFFECT_SCOPE|LEAF_SCOPE;self.parent.group_count+=1;}}
    if self.depth==1{self.parent.visible&=document.root_visible(f.at);}
    self.begin(document)?;
   },
   "nodeIdentity"|"nodeBlend"|"nodeContent"=>{
    let layer=self.layer(document)?;let b=layer_base(layer);let node=self.node.as_mut().ok_or_else(DocumentSceneError::held)?;let phase=self.phase;
    let(complete,semantic)=match phase{
     "nodeIdentity"=>scene_text_copy(&b.id,&mut node.id,&mut self.text_chunk,work,effect)?,
     "nodeBlend"=>scene_text_copy(&b.blend_mode,&mut node.blend_mode,&mut self.text_chunk,work,effect)?,
     _=>match (layer,&mut node.content){(DrawingLayerNode::Image(v),DocumentSceneContent::Image{asset,..})=>scene_text_copy(&v.image_key,asset,&mut self.text_chunk,work,effect)?,(DrawingLayerNode::Boolean(v),DocumentSceneContent::Boolean{operation,..})=>scene_text_copy(&v.operation,operation,&mut self.text_chunk,work,effect)?,(DrawingLayerNode::Trace(v),DocumentSceneContent::Trace{source,..})=>scene_text_copy(&v.source_key,source,&mut self.text_chunk,work,effect)?,(DrawingLayerNode::Text(v),DocumentSceneContent::Text{path:Some(target),..})=>match &v.path{Some(source)=>scene_text_copy(&source.layer_id,&mut target.layer_id,&mut self.text_chunk,work,effect)?,None=>(true,false)},_=>(true,false)}
    };if !complete{return Ok(semantic);}if complete&&work.can_step(){self.transition(match phase{"nodeIdentity"=>"nodeBlend","nodeBlend"=>"nodeContent",_=>"nodeAddress"});}
   },
   "nodeAddress"=>{
    let node=self.node.as_mut().ok_or_else(DocumentSceneError::held)?;if let Some(index)=self.path.get(node.source_path.len()).filter(|_|node.source_path.len()<self.depth).map(|index|if node.source_path.is_empty(){document.root_origin(*index)}else{*index}){let value=u16::try_from(index).map_err(|_|preparation_invalid("Scene source index exceeds limit"))?;if !scene_vector_slot(&mut node.source_path,work,effect)?{return Ok(false);}work.vec_push(&mut node.source_path,value).map_err(|(error,_)|preparation_invalid(error))?;}else if work.can_step(){self.transition("nodeGroups");}
   },
   "nodeGroups"=>{
    if self.group_at==self.parent.group_count{if work.can_step(){self.transition("paint");}return Ok(true);}
    if self.group.is_none(){if !work.can_step(){return Ok(false);}let scope=self.parent.groups[self.group_at];let(opacity,effect)=if scope&LEAF_SCOPE!=0{let node=self.node.as_ref().ok_or_else(DocumentSceneError::held)?;(node.opacity,scene_effect(self.layer(document)?,node.transform))}else{let source=&self.plan.nodes[scope&SCOPE_INDEX];if scope&EFFECT_SCOPE!=0{(1.0,scene_effect(scene_layer_at(document,&self.path[..source.source_path.len()])?,source.transform))}else if scope&MASK_SCOPE!=0{(1.0,None)}else{(source.opacity,None)}};self.group=Some(DrawingSceneGroup{id:String::new(),opacity,blend_mode:String::new(),effect});self.transition("groupIdentity");}
   },
   "groupIdentity"|"groupBlend"=>{
    let scope=self.parent.groups[self.group_at];let source=if scope&LEAF_SCOPE!=0{self.node.as_ref().ok_or_else(DocumentSceneError::held)?}else{&self.plan.nodes[scope&SCOPE_INDEX]};let group=self.group.as_mut().ok_or_else(DocumentSceneError::held)?;let phase=self.phase;
    let(complete,semantic)=if phase=="groupIdentity"{let(complete,semantic)=scene_text_copy(&source.id,&mut group.id,&mut self.text_chunk,work,effect)?;if complete&&scope&MASK_SCOPE!=0&&group.id.len()==source.id.len(){if !scene_text_append(&mut group.id,"#mask",work,effect)?{return Ok(false);}}if complete&&scope&EFFECT_SCOPE!=0&&group.id.len()==source.id.len(){if !scene_text_append(&mut group.id,"#effect",work,effect)?{return Ok(false);}}(complete,semantic)}else if scope&MASK_SCOPE!=0{(group.blend_mode.len()>0||scene_text_append(&mut group.blend_mode,if scope&LUMINANCE_SCOPE!=0{"maskLuminance"}else{"maskAlpha"},work,effect)?,false)}else if scope&EFFECT_SCOPE!=0&&scope&LEAF_SCOPE==0{(group.blend_mode.len()>0||scene_text_append(&mut group.blend_mode,"normal",work,effect)?,false)}else{scene_text_copy(&source.blend_mode,&mut group.blend_mode,&mut self.text_chunk,work,effect)?};
    if !complete{return Ok(semantic);}if complete{if phase=="groupIdentity"{if work.can_step(){self.transition("groupBlend");}}else{let groups=&mut self.node.as_mut().ok_or_else(DocumentSceneError::held)?.groups;if !scene_vector_slot(groups,work,effect)?{return Ok(false);}work.vec_push(groups,self.group.take().ok_or_else(DocumentSceneError::held)?).map_err(|(error,_)|preparation_invalid(error))?;self.group_at+=1;self.transition("nodeGroups");}}
   },
   "paint"=>{
    let b=layer_base(self.layer(document)?);let Some((out_fill,out_stroke))=self.node.as_mut().ok_or_else(DocumentSceneError::held)?.content.paint()else{if work.can_step(){self.transition(if matches!(self.layer(document)?,DrawingLayerNode::Group(_)|DrawingLayerNode::Boolean(_)){"references"}else{"geometry"});}return Ok(true);};
    if self.parent.clip{if !work.can_step(){return Ok(false);}*out_fill=Some(FillStyle::Solid{color:[1.0;4]});*out_stroke=None;self.at=0;self.paint_at=0;self.transition(if matches!(self.layer(document)?,DrawingLayerNode::Group(_)|DrawingLayerNode::Boolean(_)){"references"}else{"geometry"});return Ok(true);}
    let source=b.attributes.fill.as_ref();
    if self.at==0{
     if !work.can_step(){return Ok(false);}
     *out_fill=source.map(paint_head).transpose()?;self.at+=1;return Ok(true);
    }
    if let Some(stop)=source.and_then(paint_stops).and_then(|values|values.get(self.at-1)){let stop=semio_s_artifact_draw_drawing_model::GradientStop{offset:unit(stop.offset)?,color:color(stop.color)?};let target=out_fill.as_mut().and_then(paint_stops_mut).ok_or_else(DocumentSceneError::held)?;if !work.slot(target,effect).map_err(DocumentSceneError::Refused)?{return Ok(false);}work.push(target,stop).map_err(|(error,_)|preparation_invalid(error))?;self.at+=1;return Ok(true);}
    let stroke=b.attributes.stroke.as_ref();
    if self.stroke_at==0{if let Some(s)=stroke{coordinate(s.width)?;if s.width<0.0||s.dash.as_ref().is_some_and(|d|d.len()>1024){return Err(preparation_invalid("Invalid scene stroke"));}if !work.can_step(){return Ok(false);}*out_stroke=Some(StrokeStyle{color:color(s.color)?,width:s.width,cap:s.cap.clone(),join:s.join.clone(),dash:s.dash.as_ref().map(|_|Default::default()),miter_limit:s.miter_limit,dash_offset:s.dash_offset.map(coordinate).transpose()?,align:s.align,start_arrow:s.start_arrow,end_arrow:s.end_arrow,paint:None});}else if !work.can_step(){return Ok(false);}self.stroke_at+=1;return Ok(true);}
    if let Some(value)=stroke.and_then(|s|s.dash.as_ref()).and_then(|v|v.get(self.stroke_at-1)){coordinate(*value)?;if *value<0.0{return Err(preparation_invalid("Invalid scene dash"));}let target=out_stroke.as_mut().ok_or_else(DocumentSceneError::held)?.dash.as_mut().ok_or_else(DocumentSceneError::held)?;if !work.slot(target,effect).map_err(DocumentSceneError::Refused)?{return Ok(false);}work.push(target,*value).map_err(|(error,_)|preparation_invalid(error))?;self.stroke_at+=1;return Ok(true);}
    if let Some(source)=stroke.and_then(|s|s.paint.as_ref()){
     if self.paint_at==0{if !work.can_step(){return Ok(false);}out_stroke.as_mut().ok_or_else(DocumentSceneError::held)?.paint=Some(paint_head(source)?);self.paint_at+=1;return Ok(true);}
     if let Some(stop)=paint_stops(source).and_then(|values|values.get(self.paint_at-1)){let stop=semio_s_artifact_draw_drawing_model::GradientStop{offset:unit(stop.offset)?,color:color(stop.color)?};let target=out_stroke.as_mut().and_then(|stroke|stroke.paint.as_mut()).and_then(paint_stops_mut).ok_or_else(DocumentSceneError::held)?;if !work.slot(target,effect).map_err(DocumentSceneError::Refused)?{return Ok(false);}work.push(target,stop).map_err(|(error,_)|preparation_invalid(error))?;self.paint_at+=1;return Ok(true);}
    }
    if work.can_step(){self.at=0;self.paint_at=0;self.transition(if matches!(self.layer(document)?,DrawingLayerNode::Group(_)|DrawingLayerNode::Boolean(_)){"references"}else{"geometry"});}
   },
   "geometry"=>{
    let next=match self.layer(document)?{DrawingLayerNode::Path(p)=>p.segments.get(self.at).cloned(),DrawingLayerNode::Shape(s)=>{let absent=if s.shape_kind.eq_str("rect"){s.rect.is_none()}else if s.shape_kind.eq_str("ellipse"){s.ellipse.is_none()}else if s.shape_kind.eq_str("circle"){s.circle.is_none()}else if s.shape_kind.eq_str("line"){s.line.is_none()}else if s.shape_kind.eq_str("polygon"){s.polygon.is_none()}else{true};if absent{return Err(preparation_invalid("Missing or unknown primitive geometry"));}shape_path_segment(s,self.at)},_=>None};
    if let Some(next)=next{validate_segment(&next)?;if self.segments>=self.limits.max_segments{return Err(preparation_invalid("Scene segment limit exceeded"));}let DocumentSceneContent::Path{segments,..}=&mut self.node.as_mut().ok_or_else(DocumentSceneError::held)?.content else{unreachable!()};if !scene_vector_slot(segments,work,effect)?{return Ok(false);}work.vec_push(segments,next).map_err(|(error,_)|preparation_invalid(error))?;self.segments+=1;self.at+=1;return Ok(true);}
    if let DrawingLayerNode::Text(text)=self.layer(document)?{if self.text_at<text.content.len(){let mut chunk=self.text_chunk;let mut offset=self.text_chunk_offset;let next=text_scalar(&text.content,&mut chunk,&mut offset)?;let Some(ch)=next else{if work.can_step(){self.text_chunk=chunk;self.text_chunk_offset=offset;}return Ok(true);};if self.text_chars>=65536{return Err(preparation_invalid("Scene text exceeds limit"));}let DocumentSceneContent::Text{content,path,..}=&mut self.node.as_mut().ok_or_else(DocumentSceneError::held)?.content else{unreachable!()};let ch=if path.is_some()&&matches!(ch,'\n'|'\r'){' '}else{ch};if !work.reserve_string(content,text.content.len(),effect.actual()).map_err(preparation_invalid)?{return Ok(false);}let mut bytes=[0;4];if !work.string_push(content,ch.encode_utf8(&mut bytes)).map_err(preparation_invalid)?{return Ok(false);}self.text_chunk=chunk;self.text_chunk_offset=offset;self.text_at+=ch.len_utf8();self.text_chars+=1;return Ok(true);}}
    if work.can_step(){self.transition("finish");}
   },
   "references"=>{
    let key=match self.layer(document)?{DrawingLayerNode::Group(g)=>g.children.get(self.at).map(|n|&layer_base(n).id),DrawingLayerNode::Boolean(b)=>b.children.get(self.at),_=>unreachable!()};
    let Some(key)=key else{if work.can_step(){self.transition("finish");}return Ok(true);};id(key)?;if self.references>=self.limits.max_references{return Err(preparation_invalid("Scene reference limit exceeded"));}
    let(complete,semantic)=scene_text_copy(key,&mut self.reference,&mut self.text_chunk,work,effect)?;if !complete{return Ok(semantic);}let children=match &mut self.node.as_mut().ok_or_else(DocumentSceneError::held)?.content{DocumentSceneContent::Group{children,..}|DocumentSceneContent::Boolean{children,..}=>children,_=>unreachable!()};if !scene_vector_slot(children,work,effect)?{return Ok(false);}work.vec_push(children,std::mem::take(&mut self.reference)).map_err(|(error,_)|preparation_invalid(error))?;self.references+=1;self.at+=1;self.text_chunk=0;
   },
   "finish"=>{
    if self.parent.clip||(self.parent.group_count>0&&self.parent.groups[self.parent.group_count-1]&LEAF_SCOPE!=0){let node=self.node.as_mut().ok_or_else(DocumentSceneError::held)?;node.opacity=1.0;if node.blend_mode!="normal"{node.blend_mode.clear();if !scene_text_append(&mut node.blend_mode,"normal",work,effect)?{return Ok(false);}}}
    let(mut mask,mut luminance,mut clip_mask,mut effected)=(usize::MAX,false,false,false);if let DrawingLayerNode::Group(group)=self.layer(document)?{effected=!self.parent.clip&&has_effect(self.layer(document)?);if let Some(authored)=group.base.attributes.compositing.as_ref().and_then(|compositing|compositing.mask.as_ref()){let at=match &authored.source{None=>Some(0),Some(source)=>group.children.iter().position(|child|layer_base(child).id==*source)};if let Some(at)=at.filter(|at|*at<group.children.len()){mask=at;luminance=authored.mode==semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode::Luminance;clip_mask=authored.mode==semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode::Clip;}}}
    if !scene_vector_slot(&mut self.plan.nodes,work,effect)?{return Ok(false);}let index=self.plan.nodes.len();let Err(position)=self.order.search(&self.node.as_ref().ok_or_else(DocumentSceneError::held)?.id,|at|self.plan.nodes[at].id.as_str())else{return Err(preparation_invalid("Duplicate scene identity or layer limit"));};let node=self.node.take().ok_or_else(DocumentSceneError::held)?;
    if matches!(node.content,DocumentSceneContent::Group{..}){let mut frame=Frame{path:self.path,depth:self.depth,at:0,matrix:node.transform,visible:node.visible,locks:node.locked_ancestors,groups:self.parent.groups,group_count:self.parent.group_count,mask,luminance,clip_mask,clip:self.parent.clip};if mask!=usize::MAX||matches!(node.content,DocumentSceneContent::Group{isolation:true,..})||node.opacity!=1.0||node.blend_mode!="normal"{frame.groups[frame.group_count]=index;frame.group_count+=1;}if effected{if frame.group_count==frame.groups.len(){return Err(preparation_invalid("Scene depth limit exceeded"));}frame.groups[frame.group_count]=index|EFFECT_SCOPE;frame.group_count+=1;}self.frames[self.frame_count]=frame;self.frame_count+=1;}
    self.composited|=node.groups.iter().any(|group|group.effect.is_some()||group.blend_mode.starts_with("mask"));
    work.vec_push(&mut self.plan.nodes,node).map_err(|(error,_)|preparation_invalid(error))?;self.order.insert(position,index);self.transition("layers");
   },
   "validation"=>{
    let Some(node)=self.plan.nodes.get(self.validate_at)else{if work.can_step(){self.transition("cycles");}return Ok(true);};
    let asset=match &node.content{DocumentSceneContent::Image{asset,..}=>Some(asset),DocumentSceneContent::Trace{source,..}=>Some(source),_=>None};if asset.is_some_and(|key|!self.plan.assets.iter().any(|asset|&asset.id==key)){return Err(preparation_invalid("Missing scene source asset"));}
    if node.content.pattern_assets().into_iter().flatten().any(|key|!self.plan.assets.iter().any(|asset|key.eq_str(&asset.id))){return Err(preparation_invalid("Missing scene pattern asset"));}
    if let Some(key)=node.content.children().get(self.ref_at){if self.order.search(key,|at|self.plan.nodes[at].id.as_str()).is_err(){return Err(preparation_invalid("Missing scene operand"));}if work.can_step(){self.ref_at+=1;}}else if work.can_step(){self.validate_at+=1;self.ref_at=0;}
   },
   "cycles"=>{
    if self.graph_len>0{let(index,at)=self.graph[self.graph_len-1];if let Some(key)=self.plan.nodes[index].content.children().get(at){let next=self.order.search(key,|at|self.plan.nodes[at].id.as_str()).map_err(|_|preparation_invalid("Missing scene operand"))?;if self.visiting[next]{return Err(preparation_invalid("Cyclic scene operands"));}if !work.can_step(){return Ok(false);}self.graph[self.graph_len-1].1+=1;if !self.visited[next]{self.visiting[next]=true;self.graph[self.graph_len]=(next,0);self.graph_len+=1;}}else if work.can_step(){self.graph_len-=1;self.visiting[index]=false;self.visited[index]=true;}}
    else if self.cycle_at<self.plan.nodes.len(){if !work.can_step(){return Ok(false);}let index=self.cycle_at;self.cycle_at+=1;if !self.visited[index]{self.visiting[index]=true;self.graph[0]=(index,0);self.graph_len=1;}}
    else if work.can_step(){self.transition("complete");self.step_work=1;return Ok(false);}
   },
   _=>{}
  }Ok(true)
 }
 pub fn settlement_pending(&self)->bool{self.phase=="complete"||self.phase=="cycles"&&self.graph_len==0&&self.cycle_at>=self.plan.nodes.len()}
 pub fn failure_pending(&self)->bool{self.failure.is_some()}
 pub fn next_work_demand(&self)->semio_framework_value::RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 fn progress(&self)->DocumentSceneProgress{DocumentSceneProgress{phase:self.phase,layers:self.layers,assets:self.assets,segments:self.segments,references:self.references,source_bytes:self.source_bytes,work:self.work,done:self.phase=="complete"}}
 pub fn advance(&mut self,document:&impl DrawingSceneSource,budget:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentSceneProgress,DocumentSceneError>{self.advance_refining(document,budget,work,effect,None)}
 /// 🧮️ Reborrows an unchanged, authoritative baseline and byte allowance for every turn.
 pub fn advance_refining(&mut self,document:&impl DrawingSceneSource,budget:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<DocumentSceneProgress,DocumentSceneError>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;if budget==0||budget as u128>9_007_199_254_740_991{return Err(preparation_invalid("Invalid scene preparation work grant"));}if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}
  if self.raster_only&&refinement.is_none_or(|value|value.baseline.len()!=document.asset_count()){let error=preparation_invalid("Raster baseline catalogue changed");self.failure=Some(error.clone());return Err(error)}
  let binding=refinement.map(|value|(value.baseline.as_ptr() as usize,value.baseline.len(),value.additional_bytes,value.selection));
  if self.refinement_binding.is_some_and(|known|known!=binding){let error=preparation_invalid("Scene refinement baseline changed");self.failure=Some(error.clone());return Err(error)}self.refinement_binding=Some(binding);
  let d=self.pending;if !work.admits_absolute(d){work.require_absolute(d);return Ok(self.progress());}
  let Some(root)=work.enter()else{self.pending=work.next_demand();return Ok(self.progress());};
  let result=(||{for _ in 0..budget{if self.phase=="complete"||effect.actual().is_some(){break;}if !work.can_step(){break;}let before=work.receipt();self.step_work=0;let result=self.step(document,work,effect,refinement);let semantic=result.as_ref().copied().unwrap_or(true);let actual=semantic||self.step_work>0||work.receipt()!=before;if actual{work.note_source(root);self.last_turn_work+=1;}if semantic{self.work+=1;self.last_turn_semantic_work+=1;}self.pending=work.next_demand();if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}if work.blocked(){break;}}Ok(self.progress())})();work.exit();result
 }
 pub fn into_retirement(mut self)->(DocumentSceneRetirement,Option<DocumentScenePlan>){let output=if self.phase=="complete"&&!self.cancelled&&self.failure.is_none()&&!self.output_taken{Some(std::mem::take(&mut self.plan))}else{None};self.cancelled=true;(DocumentSceneRetirement::new(self),output)}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}if self.phase!="complete"||self.output_taken{return Err(DocumentSceneError::Incomplete);}self.output_taken=true;Ok(std::mem::take(&mut self.plan))}
}
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct DocumentSceneOwners{node:Option<DocumentSceneNode>,plan:DocumentScenePlan,asset_samples:semio_framework_pixels::PagedRaster,pending_asset:Option<RasterSceneAsset>,picture:ArcLease<ScenePicture>,picture_job:Option<AssetPixelsJob>,spent_jobs:Vec<AssetPixelsJob>,decoded:Option<RasterLease>,ready:Option<PagedRasterLease>,asset_id:String,reference:String,group:Option<DrawingSceneGroup>,failure:Option<DocumentSceneError>}
impl RetireOwned for DocumentSceneCursor{
 type RetirementCursor=<DocumentSceneOwners as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{DocumentSceneOwners{node:self.node,plan:self.plan,asset_samples:self.asset_samples,pending_asset:self.pending_asset,picture:ArcLease(self.picture),picture_job:self.picture_job,spent_jobs:self.spent_jobs,decoded:self.decoded,ready:self.ready,asset_id:self.asset_id,reference:self.reference,group:self.group,failure:self.failure}.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{DocumentSceneOwners::controlled_retirement_supported()}
}
semio_framework_2d::physical_work_retirement!(DocumentSceneRetirement,DocumentSceneCursor);
/// 🧭️ Owns source positions so a retained caller supplies its immutable document per work grant.
pub struct DocumentScenePreparation{cursor:DocumentSceneCursor}
impl DocumentScenePreparation{
 pub fn new(document:&impl DrawingSceneSource,limits:DocumentSceneLimits)->Result<Self,DocumentSceneError>{Ok(Self{cursor:DocumentSceneCursor::new(document,limits)?})}
 pub fn advance(&mut self,document:&impl DrawingSceneSource,budget:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentSceneProgress,DocumentSceneError>{self.cursor.advance(document,budget,work,effect)}
 pub fn settlement_pending(&self)->bool{self.cursor.settlement_pending()}
 pub fn failure_pending(&self)->bool{self.cursor.failure_pending()}
 pub fn next_work_demand(&self)->semio_framework_value::RetirementDemand{self.cursor.next_work_demand()}
 pub fn last_turn_work(&self)->u64{self.cursor.last_turn_work()}
 pub fn last_turn_semantic_work(&self)->u64{self.cursor.last_turn_semantic_work()}
 pub fn cancel(&mut self){self.cursor.cancel();}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{self.cursor.result()}
 pub fn into_retirement(self)->(DocumentSceneRetirement,Option<DocumentScenePlan>){self.cursor.into_retirement()}
}
/// 🧱️ Borrows one stable document while retaining inline bounded source positions.
pub struct DocumentSceneJob<'a>{document:&'a DrawingSnapshot,pub cursor:DocumentSceneCursor}
impl<'a> DocumentSceneJob<'a>{
 pub fn new(document:&'a DrawingSnapshot,limits:DocumentSceneLimits)->Result<Self,DocumentSceneError>{Ok(Self{document,cursor:DocumentSceneCursor::new(document,limits)?})}
 pub fn advance(&mut self,budget:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentSceneProgress,DocumentSceneError>{self.cursor.advance(self.document,budget,work,effect)}
 pub fn settlement_pending(&self)->bool{self.cursor.settlement_pending()}
 pub fn failure_pending(&self)->bool{self.cursor.failure_pending()}
 pub fn next_work_demand(&self)->semio_framework_value::RetirementDemand{self.cursor.next_work_demand()}
 pub fn last_turn_work(&self)->u64{self.cursor.last_turn_work()}
 pub fn last_turn_semantic_work(&self)->u64{self.cursor.last_turn_semantic_work()}
 pub fn cancel(&mut self){self.cursor.cancel();}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{self.cursor.result()}
 pub fn into_retirement(self)->(DocumentSceneRetirement,Option<DocumentScenePlan>){self.cursor.into_retirement()}
}
/// 🚪️ Retains unresolved input and consumed source backing until funded physical retirement.
pub struct ResolvedSceneInputJob{
 source:DocumentScenePlan,viewport:DocumentSceneViewport,nodes:Vec<RasterSceneNode>,retired:Vec<DocumentSceneNode>,paths:Vec<Vec<u16>>,done:bool,cancelled:bool,reversed:bool,reverse_at:usize,failure:Option<DocumentSceneError>,work:u64,last_turn_work:u64,last_turn_semantic_work:u64,pending:semio_framework_value::RetirementDemand,message:String,message_part:usize,invalid:bool,
}
impl ResolvedSceneInputJob{
 pub fn new(source:DocumentScenePlan,viewport:DocumentSceneViewport)->Self{Self{source,viewport,nodes:Vec::new(),retired:Vec::new(),paths:Vec::new(),done:false,cancelled:false,reversed:false,reverse_at:0,failure:None,work:0,last_turn_work:0,last_turn_semantic_work:0,pending:semio_framework_value::RetirementDemand{depth:1,..Default::default()},message:String::new(),message_part:0,invalid:false}}
 pub fn settlement_pending(&self)->bool{self.source.nodes.is_empty()&&!self.invalid&&self.failure.is_none()}
 pub fn failure_pending(&self)->bool{self.invalid||self.failure.is_some()}
 pub fn next_work_demand(&self)->semio_framework_value::RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn advance(&mut self,items:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}if items==0{return Err(preparation_invalid("Invalid resolved scene work grant"));}
  let d=self.pending;if !work.admits_absolute(d){work.require_absolute(d);return Ok(self.done);}
  let Some(root)=work.enter()else{self.pending=work.next_demand();return Ok(self.done);};
  let result=(||{for _ in 0..items{if self.done||effect.actual().is_some()||!work.can_step(){break;}let before=work.receipt();let settling=self.invalid;let result=self.step(work,effect);let semantic=!settling&&matches!(&result,Ok((true,_))|Err(_));let actual=matches!(&result,Ok((_,true))|Err(_))||work.receipt()!=before;if actual{work.note_source(root);self.last_turn_work+=1;}if semantic{self.work+=1;self.last_turn_semantic_work+=1;}self.pending=work.next_demand();if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}if work.blocked(){break;}}Ok(self.done)})();work.exit();result
 }
 fn step(&mut self,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,bool),DocumentSceneError>{
  if self.invalid{
   let prefix="Unresolved scene layer: ";let node=self.source.nodes.last().ok_or_else(DocumentSceneError::held)?;let total=prefix.len().checked_add(node.id.len()).ok_or_else(||preparation_invalid("Resolved diagnostic extent overflow"))?;
   if !work.reserve_string(&mut self.message,total,effect.actual()).map_err(preparation_invalid)?{return Ok((false,false));}
   if self.message_part<2{let part=if self.message_part==0{prefix}else{node.id.as_str()};if !work.string_push(&mut self.message,part).map_err(preparation_invalid)?{return Ok((false,false));}self.message_part+=1;return Ok((false,true));}
   if !work.arc_ready::<String>().map_err(preparation_invalid)?{return Ok((false,false));}let message=work.arc_new(std::mem::take(&mut self.message),effect.actual()).map_err(|(error,_)|preparation_invalid(error))?;return Err(DocumentSceneError::owned(message));
  }
  let Some(node)=self.source.nodes.last()else{
   if !self.reversed{let half=self.nodes.len()/2;if self.reverse_at<half{let right=self.nodes.len()-1-self.reverse_at;self.nodes.swap(self.reverse_at,right);self.reverse_at+=1;return Ok((false,true));}self.reversed=true;return Ok((false,true));}self.done=true;return Ok((false,true));
  };
  if matches!(node.content,DocumentSceneContent::Group{..}){if !scene_vector_slot(&mut self.retired,work,effect)?{return Ok((false,false));}work.vec_push(&mut self.retired,self.source.nodes.pop().ok_or_else(DocumentSceneError::held)?).map_err(|(error,_)|preparation_invalid(error))?;return Ok((true,true));}
  if !matches!(node.content,DocumentSceneContent::Path{..}|DocumentSceneContent::Image{..}){self.invalid=true;return Ok((true,true));}
  if !scene_vector_slot(&mut self.nodes,work,effect)?||!scene_vector_slot(&mut self.paths,work,effect)?{return Ok((false,false));}
  let node=self.source.nodes.pop().ok_or_else(DocumentSceneError::held)?;let content=match node.content{DocumentSceneContent::Path{segments,fill_rule,fill,stroke}=>RasterSceneContent::Path{segments,fill_rule,fill,stroke},DocumentSceneContent::Image{asset,width,height,crop}=>RasterSceneContent::Image{asset,width,height,crop},_=>unreachable!()};
  work.vec_push(&mut self.paths,node.source_path).map_err(|(error,_)|preparation_invalid(error))?;
  work.vec_push(&mut self.nodes,RasterSceneNode{id:node.id,groups:node.groups,transform:node.transform,opacity:node.opacity,blend_mode:node.blend_mode,visible:node.visible,content}).map_err(|(error,_)|preparation_invalid(error))?;Ok((true,true))
 }
 pub fn result(&mut self)->Result<RasterSceneInput,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}if !self.done{return Err(DocumentSceneError::Incomplete);}Ok(self.viewport.input(std::mem::take(&mut self.source.assets),std::mem::take(&mut self.nodes)))}
}
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct ResolvedSceneInputOwners{source:DocumentScenePlan,nodes:Vec<RasterSceneNode>,retired:Vec<DocumentSceneNode>,paths:Vec<Vec<u16>>,failure:Option<DocumentSceneError>,message:String}
impl RetireOwned for ResolvedSceneInputJob{
 type RetirementCursor=<ResolvedSceneInputOwners as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{ResolvedSceneInputOwners{source:self.source,nodes:self.nodes,retired:self.retired,paths:self.paths,failure:self.failure,message:self.message}.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{ResolvedSceneInputOwners::controlled_retirement_supported()}
}
#[derive(Clone,Debug)]
pub struct DocumentSceneViewport{pub width:u32,pub height:u32,pub origin:[f64;2],pub tolerance:f64,pub max_pixels:usize,pub max_source_bytes:usize}
impl DocumentSceneViewport{pub fn input(&self,assets:Vec<RasterSceneAsset>,nodes:Vec<RasterSceneNode>)->RasterSceneInput{RasterSceneInput{width:self.width,height:self.height,origin:self.origin,tolerance:self.tolerance,max_pixels:self.max_pixels,max_source_bytes:self.max_source_bytes,assets,nodes}}}
