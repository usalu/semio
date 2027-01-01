//! 🧵️ Resolved scene custody emits scalar SVG fragments and segmented byte owners.
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene, SceneUnit, DocumentScenePlan, DocumentSceneNode, DocumentSceneContent, DocumentSceneError};
use semio_s_artifact_draw_drawing_model::DrawingSceneEffect;
use semio_s_artifact_draw_drawing_model::{FillStyle, PathSegment};
use semio_framework_pixels::{png_encoding::{PagedPngDataUri,PagedRasterUriWork}, retirement::PagedRasterLease};
use semio_framework_value::retirement::RetirementCursor;
use semio_s_artifact_draw_drawing_scene::picture::ScenePicture;
use semio_s_artifact_draw_drawing_scene::view::prepared_segment_bounds;
use semio_framework_job::{OriginalWorkFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retirement::RetireOwned, work::RetainedWorkLedger};
use semio_framework_value_persistent::list::PagedList;
use std::fmt::Write;
use semio_s_artifact_draw_drawing_io::byte_writer::{Fragment, PAGE};
use crate::writer_work::Storage;
type Pages=PagedList<Vec<u8>,{usize::MAX}>;
type Encoder=SvgEncoder;
/// 🖼️ Opens an `<image>` up to the end of its link prefix. An imported file is stood upright by its own matrix, so no reader turns it twice.
fn open_image(out:&mut impl Write,picture:Option<&ScenePicture>,wide:f64,high:f64,attributes:&str)->std::fmt::Result{
 let picture=picture.filter(|picture|picture.file.is_some());
 match picture.and_then(ScenePicture::upright){
  None=>write!(out,"<image x=\"0\" y=\"0\" width=\"{wide}\" height=\"{high}\" preserveAspectRatio=\"none\"{attributes} xlink:href=\"")?,
  Some([a,b,c,d,e,f])=>write!(out,"<image x=\"0\" y=\"0\" width=\"1\" height=\"1\" transform=\"matrix({} {} {} {} {} {})\" style=\"image-orientation:none\" preserveAspectRatio=\"none\"{attributes} xlink:href=\"",a*wide,b*high,c*wide,d*high,e*wide,f*high)?,
 }
 match picture{Some(picture)=>write!(out,"data:{};base64,",picture.media_type),None=>Ok(())}
}
/// 🧹️ Retains the exact raster/PNG/URI worker until its original funded closure.
struct SvgEncoder(PagedRasterUriWork<PagedRasterLease>);
struct SvgEncoderClose(PagedRasterUriWork<PagedRasterLease>);
impl RetireOwned for SvgEncoder{
 type RetirementCursor=SvgEncoderClose;
 fn retirement_seed(mut self)->Self::RetirementCursor{self.0.cancel();SvgEncoderClose(self.0)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<SvgEncoderClose>())}
 fn controlled_retirement_supported()->bool{true}
}
impl semio_framework_value::retirement::RetirementCursor for SvgEncoderClose{
 fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(std::mem::size_of::<Self>())}
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.0.close_demands(body.max(1).min(32768))}
 fn close_into<'reply>(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'reply,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{
  use semio_framework_value::{RetainedWorkPoll,retirement::RetirementStep};
  Ok(match self.0.close_step(body.max(1).min(32768),effect){RetainedWorkPoll::Pending{..}=>reply.pending(),RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(step)=>{let progress=step.progress();if self.terminal_is_empty()&&progress==Default::default(){reply.complete(Ok(RetirementStep::Complete(turn.work)))}else{reply.complete(Ok(RetirementStep::Progress(progress,turn.work)))}},Err(error)=>reply.complete(Err(error))}})
 }
}

#[derive(Clone,Copy)]
pub struct SvgWriteLimits{pub view_box:[f64;4],pub max_output_bytes:usize,pub max_work:u64}
#[derive(Clone,Copy,Debug)]
pub struct SvgWriteProgress{pub phase:&'static str,pub nodes:usize,pub bytes:usize,pub work:u64,pub done:bool}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct Owners{plan:DocumentScenePlan,pages:Pages,encoder:Option<Encoder>,image_uri:Option<PagedPngDataUri>,retired_encoders:PagedList<Encoder,{usize::MAX}>,retired_uris:PagedList<PagedPngDataUri,{usize::MAX}>,rejected_image:Option<PagedRasterLease>,spare:Vec<u8>}
pub struct SvgWriteJob{owners:Owners,failure:Option<&'static str>,limits:SvgWriteLimits,pending:Fragment,phase:u8,node:usize,common:usize,depth:usize,groups:[(usize,usize);32],scalar:usize,part:usize,asset:usize,stops:[usize;64],stop_count:usize,constant:Option<[f64;4]>,stroke_pass:bool,fill_constant:Option<[f64;4]>,scan:usize,masked:Option<usize>,patterned:bool,reach:f64,clips:u64,clip_depth:Option<usize>,filtered:bool,region:[f64;4],bounds_path:BoundsPath,image_at:usize,bytes:usize,work:u64,cancelled:bool}
impl RetireOwned for SvgWriteJob{
 type RetirementCursor = <Owners as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.owners.retirement_seed() }
    fn retirement_ready(&self) -> bool { self.owners.retirement_ready() }
 fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}
semio_framework_2d::physical_work_retirement!(SvgWriteRetirement,SvgWriteJob);
fn escaped(out:&mut Fragment,at:&mut usize,value:&str)->Result<bool,std::fmt::Error>{let Some(c)=value.get(*at..).and_then(|value|value.chars().next())else{*at=0;return Ok(true);};if matches!(c,'\u{0}'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{fffe}'|'\u{ffff}'){return Err(std::fmt::Error);}*at+=c.len_utf8();match c{'&'=>out.write_str("&amp;")?,'"'=>out.write_str("&quot;")?,'<'=>out.write_str("&lt;")?,'>'=>out.write_str("&gt;")?,_=>out.write_char(c)?};Ok(false)}
/// 🎨️ SVG 1.1 `rgb()` takes integer channels: fractional channels make strict readers (Skia, resvg) drop the whole paint.
fn rgb(out:&mut Fragment,color:&[f64;4])->std::fmt::Result{let channel=|value:f64|(value*255.0).round().clamp(0.0,255.0)as u8;write!(out,"rgb({},{},{})",channel(color[0]),channel(color[1]),channel(color[2]))}
fn anchor(typography:&semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography)->&'static str{match typography.alignment(){semio_s_artifact_draw_drawing_model::typography::TextAlignment::Start=>"start",semio_s_artifact_draw_drawing_model::typography::TextAlignment::Center=>"middle",semio_s_artifact_draw_drawing_model::typography::TextAlignment::End=>"end"}}
fn blend(value:&str)->&str{match value{"colorDodge"=>"color-dodge","colorBurn"=>"color-burn","hardLight"=>"hard-light","softLight"=>"soft-light",_=>value}}
fn path(out:&mut Fragment,segment:&PathSegment)->std::fmt::Result{match segment{PathSegment::Move{to:[x,y]}=>write!(out,"M{x} {y} "),PathSegment::Line{to:[x,y]}=>write!(out,"L{x} {y} "),PathSegment::Quad{ctrl:[x1,y1],to:[x,y]}=>write!(out,"Q{x1} {y1} {x} {y} "),PathSegment::Cubic{ctrl1:[x1,y1],ctrl2:[x2,y2],to:[x,y]}=>write!(out,"C{x1} {y1} {x2} {y2} {x} {y} "),PathSegment::Arc{rx,ry,rotation,large_arc,sweep,to:[x,y]}=>write!(out,"A{rx} {ry} {rotation} {} {} {x} {y} ",u8::from(*large_arc),u8::from(*sweep)),PathSegment::Close=>out.write_str("Z ")}}
/// 🥧️ Flat wedges one conic gradient is written as: one degree each.
const CONIC_WEDGES:usize=360;
/// 🧩️ Share of a wedge an opaque wedge reaches under the next one, so that no renderer leaves a hairline between them.
const CONIC_OVERLAP:f64=0.25;
fn paint_of(content:&DocumentSceneContent,stroke_pass:bool)->Option<&FillStyle>{match content{DocumentSceneContent::Path{fill,stroke,..}|DocumentSceneContent::Glyphs{fill,stroke,..}=>if stroke_pass{stroke.as_ref().and_then(|stroke|stroke.paint.as_ref())}else{fill.as_ref()},_=>None}}
/// ✂️ Whether a matte node is plain opaque white geometry, so that `clipPath` says the same as a mask; `scope` indexes its mask scope.
fn clippable(node:&DocumentSceneNode,scope:usize)->bool{
 let white=|fill:&Option<FillStyle>|matches!(fill,Some(FillStyle::Solid{color}) if *color==[1.0;4]);
 let plain=match &node.content{DocumentSceneContent::Path{fill,stroke,..}=>white(fill)&&stroke.is_none(),DocumentSceneContent::Glyphs{fill,stroke,path,typography,..}=>white(fill)&&stroke.is_none()&&path.is_none()&&typography.is_none(),_=>false};
 plain&&node.opacity==1.0&&node.blend_mode=="normal"&&node.groups.iter().skip(scope+1).all(|group|group.opacity==1.0&&group.blend_mode=="normal"&&group.effect.is_none())
}
/// 📏️ How far a scope effect paints beyond its content: three deviations of the blur plus, for a shadow, its offset and three of its own.
fn spread(effect:&DrawingSceneEffect)->f64{1.0+3.0*effect.blur+effect.shadow.map_or(0.0,|shadow|shadow.dx.abs().max(shadow.dy.abs())+3.0*shadow.blur)}
#[derive(Default)]
struct BoundsPath {
 from: Option<[f64;2]>,
 start: Option<[f64;2]>,
}
impl BoundsPath {
 /// 🐾️ Follows SVG subpaths and returns the segment's incoming point.
 fn follow(&mut self, segment: &PathSegment) -> Option<[f64; 2]> {
  let from = self.from;
  match *segment {
   PathSegment::Move { to } => { self.from = Some(to); self.start = Some(to); }
   PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => self.from = Some(to),
   PathSegment::Close => self.from = self.start,
  }
  from
 }
}

/// 📦️ Adds one path segment or image frame to an effect scope without scanning the remaining path.
fn grow(region:&mut [f64;4],node:&DocumentSceneNode,part:usize,depth:usize,path:&mut BoundsPath)->bool{
 let mut arc_bounds=None;
 let(points,margin):([Option<[f64;2]>;4],f64)=match &node.content{
  DocumentSceneContent::Path{segments,stroke,..}|DocumentSceneContent::Glyphs{segments,stroke,..}=>{
   let Some(segment)=segments.get(part)else{return false};
   if part==0{*path=BoundsPath::default();}
   let margin=stroke.as_ref().map_or(0.0,|stroke|stroke.width*stroke.miter_limit.unwrap_or(4.0).max(1.0));
   let from=path.follow(segment);
   let points=match *segment {
    PathSegment::Move{to}|PathSegment::Line{to}=>[Some(to),None,None,None],
    PathSegment::Quad{ctrl,to}=>[Some(ctrl),Some(to),None,None],
    PathSegment::Cubic{ctrl1,ctrl2,to}=>[Some(ctrl1),Some(ctrl2),Some(to),None],
    PathSegment::Arc{to,..}=>{
     if let Some(from)=from{arc_bounds=Some(prepared_segment_bounds(segment,from,path.start.unwrap_or(from),node.transform));}
     [Some(to),None,None,None]
    },
    PathSegment::Close=>[None;4],
   };
   (points,margin)
  },
  DocumentSceneContent::Image{width,height,..} if part==0=>([Some([0.0,0.0]),Some([*width,0.0]),Some([0.0,*height]),Some([*width,*height])],0.0),
  _=>return false,
 };
 let nested:f64=node.groups.iter().skip(depth+1).filter_map(|group|group.effect.as_ref()).map(spread).sum();
 let[a,b,c,d,e,f]=node.transform;
 let(pad_x,pad_y)=(margin*(a.abs()+c.abs())+nested,margin*(b.abs()+d.abs())+nested);
 let mut include=|x:f64,y:f64|*region=[region[0].min(x-pad_x),region[1].min(y-pad_y),region[2].max(x+pad_x),region[3].max(y+pad_y)];
 for[x,y]in points.into_iter().flatten(){include(a*x+c*y+e,b*x+d*y+f);}
 if let Some([x,y,width,height])=arc_bounds{include(x,y);include(x+width,y+height);}
 true
}
/// 📏️ Bounds the segment's distance in the conic paint's local coordinate space.
fn reach(segment: &PathSegment, cx: f64, cy: f64, path: &mut BoundsPath) -> f64 {
 let from = path.follow(segment);
 let far = |point: &[f64; 2]| (point[0] - cx).hypot(point[1] - cy);
 match segment {
  PathSegment::Move { to } | PathSegment::Line { to } => far(to),
  PathSegment::Quad { ctrl, to } => far(ctrl).max(far(to)),
  PathSegment::Cubic { ctrl1, ctrl2, to } => far(ctrl1).max(far(ctrl2)).max(far(to)),
  PathSegment::Close => 0.0,
  PathSegment::Arc { to, .. } => {
   let Some(from) = from else { return far(to) };
   let [x, y, width, height] = prepared_segment_bounds(segment, from, path.start.unwrap_or(from), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
   let dx = (x - cx).abs().max((x + width - cx).abs());
   let dy = (y - cy).abs().max((y + height - cy).abs());
   dx.hypot(dy)
  }
 }
}
impl SvgWriteJob{
 pub fn new(plan:DocumentScenePlan,limits:SvgWriteLimits)->Self{let failure=(!limits.view_box.iter().all(|n|n.is_finite())||limits.view_box[2]<=0.0||limits.view_box[3]<=0.0||!(64..=67108864).contains(&limits.max_output_bytes)||!(1..=1000000000).contains(&limits.max_work)).then_some("Invalid SVG writer limits");Self{owners:Owners{plan,pages:Pages::new(),encoder:None,image_uri:None,retired_encoders:PagedList::new(),retired_uris:PagedList::new(),rejected_image:None,spare:Vec::new()},failure,limits,pending:Fragment::default(),phase:0,node:0,common:0,depth:0,groups:[(0,0);32],scalar:0,part:0,asset:0,stops:[0;64],stop_count:0,constant:None,stroke_pass:false,fill_constant:None,scan:0,masked:None,patterned:false,reach:0.0,clips:0,clip_depth:None,filtered:false,region:[0.0;4],bounds_path:BoundsPath::default(),image_at:0,bytes:0,work:0,cancelled:false}}
 fn done(&self)->bool{self.phase==30&&self.pending.at==self.pending.len}
 fn page_room(&self) -> usize {
    self.owners.pages.last().map_or(0, |page| (PAGE - page.len()).min(self.limits.max_output_bytes - self.bytes))
 }
 fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
    if self.pending.at < self.pending.len {
        let room = self.page_room();
        if room != 0 {
            let copy_bytes = (self.pending.len - self.pending.at).min(room);
            return Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() });
        }
        if self.bytes < self.limits.max_output_bytes {
            let mut demand = RetainedWorkLedger::slot_demand(&self.owners.pages).map_err(ValueError::invariant)?;
            if demand.capacity_bytes == 0 && self.owners.spare.capacity() == 0 {
                demand.capacity_bytes = PAGE.min(self.limits.max_output_bytes - self.bytes);
            }
            return Ok(demand);
        }
    }
    match self.phase {
        11 | 20 => return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Encoder>() + std::mem::size_of::<PagedRasterLease>(), depth: 1, ..Default::default() }),
        21 => {
            let worker = &self.owners.encoder.as_ref().unwrap().0;
            return if worker.output_ready() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<semio_framework_value::paged::PagedBytes<{usize::MAX}>>(), depth: 1, ..Default::default() }) } else { worker.demands(PAGE) };
        }
        22 => return RetainedWorkLedger::slot_demand(&self.owners.retired_encoders).map_err(ValueError::invariant),
        25 => return RetainedWorkLedger::slot_demand(&self.owners.retired_uris).map_err(ValueError::invariant),
        _ => {}
    }
    Ok(RetirementDemand { depth: 1, ..Default::default() })
 }
 fn step(&mut self, storage: &mut Storage<'_, '_>) -> Result<bool, &'static str> {
    if self.pending.at < self.pending.len {
        let room = self.page_room();
        if room == 0 {
            if self.bytes == self.limits.max_output_bytes { return Err("drawing.export.svg-output-byte-limit-exceeded"); }
            if !storage.slot(&mut self.owners.pages, "SVG paged list allocation refused")? { return Ok(true); }
            let capacity = PAGE.min(self.limits.max_output_bytes - self.bytes);
            if !storage.page(&mut self.owners.spare, capacity, "SVG page allocation refused")? { return Ok(false); }
            if let Err(page) = storage.push(&mut self.owners.pages, std::mem::take(&mut self.owners.spare)) {
                self.owners.spare = page;
                return Err("SVG page reservation lost");
            }
            return Ok(true);
        }
        let page = self.owners.pages.last_mut().unwrap();
        let count = (self.pending.len - self.pending.at).min(room);
        if !storage.copy(count) { return Ok(false); }
        page.extend_from_slice(&self.pending.bytes[self.pending.at..self.pending.at + count]);
        self.pending.at += count;
        self.bytes += count;
        return Ok(true);
    }
  self.pending.len=0;self.pending.at=0;let out=&mut self.pending;let plan=&self.owners.plan;
  let node=plan.nodes.get(self.node);
  let formatting=(||->std::fmt::Result{match self.phase{
   0=>{let[x,y,w,h]=self.limits.view_box;write!(out,"<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" version=\"1.1\" width=\"{w}\" height=\"{h}\" viewBox=\"{x} {y} {w} {h}\">")?;self.phase=1;},
   1=>{if let Some(node)=node{if node.groups.len()>32{self.phase=32;return Ok(());}if !node.visible||node.opacity<=0.0||matches!(node.content,DocumentSceneContent::Group{..}){self.node+=1;}else{self.common=0;self.phase=2;}}else{self.phase=29;}},
   2=>{let node=node.unwrap();if self.common<self.depth&&self.common<node.groups.len(){let(n,g)=self.groups[self.common];if plan.nodes[n].groups[g]==node.groups[self.common]{self.common+=1;return Ok(());}}self.phase=3;},
   3=>{if self.depth>self.common{self.depth-=1;let(n,g)=self.groups[self.depth];out.write_str(match self.clip_depth{Some(clip) if clip==self.depth=>{self.clip_depth=None;"</clipPath>"}Some(clip) if clip<self.depth=>"",_=>if plan.nodes[n].groups[g].blend_mode.starts_with("mask"){"</mask>"}else{"</g>"}})?;}else{self.phase=4;}},
   4=>{if self.depth<node.unwrap().groups.len(){if self.clip_depth.is_some(){self.groups[self.depth]=(self.node,self.depth);self.depth+=1;}else{self.clips&=!(1<<self.depth);self.scan=self.node;self.masked=None;self.phase=43;}}else if self.clip_depth.is_some(){out.write_str("<path d=\"")?;self.part=0;self.phase=46;}else{out.write_str("<g data-layer-id=\"")?;self.phase=7;}},
   43=>{let id=&node.unwrap().groups[self.depth].id;match plan.nodes.get(self.scan).filter(|other|other.groups.get(self.depth).is_some_and(|group|&group.id==id)){Some(other)=>{if other.groups.get(self.depth+1).is_some_and(|group|group.blend_mode.starts_with("mask")&&group.id.strip_suffix("#mask")==Some(id.as_str())){if other.visible&&other.opacity>0.0&&!matches!(other.content,DocumentSceneContent::Group{..}){self.masked=Some(self.scan);self.phase=if node.unwrap().groups[self.depth].blend_mode.starts_with("mask"){44}else{45};}else{if self.masked.is_none(){self.masked=Some(self.scan);}self.scan+=1;}}else{self.scan+=1;}},None=>self.phase=if self.masked.is_some()&&!node.unwrap().groups[self.depth].blend_mode.starts_with("mask"){49}else{44}}},
   49=>{write!(out,"<defs><clipPath id=\"draw-clip-{}\"/></defs>",self.masked.unwrap())?;self.clips|=1<<self.depth;self.phase=44;},
   48=>{let id=&node.unwrap().groups[self.depth].id;match plan.nodes.get(self.scan).filter(|other|other.groups.get(self.depth).is_some_and(|group|&group.id==id)){Some(other)=>{if other.visible&&other.opacity>0.0&&grow(&mut self.region,other,self.part,self.depth,&mut self.bounds_path){self.part+=1;}else{self.part=0;self.scan+=1;}},None=>{let effect=node.unwrap().groups[self.depth].effect.unwrap();let pad=spread(&effect);let[x0,y0,x1,y1]=self.region;let[x,y,w,h]=if x0<=x1&&y0<=y1{[x0-pad,y0-pad,x1-x0+2.0*pad,y1-y0+2.0*pad]}else{self.limits.view_box};write!(out,"<defs><filter id=\"draw-effect-{}-{}\" filterUnits=\"userSpaceOnUse\" x=\"{x:.4}\" y=\"{y:.4}\" width=\"{w:.4}\" height=\"{h:.4}\" color-interpolation-filters=\"sRGB\">",self.node,self.depth)?;if effect.blur>0.0{write!(out,"<feGaussianBlur stdDeviation=\"{}\"{}/>",effect.blur,if effect.shadow.is_some(){" result=\"object\""}else{""})?;}self.phase=47;}}},
   47=>{if let Some(effect)=node.unwrap().groups[self.depth].effect{if let Some(shadow)=effect.shadow{let input=if effect.blur>0.0{"object"}else{"SourceGraphic"};let[red,green,blue,alpha]=shadow.color;write!(out,"<feColorMatrix in=\"{input}\" type=\"matrix\" values=\"0 0 0 0 {red} 0 0 0 0 {green} 0 0 0 0 {blue} 0 0 0 {alpha} 0\"/><feGaussianBlur stdDeviation=\"{}\"/><feOffset dx=\"{}\" dy=\"{}\" result=\"shadow\"/><feMerge><feMergeNode in=\"shadow\"/><feMergeNode in=\"{input}\"/></feMerge>",shadow.blur,shadow.dx,shadow.dy)?;}}out.write_str("</filter></defs>")?;self.filtered=true;self.phase=44;},
   45=>{let id=&node.unwrap().groups[self.depth].id;match plan.nodes.get(self.scan).filter(|other|other.groups.get(self.depth+1).is_some_and(|group|group.id.strip_suffix("#mask")==Some(id.as_str()))){Some(other)=>{if !other.visible||other.opacity<=0.0||matches!(other.content,DocumentSceneContent::Group{..})||clippable(other,self.depth+1){self.scan+=1;}else{self.phase=44;}},None=>{self.clips|=1<<self.depth;self.phase=44;}}},
   46=>{if let DocumentSceneContent::Path{segments,fill_rule,..}|DocumentSceneContent::Glyphs{segments,fill_rule,..}=&node.unwrap().content{if let Some(segment)=segments.get(self.part){path(out,segment)?;self.part+=1;}else{let[a,b,c,d,e,f]=node.unwrap().transform;write!(out,"\" transform=\"matrix({a} {b} {c} {d} {e} {f})\" clip-rule=\"{}\"/>",fill_rule.as_str())?;self.node+=1;self.phase=1;}}},
   44=>{if node.unwrap().groups[self.depth].effect.is_some()&&!self.filtered{self.scan=self.node;self.part=0;self.region=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];self.phase=48;return Ok(());}self.filtered=false;let blend_mode=node.unwrap().groups[self.depth].blend_mode.as_str();if blend_mode.starts_with("mask")&&self.depth>0&&self.clips>>(self.depth-1)&1==1{self.clip_depth=Some(self.depth);write!(out,"<clipPath id=\"draw-clip-{}\" data-group-id=\"",self.node)?;}else if blend_mode.starts_with("mask"){let[x,y,w,h]=self.limits.view_box;write!(out,"<mask id=\"draw-mask-{}\" mask-type=\"{}\" maskUnits=\"userSpaceOnUse\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" color-interpolation=\"sRGB\" data-group-id=\"",self.node,if blend_mode=="maskLuminance"{"luminance"}else{"alpha"})?;}else{out.write_str("<g data-group-id=\"")?;}self.phase=5;},
   5=>{if escaped(out,&mut self.scalar,&node.unwrap().groups[self.depth].id)?{self.phase=6;}},
   6=>{let group=&node.unwrap().groups[self.depth];if group.blend_mode.starts_with("mask"){out.write_str("\">")?;}else{write!(out,"\" opacity=\"{}\" style=\"isolation:isolate;mix-blend-mode:{}\"",group.opacity,blend(&group.blend_mode))?;if group.effect.is_some(){write!(out," filter=\"url(#draw-effect-{}-{})\"",self.node,self.depth)?;}if let Some(mask)=self.masked{if self.clips>>self.depth&1==1{write!(out," clip-path=\"url(#draw-clip-{mask})\"")?;}else{write!(out," mask=\"url(#draw-mask-{mask})\"")?;}}out.write_str(">")?;}self.groups[self.depth]=(self.node,self.depth);self.depth+=1;self.phase=4;},
   7=>{if escaped(out,&mut self.scalar,&node.unwrap().id)?{self.phase=8;}},
   8=>{let node=node.unwrap();let[a,b,c,d,e,f]=node.transform;write!(out,"\" transform=\"matrix({a} {b} {c} {d} {e} {f})\" opacity=\"{}\" style=\"mix-blend-mode:{}\">",node.opacity,blend(&node.blend_mode))?;self.stop_count=0;self.part=0;self.constant=None;self.stroke_pass=false;self.fill_constant=None;self.patterned=false;self.phase=9;},
   9=>{if let Some(fill)=paint_of(&node.unwrap().content,self.stroke_pass){if let FillStyle::Solid{color}=fill{self.constant=Some(*color);self.phase=11;}else if matches!(fill,FillStyle::Pattern{..}){self.patterned=true;self.asset=0;self.phase=20;return Ok(());}else{let(stops,degenerate)=match fill{FillStyle::LinearGradient{x1,y1,x2,y2,stops}=>(stops,x1==x2&&y1==y2),FillStyle::RadialGradient{r,stops,..}=>(stops,*r==0.0),FillStyle::ConicGradient{stops,..}=>(stops,false),_=>unreachable!()};if stops.len()>64{self.phase=32;return Ok(());}if self.part<stops.len(){let index=self.part;self.part+=1;let mut at=self.stop_count;while at>0&&stops.get(self.stops[at-1]).unwrap().offset>stops.get(index).unwrap().offset{self.stops[at]=self.stops[at-1];at-=1;}self.stops[at]=index;self.stop_count+=1;}else if self.stop_count<=1||degenerate{self.constant=Some(if self.stop_count==0{[0.0;4]}else{stops.get(self.stops[if degenerate{self.stop_count-1}else{0}]).unwrap().color});self.phase=11;}else if matches!(fill,FillStyle::ConicGradient{..}){self.part=0;self.reach=0.0;self.bounds_path=BoundsPath::default();self.phase=50;}else{let kind=match fill{FillStyle::LinearGradient{..}=>"linearGradient",_=>"radialGradient"};write!(out,"<defs><{kind} id=\"draw-{}gradient-{}\" gradientUnits=\"userSpaceOnUse\" ",if self.stroke_pass{"stroke-"}else{""},self.node)?;match fill{FillStyle::LinearGradient{x1,y1,x2,y2,..}=>write!(out,"x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">"),FillStyle::RadialGradient{cx,cy,r,..}=>write!(out,"cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\">"),_=>unreachable!()}?;self.part=0;self.phase=10;}}}else{self.phase=11;}},
   10=>{let fill=match &node.unwrap().content{DocumentSceneContent::Path{fill,stroke,..}|DocumentSceneContent::Glyphs{fill,stroke,..}=>if self.stroke_pass{stroke.as_ref().and_then(|stroke|stroke.paint.as_ref()).unwrap()}else{fill.as_ref().unwrap()},_=>unreachable!()};let(stops,kind)=match fill{FillStyle::LinearGradient{stops,..}=>(stops,"linearGradient"),FillStyle::RadialGradient{stops,..}=>(stops,"radialGradient"),_=>unreachable!()};if self.part<self.stop_count{let stop=stops.get(self.stops[self.part]).unwrap();self.part+=1;write!(out,"<stop offset=\"{}\" stop-color=\"",stop.offset.clamp(0.0,1.0))?;rgb(out,&stop.color)?;write!(out,"\" stop-opacity=\"{}\"/>",stop.color[3])?;}else{write!(out,"</{kind}></defs>")?;self.phase=11;}},
   50=>{let(segments,stroke)=match &node.unwrap().content{DocumentSceneContent::Path{segments,stroke,..}|DocumentSceneContent::Glyphs{segments,stroke,..}=>(segments,stroke),_=>unreachable!()};let Some(FillStyle::ConicGradient{cx,cy,..})=paint_of(&node.unwrap().content,self.stroke_pass)else{unreachable!()};if let Some(segment)=segments.get(self.part){self.reach=self.reach.max(reach(segment,*cx,*cy,&mut self.bounds_path));self.part+=1;}else{let pad=stroke.as_ref().map_or(0.0,|stroke|stroke.width*stroke.miter_limit.unwrap_or(4.0).max(1.0));let r=(self.reach+pad).max(1.0);self.reach=r;let Some(FillStyle::ConicGradient{angle,..})=paint_of(&node.unwrap().content,self.stroke_pass)else{unreachable!()};write!(out,"<defs><pattern id=\"draw-{}gradient-{}\" data-semio-conic=\"{cx} {cy} {angle}",if self.stroke_pass{"stroke-"}else{""},self.node)?;self.part=0;self.phase=52;}},
   52=>{let Some(FillStyle::ConicGradient{cx,cy,stops,..})=paint_of(&node.unwrap().content,self.stroke_pass)else{unreachable!()};if self.part<self.stop_count{let stop=stops.get(self.stops[self.part]).unwrap();let[red,green,blue,alpha]=stop.color;write!(out,";{} {red} {green} {blue} {alpha}",stop.offset)?;self.part+=1;}else{let r=self.reach;let(left,top)=((cx-r).floor(),(cy-r).floor());write!(out,"\" patternUnits=\"userSpaceOnUse\" x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"{}\"><g transform=\"translate({:.4} {:.4})\" shape-rendering=\"crispEdges\">",(cx+r).ceil()-left,(cy+r).ceil()-top,cx-left,cy-top)?;self.part=0;self.phase=51;}},
   51=>{let Some(FillStyle::ConicGradient{angle,stops,..})=paint_of(&node.unwrap().content,self.stroke_pass)else{unreachable!()};if self.part<CONIC_WEDGES{let turn=|step:f64|angle+step/CONIC_WEDGES as f64*std::f64::consts::TAU;let(from,k)=(turn(self.part as f64),2.0*(self.reach+1.0));let at=(self.part as f64+0.5)/CONIC_WEDGES as f64;let order=&self.stops[..self.stop_count];let right=order.partition_point(|&index|stops.get(index).unwrap().offset<=at);let color=if right==0{stops.get(order[0]).unwrap().color}else if right==order.len(){stops.get(order[right-1]).unwrap().color}else{let(a,b)=(stops.get(order[right-1]).unwrap(),stops.get(order[right]).unwrap());let t=(at-a.offset)/(b.offset-a.offset);std::array::from_fn(|channel|a.color[channel]+(b.color[channel]-a.color[channel])*t)};let to=turn(self.part as f64+if color[3]>=1.0&&self.part+1<CONIC_WEDGES{1.0+CONIC_OVERLAP}else{1.0});write!(out,"<path d=\"M0 0L{:.4} {:.4}L{:.4} {:.4}Z\" fill=\"",k*from.cos(),k*from.sin(),k*to.cos(),k*to.sin())?;rgb(out,&color)?;write!(out,"\" fill-opacity=\"{:.4}\"/>",color[3])?;self.part+=1;}else{out.write_str("</g></pattern></defs>")?;self.phase=11;}},
   11=>{if !self.stroke_pass&&matches!(&node.unwrap().content,DocumentSceneContent::Path{stroke:Some(stroke),..}|DocumentSceneContent::Glyphs{stroke:Some(stroke),..} if stroke.paint.is_some()){self.fill_constant=self.constant.take();self.stroke_pass=true;self.stop_count=0;self.part=0;self.phase=9;return Ok(());}self.part=0;match &node.unwrap().content{DocumentSceneContent::Glyphs{path:Some(path),..} if !path.segments.is_empty()=>{let[a,b,c,d,e,f]=path.matrix;write!(out,"<defs><path id=\"draw-baseline-{}\" transform=\"matrix({a} {b} {c} {d} {e} {f})\" d=\"",self.node)?;self.phase=40;},DocumentSceneContent::Glyphs{x,y:_,size,font_family,typography:Some(typography),..}=>{write!(out,"<text xml:space=\"preserve\" x=\"{}\" font-family=\"{}\" font-size=\"{size}\" text-anchor=\"{}\" letter-spacing=\"{}\" data-line-height=\"{}\"",x+typography.box_width.unwrap_or(0.0)*typography.alignment().factor(),font_family.catalog_family(),anchor(typography),typography.letter_spacing_or_default(),typography.line_height_or_default())?;if let Some(width)=typography.box_width{write!(out," data-box-width=\"{width}\"")?;}if typography.italic_or_default(){out.write_str(" font-style=\"italic\"")?;}if typography.weight_or_default()!=400{write!(out," font-weight=\"{}\"",typography.weight_or_default())?;}self.phase=13;},DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}=>{out.write_str("<path d=\"")?;self.phase=12;},DocumentSceneContent::Image{..}=>{self.asset=0;self.phase=20;},_=>{self.phase=31;}}},
   12=>{if let DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=&node.unwrap().content{if let Some(segment)=segments.get(self.part){path(out,segment)?;self.part+=1;}else{out.write_char('"')?;self.phase=13;}}},
   13=>{let(fill_rule,fill,stroke)=match &node.unwrap().content{DocumentSceneContent::Path{fill_rule,fill,stroke,..}|DocumentSceneContent::Glyphs{fill_rule,fill,stroke,..}=>(fill_rule,fill,stroke),_=>unreachable!()};out.write_str(" fill=\"")?;let fill_constant=if self.stroke_pass{self.fill_constant}else{self.constant};if let Some(color)=fill_constant{rgb(out,&color)?;}else if fill.is_some(){write!(out,"url(#draw-gradient-{})",self.node)?;}else{out.write_str("none")?;}write!(out,"\" fill-opacity=\"{}\" fill-rule=\"{}\" stroke=\"",fill_constant.map_or_else(||match fill{Some(FillStyle::Pattern{opacity,..})=>opacity.unwrap_or(1.0),_=>1.0},|c|c[3]),fill_rule.as_str())?;if let Some(stroke)=stroke{let stroke_constant=if self.stroke_pass{self.constant}else{Some(stroke.color)};match stroke_constant{Some(color)=>{rgb(out,&color)?;write!(out,"\" stroke-opacity=\"{}",color[3])?;},None=>{write!(out,"url(#draw-stroke-gradient-{})",self.node)?;if let Some(FillStyle::Pattern{opacity:Some(opacity),..})=&stroke.paint{write!(out,"\" stroke-opacity=\"{opacity}")?;}}}write!(out,"\" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",stroke.width,stroke.cap.as_str(),stroke.join.as_str())?;if let Some(limit)=stroke.miter_limit{write!(out," stroke-miterlimit=\"{limit}\"")?;}if let Some(offset)=stroke.dash_offset{write!(out," stroke-dashoffset=\"{offset}\"")?;}self.phase=if stroke.dash.as_ref().is_some_and(|dash|!dash.is_empty()){14}else{16};}else{out.write_str("none\"")?;self.phase=16;}self.part=0;},
   14=>{out.write_str(" stroke-dasharray=\"")?;self.phase=15;},
   15=>{let stroke=match &node.unwrap().content{DocumentSceneContent::Path{stroke,..}|DocumentSceneContent::Glyphs{stroke,..}=>stroke.as_ref().unwrap(),_=>unreachable!()};let dash=stroke.dash.as_ref().unwrap();if let Some(value)=dash.get(self.part){if self.part>0{out.write_char(' ')?;}write!(out,"{value}")?;self.part+=1;}else{out.write_char('"')?;self.phase=16;}},
   16=>{if let DocumentSceneContent::Glyphs{path:Some(path),..}=&node.unwrap().content{if !path.segments.is_empty(){write!(out,"><textPath href=\"#draw-baseline-{0}\" xlink:href=\"#draw-baseline-{0}\" startOffset=\"{1}\" side=\"{2}\">",self.node,path.start_offset,path.side.as_str())?;self.scalar=0;self.phase=42;return Ok(());}}if matches!(node.unwrap().content,DocumentSceneContent::Glyphs{typography:Some(_),..}){out.write_char('>')?;self.part=0;self.scalar=0;self.phase=17;}else{out.write_str("/></g>")?;self.node+=1;self.phase=1;}},
   40=>{if let DocumentSceneContent::Glyphs{path:Some(path),..}=&node.unwrap().content{if let Some(segment)=path.segments.get(self.part){self::path(out,segment)?;self.part+=1;}else{self.part=0;self.phase=41;}}},
   41=>{if let DocumentSceneContent::Glyphs{x,y,size,font_family,typography,..}=&node.unwrap().content{let typography=typography.unwrap_or_default();write!(out,"\"/></defs><text xml:space=\"preserve\" x=\"{x}\" y=\"{}\" font-family=\"{}\" font-size=\"{size}\" text-anchor=\"{}\" letter-spacing=\"{}\"",y+size,font_family.catalog_family(),anchor(&typography),typography.letter_spacing_or_default())?;if typography.italic_or_default(){out.write_str(" font-style=\"italic\"")?;}if typography.weight_or_default()!=400{write!(out," font-weight=\"{}\"",typography.weight_or_default())?;}self.phase=13;}},
   42=>{if let DocumentSceneContent::Glyphs{content,..}=&node.unwrap().content{if escaped(out,&mut self.scalar,content)?{out.write_str("</textPath></text></g>")?;self.node+=1;self.phase=1;}}},
   17=>{if let DocumentSceneContent::Glyphs{content,x,y,size,typography:Some(typography),lines,..}=&node.unwrap().content{if let Some(&[_,end])=lines.get(self.part){let gap=lines.get(self.part+1).map_or("",|next|&content[end..next[0]]);let join=if gap.contains(['\n','\r']){"newline"}else if gap.is_empty(){"none"}else{"space"};write!(out,"<tspan x=\"{}\" y=\"{}\" data-join=\"{join}\">",x+typography.box_width.unwrap_or(0.0)*typography.alignment().factor(),y+size+self.part as f64*size*typography.line_height_or_default())?;self.phase=18;}else{out.write_str("</text></g>")?;self.node+=1;self.phase=1;}}},
   18=>{if let DocumentSceneContent::Glyphs{content,lines,..}=&node.unwrap().content{let[start,end]=lines[self.part];if escaped(out,&mut self.scalar,&content[start..end])?{self.phase=19;}}},
   19=>{out.write_str("</tspan>")?;self.part+=1;self.phase=17;},
   23=>{if self.patterned{let Some(FillStyle::Pattern{width,height,transform:[a,b,c,d,e,f],..})=paint_of(&node.unwrap().content,self.stroke_pass)else{unreachable!()};write!(out,"<defs><pattern id=\"draw-{}gradient-{}\" patternUnits=\"userSpaceOnUse\" width=\"{width}\" height=\"{height}\" patternTransform=\"matrix({a} {b} {c} {d} {e} {f})\">",if self.stroke_pass{"stroke-"}else{""},self.node)?;open_image(out,self.owners.plan.assets.get(self.asset).and_then(|source|source.picture.as_deref()),*width,*height," image-rendering=\"optimizeSpeed\"")?;self.phase=24;}else if let DocumentSceneContent::Image{width,height,crop,..}=&node.unwrap().content{let(mut wide,mut high)=(*width,*height);if let Some([x,y,across,down])=crop{let[across_all,down_all]=self.owners.plan.assets.get(self.asset).ok_or(std::fmt::Error)?.extent();(wide,high)=(f64::from(across_all),f64::from(down_all));write!(out,"<svg x=\"0\" y=\"0\" width=\"{width}\" height=\"{height}\" viewBox=\"{x} {y} {across} {down}\" preserveAspectRatio=\"none\">")?;}open_image(out,self.owners.plan.assets.get(self.asset).and_then(|source|source.picture.as_deref()),wide,high,"")?;self.phase=24;}},
   24 if self.owners.image_uri.is_none()=>{let picture=self.owners.plan.assets.get(self.asset).and_then(|source|source.picture.as_deref()).ok_or(std::fmt::Error)?;let bytes=&picture.file.as_ref().ok_or(std::fmt::Error)?.bytes;if self.image_at<bytes.len(){let end=bytes.len().min(self.image_at+PAGE/4*3);for group in bytes[self.image_at..end].chunks(3){out.write_bytes(&semio_framework_value::bytes::base64_word(group))?;}self.image_at=end;}else{self.phase=27;}},
   24=>{let uri=self.owners.image_uri.as_ref().unwrap();if self.image_at<uri.len(){let part=uri.bytes().retained_bytes().contiguous_at(self.image_at).ok_or(std::fmt::Error)?;let count=part.len().min(PAGE).min(uri.len()-self.image_at);if count==0{return Err(std::fmt::Error)}out.write_bytes(&part[..count])?;self.image_at+=count;}else{self.phase=25;}},
   27=>{if self.patterned{out.write_str("\"/></pattern></defs>")?;self.patterned=false;self.phase=11;return Ok(());}out.write_str(if matches!(node.unwrap().content,DocumentSceneContent::Image{crop:Some(_),..}){"\"/></svg></g>"}else{"\"/></g>"})?;self.node+=1;self.phase=1;},
   29=>{if self.depth>0{self.depth-=1;let(n,g)=self.groups[self.depth];out.write_str(match self.clip_depth{Some(clip) if clip==self.depth=>{self.clip_depth=None;"</clipPath>"}Some(clip) if clip<self.depth=>"",_=>if plan.nodes[n].groups[g].blend_mode.starts_with("mask"){"</mask>"}else{"</g>"}})?;}else{out.write_str("</svg>")?;self.phase=30;}},
   _=>{},
  }Ok(())})();formatting.map_err(|_|"drawing.export.svg-scalar-fragment-exceeds-capacity")?;
  match self.phase{
   20 => {
       let Some(source) = self.owners.plan.assets.get(self.asset) else { return Err("drawing.export.missing-authoritative-svg-image"); };
       let content = &self.owners.plan.nodes[self.node].content;
       let wanted = match content {
           DocumentSceneContent::Image { asset, .. } if !self.patterned => &source.id == asset,
           _ => match paint_of(content, self.stroke_pass) { Some(FillStyle::Pattern { asset, .. }) => asset.eq_str(&source.id), _ => unreachable!() },
       };
       if !wanted { self.asset += 1; return Ok(true); }
       if source.picture.as_ref().is_some_and(|picture|picture.file.is_some()) { self.image_at = 0; self.phase = 23; return Ok(true); }
       if !storage.copy(std::mem::size_of::<Encoder>() + std::mem::size_of::<PagedRasterLease>()) { return Ok(false); }
       let lease = PagedRasterLease(source.image.clone());
       let worker = match PagedRasterUriWork::new(lease, self.limits.max_output_bytes, self.limits.max_output_bytes) {
           Ok(worker) => worker,
           Err((_error, image)) => { self.owners.rejected_image = Some(image); return Err("SVG PNG encoder refused image"); }
       };
       self.owners.encoder = Some(SvgEncoder(worker));
       self.phase = 21;
   }
   21 => {
       let worker = &mut self.owners.encoder.as_mut().unwrap().0;
       let Storage::Original(work, effect) = storage else { return Err("SVG PNG worker requires an original effect"); };
       let grant=work.child_grant();
       let demand=if worker.output_ready(){RetirementDemand { copy_bytes: std::mem::size_of::<semio_framework_value::paged::PagedBytes<{usize::MAX}>>(), depth: 1, ..Default::default() }}else{worker.demands(PAGE).map_err(|_|"SVG PNG demand refused")?};
       if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){work.require_child(demand)?;return Ok(false)}
       if worker.output_ready(){
           if !effect.performed(1).map_err(|_|"SVG PNG work refused")? { return Ok(false); }
           let turn=worker.take_output(grant);
           let Some((uri,progress))=turn.result.map_err(|_|"SVG PNG URI transfer failed")? else { return Err("SVG PNG URI transfer refused"); };
           work.consume_child(progress)?;
           self.owners.image_uri=Some(uri);self.image_at=0;self.phase=22;
       }else{
           let maximum=effect.remaining_work_units().map_err(|_|"SVG PNG work refused")?;
           let result=worker.advance(PAGE,&mut effect.reborrow(grant,maximum).map_err(|_|"SVG PNG effect refused")?);
           let progress=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
           work.consume_child(progress)?;
           result.map_err(|_|"SVG PNG encoding failed")?;
       }
   }
   22 => {
       if storage.slot(&mut self.owners.retired_encoders, "SVG encoder archive allocation refused")? {
           if let Err(encoder) = storage.push(&mut self.owners.retired_encoders, self.owners.encoder.take().unwrap()) {
               self.owners.encoder = Some(encoder);
               return Err("SVG encoder archive reservation lost");
           }
           self.phase = 23;
       }
   }
   25 => {
       if storage.slot(&mut self.owners.retired_uris, "SVG image archive allocation refused")? {
           if let Err(uri) = storage.push(&mut self.owners.retired_uris, self.owners.image_uri.take().unwrap()) {
               self.owners.image_uri = Some(uri);
               return Err("SVG image archive reservation lost");
           }
           self.phase = 27;
       }
   }
   31 => return Err("SVG requires resolved authored geometry"),
   32 => return Err("SVG retained source capacity exceeded"),
   _=>{},
  }Ok(true)
 }
 fn progress(&self) -> SvgWriteProgress {
    SvgWriteProgress { phase: if self.done() { "complete" } else { "writing" }, nodes: self.node, bytes: self.bytes, work: self.work, done: self.done() }
 }
 fn check(&self) -> Result<(), &'static str> {
    if self.cancelled { return Err("SVG writer cancelled"); }
    self.failure.map_or(Ok(()), Err)
 }
 fn advance_step(&mut self, storage: &mut Storage<'_, '_>) -> Result<(), &'static str> {
    if self.work >= self.limits.max_work { self.failure=Some("drawing.export.svg-work-limit-exceeded"); return Err("drawing.export.svg-work-limit-exceeded"); }
    let (result,performed)=match storage {
        Storage::Original(work,effect)=>{
            let before=effect.performed_work();
            let maximum=effect.remaining_work_units().map_err(|_|"SVG work refused")?.min(self.limits.max_work-self.work);
            let grant=work.child_grant();
            let result=self.step(&mut Storage::Original(work,&mut effect.reborrow(grant,maximum).map_err(|_|"SVG work refused")?));
            (result,u64::try_from(effect.performed_work()-before).unwrap_or(u64::MAX))
        }
        Storage::Standalone=>(self.step(storage),0),
    };
    match result {
        Ok(completed) => { self.work=self.work.saturating_add(performed.max(u64::from(completed))); Ok(()) }
        Err(error) => { self.work=self.work.saturating_add(performed); self.failure = Some(error); Err(error) }
    }
 }
 pub fn advance(&mut self, grant: usize) -> Result<SvgWriteProgress, String> {
    use semio_framework_pixels::{BlockingTurns,EffectTurns};
    use semio_framework_value::RetainedCloneGrant;
    if grant == 0 || grant as u128 > 9007199254740991 { return Err("Invalid SVG work grant".into()); }
    self.check()?;
    let authority=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};
    let start=self.work;
    for _ in 0..grant {
        if self.done() || self.work.saturating_sub(start)>=grant as u64 { break; }
        let remaining=(grant as u64).saturating_sub(self.work.saturating_sub(start));
        let mut turns=BlockingTurns::new(remaining);
        turns.turn(authority,|effect| {
            let before=effect.performed_work();
            let mut work=RetainedWorkLedger::new(authority);
            let result=self.advance_step(&mut Storage::Original(&mut work,effect));
            if effect.performed_work()==before { effect.performed(1).map_err(|_|"SVG work refused")?; }
            result
        }).map_err(|error|error.to_string())??;
    }
    Ok(self.progress())
 }
 /// 📗️ Writes SVG pages and embedded image bytes under the original caller’s grant.
 pub fn advance_original(&mut self, cx: &mut StepContext<'_>) -> Result<SvgWriteProgress, OriginalWorkFailure<DocumentSceneError>> {
    OriginalWorkFailure::qualify(cx)?;
    if cx.is_cancelled() {
        OriginalWorkFailure::fold(cx, Some(DocumentSceneError::Cancelled), Default::default(), 0)?;
    }
    while !cx.should_yield() {
        let idle = self.progress();
        let status = self.check();
        if status.is_ok() && idle.done { return Ok(idle); }
        let demand = if status.is_err() || self.work >= self.limits.max_work {
            Ok(true)
        } else {
            self.next_demand().and_then(|demand| cx.admit_work_step(demand))
        };
        if matches!(demand, Ok(false)) { return Ok(idle); }
        let before = cx.fuel_remaining();
        advance_original_scene(cx, idle, |work, effect| {
            if let Err(error) = &demand { return SceneUnit { result: Err(DocumentSceneError::Refused(error.clone())), cpu: 0, semantic: 0, stop: true }; }
            if let Err(error) = status { return SceneUnit { result: Err(DocumentSceneError::literal(error)), cpu: 0, semantic: 0, stop: true }; }
            let result = self.advance_step(&mut Storage::Original(work, effect)).map_err(DocumentSceneError::literal);
            work.note_source(true);
            SceneUnit { result: result.map(|()| self.progress()), cpu: 1, semantic: 0, stop: true }
        }).result?;
        if before == cx.fuel_remaining() { break; }
    }
    Ok(self.progress())
 }
 pub fn result(&self)->Result<&Pages,&str>{if self.cancelled||self.failure.is_some()||!self.done(){Err("SVG output incomplete or cancelled")}else{Ok(&self.owners.pages)}}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn into_retirement(mut self)->(SvgWriteRetirement,Option<Pages>){let pages=(!self.cancelled&&self.failure.is_none()&&self.done()).then(||std::mem::take(&mut self.owners.pages));self.cancelled=true;(SvgWriteRetirement::new(self),pages)}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
