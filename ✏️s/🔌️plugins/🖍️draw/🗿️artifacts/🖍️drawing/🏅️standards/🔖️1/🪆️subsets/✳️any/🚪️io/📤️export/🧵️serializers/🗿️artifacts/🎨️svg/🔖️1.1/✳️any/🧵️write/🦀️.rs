//! 🧵️ Resolved scene custody emits scalar SVG fragments and segmented byte owners.
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene, SceneUnit, DocumentScenePlan, DocumentSceneContent, DocumentSceneError};
use semio_s_artifact_draw_drawing_model::{FillStyle, PathSegment};
use semio_framework_pixels::{png_encoding::{PagedPngDataUri,PagedRasterUriWork}, retirement::PagedRasterLease};
use semio_framework_value::retirement::RetirementCursor;
use semio_framework_job::{OriginalWorkFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retirement::RetireOwned, work::RetainedWorkLedger};
use semio_framework_value_persistent::list::PagedList;
use std::fmt::Write;
use semio_s_artifact_draw_drawing_io::byte_writer::{Fragment, PAGE};
use crate::writer_work::Storage;
type Pages=PagedList<Vec<u8>,{usize::MAX}>;
type Encoder=SvgEncoder;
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
pub struct SvgWriteJob{owners:Owners,failure:Option<&'static str>,limits:SvgWriteLimits,pending:Fragment,phase:u8,node:usize,common:usize,depth:usize,groups:[(usize,usize);32],scalar:usize,part:usize,asset:usize,stops:[usize;64],stop_count:usize,constant:Option<[f64;4]>,image_at:usize,bytes:usize,work:u64,cancelled:bool}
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
fn blend(value:&str)->&str{match value{"colorDodge"=>"color-dodge","colorBurn"=>"color-burn","hardLight"=>"hard-light","softLight"=>"soft-light",_=>value}}
fn path(out:&mut Fragment,segment:&PathSegment)->std::fmt::Result{match segment{PathSegment::Move{to:[x,y]}=>write!(out,"M{x} {y} "),PathSegment::Line{to:[x,y]}=>write!(out,"L{x} {y} "),PathSegment::Quad{ctrl:[x1,y1],to:[x,y]}=>write!(out,"Q{x1} {y1} {x} {y} "),PathSegment::Cubic{ctrl1:[x1,y1],ctrl2:[x2,y2],to:[x,y]}=>write!(out,"C{x1} {y1} {x2} {y2} {x} {y} "),PathSegment::Arc{rx,ry,rotation,large_arc,sweep,to:[x,y]}=>write!(out,"A{rx} {ry} {rotation} {} {} {x} {y} ",u8::from(*large_arc),u8::from(*sweep)),PathSegment::Close=>out.write_str("Z ")}}
impl SvgWriteJob{
 pub fn new(plan:DocumentScenePlan,limits:SvgWriteLimits)->Self{let failure=(!limits.view_box.iter().all(|n|n.is_finite())||limits.view_box[2]<=0.0||limits.view_box[3]<=0.0||!(64..=67108864).contains(&limits.max_output_bytes)||!(1..=1000000000).contains(&limits.max_work)).then_some("Invalid SVG writer limits");Self{owners:Owners{plan,pages:Pages::new(),encoder:None,image_uri:None,retired_encoders:PagedList::new(),retired_uris:PagedList::new(),rejected_image:None,spare:Vec::new()},failure,limits,pending:Fragment::default(),phase:0,node:0,common:0,depth:0,groups:[(0,0);32],scalar:0,part:0,asset:0,stops:[0;64],stop_count:0,constant:None,image_at:0,bytes:0,work:0,cancelled:false}}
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
            if self.bytes == self.limits.max_output_bytes { return Err("SVG output byte limit exceeded"); }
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
   3=>{if self.depth>self.common{self.depth-=1;out.write_str("</g>")?;}else{self.phase=4;}},
   4=>{if self.depth<node.unwrap().groups.len(){out.write_str("<g data-group-id=\"")?;self.phase=5;}else{out.write_str("<g data-layer-id=\"")?;self.phase=7;}},
   5=>{if escaped(out,&mut self.scalar,&node.unwrap().groups[self.depth].id)?{self.phase=6;}},
   6=>{let group=&node.unwrap().groups[self.depth];write!(out,"\" opacity=\"{}\" style=\"isolation:isolate;mix-blend-mode:{}\">",group.opacity,blend(&group.blend_mode))?;self.groups[self.depth]=(self.node,self.depth);self.depth+=1;self.phase=4;},
   7=>{if escaped(out,&mut self.scalar,&node.unwrap().id)?{self.phase=8;}},
   8=>{let node=node.unwrap();let[a,b,c,d,e,f]=node.transform;write!(out,"\" transform=\"matrix({a} {b} {c} {d} {e} {f})\" opacity=\"{}\" style=\"mix-blend-mode:{}\">",node.opacity,blend(&node.blend_mode))?;self.stop_count=0;self.part=0;self.constant=None;self.phase=9;},
   9=>{let fill=match &node.unwrap().content{DocumentSceneContent::Path{fill,..}|DocumentSceneContent::Glyphs{fill,..}=>fill.as_ref(),_=>None};if let Some(fill)=fill{if let FillStyle::Solid{color}=fill{self.constant=Some(*color);self.phase=11;}else{let(stops,degenerate)=match fill{FillStyle::LinearGradient{x1,y1,x2,y2,stops}=>(stops,x1==x2&&y1==y2),FillStyle::RadialGradient{r,stops,..}=>(stops,*r==0.0),_=>unreachable!()};if stops.len()>64{self.phase=32;return Ok(());}if self.part<stops.len(){let index=self.part;self.part+=1;let mut at=self.stop_count;while at>0&&stops.get(self.stops[at-1]).unwrap().offset>stops.get(index).unwrap().offset{self.stops[at]=self.stops[at-1];at-=1;}self.stops[at]=index;self.stop_count+=1;}else if self.stop_count<=1||degenerate{self.constant=Some(if self.stop_count==0{[0.0;4]}else{stops.get(self.stops[if degenerate{self.stop_count-1}else{0}]).unwrap().color});self.phase=11;}else{let kind=match fill{FillStyle::LinearGradient{..}=>"linearGradient",_=>"radialGradient"};write!(out,"<defs><{kind} id=\"draw-gradient-{}\" gradientUnits=\"userSpaceOnUse\" ",self.node)?;match fill{FillStyle::LinearGradient{x1,y1,x2,y2,..}=>write!(out,"x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">"),FillStyle::RadialGradient{cx,cy,r,..}=>write!(out,"cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\">"),_=>unreachable!()}?;self.part=0;self.phase=10;}}}else{self.phase=11;}},
   10=>{let fill=match &node.unwrap().content{DocumentSceneContent::Path{fill,..}|DocumentSceneContent::Glyphs{fill,..}=>fill.as_ref().unwrap(),_=>unreachable!()};let(stops,kind)=match fill{FillStyle::LinearGradient{stops,..}=>(stops,"linearGradient"),FillStyle::RadialGradient{stops,..}=>(stops,"radialGradient"),_=>unreachable!()};if self.part<self.stop_count{let stop=stops.get(self.stops[self.part]).unwrap();self.part+=1;write!(out,"<stop offset=\"{}\" stop-color=\"",stop.offset.clamp(0.0,1.0))?;rgb(out,&stop.color)?;write!(out,"\" stop-opacity=\"{}\"/>",stop.color[3])?;}else{write!(out,"</{kind}></defs>")?;self.phase=11;}},
   11=>{self.part=0;match &node.unwrap().content{DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}=>{out.write_str("<path d=\"")?;self.phase=12;},DocumentSceneContent::Image{..}=>{self.asset=0;self.phase=20;},_=>{self.phase=31;}}},
   12=>{if let DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=&node.unwrap().content{if let Some(segment)=segments.get(self.part){path(out,segment)?;self.part+=1;}else{out.write_char('"')?;self.phase=13;}}},
   13=>{let(fill_rule,fill,stroke)=match &node.unwrap().content{DocumentSceneContent::Path{fill_rule,fill,stroke,..}|DocumentSceneContent::Glyphs{fill_rule,fill,stroke,..}=>(fill_rule,fill,stroke),_=>unreachable!()};out.write_str(" fill=\"")?;if let Some(color)=self.constant{rgb(out,&color)?;}else if fill.is_some(){write!(out,"url(#draw-gradient-{})",self.node)?;}else{out.write_str("none")?;}write!(out,"\" fill-opacity=\"{}\" fill-rule=\"{}\" stroke=\"",self.constant.map_or(1.0,|c|c[3]),fill_rule.as_str())?;if let Some(stroke)=stroke{rgb(out,&stroke.color)?;write!(out,"\" stroke-opacity=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",stroke.color[3],stroke.width,stroke.cap.as_str(),stroke.join.as_str())?;self.phase=if stroke.dash.as_ref().is_some_and(|dash|!dash.is_empty()){14}else{16};}else{out.write_str("none\"")?;self.phase=16;}self.part=0;},
   14=>{out.write_str(" stroke-dasharray=\"")?;self.phase=15;},
   15=>{let stroke=match &node.unwrap().content{DocumentSceneContent::Path{stroke,..}|DocumentSceneContent::Glyphs{stroke,..}=>stroke.as_ref().unwrap(),_=>unreachable!()};let dash=stroke.dash.as_ref().unwrap();if let Some(value)=dash.get(self.part){if self.part>0{out.write_char(' ')?;}write!(out,"{value}")?;self.part+=1;}else{out.write_char('"')?;self.phase=16;}},
   16=>{out.write_str("/></g>")?;self.node+=1;self.phase=1;},
   23=>{if let DocumentSceneContent::Image{width,height,..}=&node.unwrap().content{write!(out,"<image x=\"0\" y=\"0\" width=\"{width}\" height=\"{height}\" preserveAspectRatio=\"none\" xlink:href=\"")?;self.phase=24;}},
   24=>{let uri=self.owners.image_uri.as_ref().unwrap();if self.image_at<uri.len(){let part=uri.bytes().retained_bytes().contiguous_at(self.image_at).ok_or(std::fmt::Error)?;let count=part.len().min(PAGE).min(uri.len()-self.image_at);if count==0{return Err(std::fmt::Error)}out.write_bytes(&part[..count])?;self.image_at+=count;}else{self.phase=25;}},
   27=>{out.write_str("\"/></g>")?;self.node+=1;self.phase=1;},
   29=>{if self.depth>0{self.depth-=1;out.write_str("</g>")?;}else{out.write_str("</svg>")?;self.phase=30;}},
   _=>{},
  }Ok(())})();formatting.map_err(|_|"SVG scalar fragment exceeds capacity")?;
  match self.phase{
   20 => {
       let DocumentSceneContent::Image { asset, .. } = &self.owners.plan.nodes[self.node].content else { unreachable!() };
       let Some(source) = self.owners.plan.assets.get(self.asset) else { return Err("Missing authoritative SVG image"); };
       if &source.id != asset { self.asset += 1; return Ok(true); }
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
    if self.work >= self.limits.max_work { self.failure=Some("SVG work limit exceeded"); return Err("SVG work limit exceeded"); }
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
