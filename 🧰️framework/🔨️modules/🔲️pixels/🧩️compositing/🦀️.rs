//! 🧩️ Isolated RGBA compositing following https://www.w3.org/TR/compositing-1/.
use crate::{editing::{validate_extent,validate_image,PixelEditError,PixelProgress,MAX_IMAGE_SIDE},RasterImage};
use crate::retirement::{RasterLease,RasterSourceLease,MaskLease,validate_raster_source};
use semio_framework_2d::physical_work_retirement;
use std::{collections::BTreeMap,sync::Arc};
use semio_framework_pixels_adjust::Kernel;
pub use semio_framework_pixels_adjust::{Channel,Distribution,Effect};
use semio_framework_value::{work::RetainedWorkLedger,RetirementDemand};

pub type CompositeAffine = [f64;6];
#[path="📐️frames/🦀️.rs"]
pub mod frames;
#[path="✨️effect/🦀️.rs"]
pub mod effect;
#[path="🔲️tiles/🦀️.rs"]
pub mod tiles;
use tiles::{CompositeRect,CompositeRefresh,tile_rect};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompositeBlend {Normal,Multiply,Screen,Overlay,Darken,Lighten,ColorDodge,ColorBurn,HardLight,SoftLight,Difference,Exclusion,Hue,Saturation,Color,Luminosity,MaskAlpha,MaskLuminance}

impl CompositeBlend {
    /// 🎭️ Whether a group with this blend paints nothing and only keeps the backdrop where it covers it.
    pub const fn masks(self)->bool{matches!(self,Self::MaskAlpha|Self::MaskLuminance)}
}

impl std::str::FromStr for CompositeBlend {
    type Err=PixelEditError;
    fn from_str(value:&str)->Result<Self,Self::Err>{
        Ok(match value {
            "normal"=>Self::Normal,"multiply"=>Self::Multiply,"screen"=>Self::Screen,"overlay"=>Self::Overlay,
            "darken"=>Self::Darken,"lighten"=>Self::Lighten,"colorDodge"=>Self::ColorDodge,"colorBurn"=>Self::ColorBurn,
            "hardLight"=>Self::HardLight,"softLight"=>Self::SoftLight,"difference"=>Self::Difference,"exclusion"=>Self::Exclusion,
            "hue"=>Self::Hue,"saturation"=>Self::Saturation,"color"=>Self::Color,"luminosity"=>Self::Luminosity,"maskAlpha"=>Self::MaskAlpha,"maskLuminance"=>Self::MaskLuminance,
            _=>return Err(PixelEditError::Invalid("Unknown blend mode")),
        })
    }
}

#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositeMask {pub width:u32,pub height:u32,pub coverage:MaskLease,pub transform:CompositeAffine,pub invert:bool}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub enum CompositeContent {Pixels(String),Group(Vec<CompositeLayer>),Adjustment {brightness:f64,contrast:f64},Effect(Effect)}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositeLayer {pub opacity:f64,pub blend:CompositeBlend,pub visible:bool,pub clipping:bool,pub transform:CompositeAffine,pub mask:Option<CompositeMask>,pub content:CompositeContent}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositeInput {pub width:u32,pub height:u32,pub origin:[f64;2],pub images:BTreeMap<String,RasterSourceLease>,pub layers:Vec<CompositeLayer>}

#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
struct Mask {pub width:u32,pub height:u32,pub coverage:MaskLease,inverse:CompositeAffine,invert:bool}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
struct Style {pub opacity:f64,pub blend:CompositeBlend,pub mask:Option<Mask>,pub atop:bool}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
enum Command {Begin,Commit,Draw {image:RasterSourceLease,inverse:CompositeAffine,style:Style},End(Style),Adjust {slope:f64,intercept:f64,style:Style},Effect {kernel:Kernel,style:Style}}
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)] pub struct Step {depth:usize,command:Command,bounds:CompositeRect}
const IDENTITY:CompositeAffine=[1.0,0.0,0.0,1.0,0.0,0.0];
const TILE:usize=256;
/// 🖼️ Largest canvas a banded composite covers: one row of tiles is held at a time, so it exceeds the contiguous image budget.
pub const MAX_CANVAS_PIXELS:usize=64*1024*1024;

/// 📐️ Admits the extent of a banded canvas and returns its pixel count.
pub fn validate_canvas(width:u32,height:u32)->Result<usize,PixelEditError>{
    let count=u64::from(width)*u64::from(height);
    if width==0||height==0||width>MAX_IMAGE_SIDE||height>MAX_IMAGE_SIDE||count>MAX_CANVAS_PIXELS as u64{return Err(PixelEditError::Invalid("Image extent exceeds the pixel budget"));}
    Ok(count as usize)
}

pub fn multiply(a:CompositeAffine,b:CompositeAffine)->CompositeAffine {
    [a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]]
}
pub fn inverse(m:CompositeAffine)->Result<CompositeAffine,PixelEditError> {
    let det=m[0]*m[3]-m[1]*m[2];
    if !m.iter().all(|v|v.is_finite())||!det.is_finite()||det.abs()<1e-12 {return Err(PixelEditError::Invalid("Transform must be finite and invertible"));}
    let out=[m[3]/det,-m[1]/det,-m[2]/det,m[0]/det,(m[2]*m[5]-m[3]*m[4])/det,(m[1]*m[4]-m[0]*m[5])/det];
    if !out.iter().all(|v|v.is_finite()){return Err(PixelEditError::Invalid("Inverse transform exceeds numeric limits"));}
    Ok(out)
}
fn index_at(m:&CompositeAffine,x:f64,y:f64,width:u32,height:u32)->Option<usize> {
    let px=(m[0]*x+m[2]*y+m[4]).floor();let py=(m[1]*x+m[3]*y+m[5]).floor();
    (px>=0.0&&px<f64::from(width)&&py>=0.0&&py<f64::from(height)).then(||py as usize*width as usize+px as usize)
}
fn coverage(mask:&Option<Mask>,x:f64,y:f64)->f64 {
    let Some(mask)=mask else {return 1.0;};
    let value=index_at(&mask.inverse,x,y,mask.width,mask.height).map_or(0.0,|i|f64::from(mask.coverage[i])/255.0);
    if mask.invert {1.0-value}else{value}
}
fn luminosity(c:[f64;3])->f64 {0.3*c[0]+0.59*c[1]+0.11*c[2]}
fn saturation(c:[f64;3])->f64 {c[0].max(c[1]).max(c[2])-c[0].min(c[1]).min(c[2])}
fn set_luminosity(c:[f64;3],value:f64)->[f64;3] {
    let delta=value-luminosity(c);let mut out=c.map(|v|v+delta);
    let low=out[0].min(out[1]).min(out[2]);let high=out[0].max(out[1]).max(out[2]);
    if low<0.0 {for c in &mut out {*c=value+(*c-value)*value/(value-low);}}
    if high>1.0 {for c in &mut out {*c=value+(*c-value)*(1.0-value)/(high-value);}}
    out
}
fn set_saturation(c:[f64;3],value:f64)->[f64;3] {
    let mut order=[0,1,2];order.sort_by(|a,b|c[*a].total_cmp(&c[*b]));
    let [lo,mid,hi]=order;let mut out=[0.0;3];
    if c[hi]>c[lo] {out[mid]=(c[mid]-c[lo])*value/(c[hi]-c[lo]);out[hi]=value;}
    out
}
fn channel(back:f64,front:f64,mode:CompositeBlend)->f64 {
    use CompositeBlend::*;
    match mode {
        Multiply=>back*front,Screen=>back+front-back*front,
        Overlay=>if back<=0.5{2.0*back*front}else{1.0-2.0*(1.0-back)*(1.0-front)},
        Darken=>back.min(front),Lighten=>back.max(front),
        ColorDodge=>if back==0.0{0.0}else if front==1.0{1.0}else{(back/(1.0-front)).min(1.0)},
        ColorBurn=>if back==1.0{1.0}else if front==0.0{0.0}else{1.0-((1.0-back)/front).min(1.0)},
        HardLight=>if front<=0.5{2.0*back*front}else{1.0-2.0*(1.0-back)*(1.0-front)},
        SoftLight=>if front<=0.5{back-(1.0-2.0*front)*back*(1.0-back)}else{back+(2.0*front-1.0)*((if back<=0.25{((16.0*back-12.0)*back+4.0)*back}else{back.sqrt()})-back)},
        Difference=>(back-front).abs(),Exclusion=>back+front-2.0*back*front,_=>front,
    }
}
fn blend(back:[f64;3],front:[f64;3],mode:CompositeBlend)->[f64;3] {
    use CompositeBlend::*;
    match mode {
        Hue=>set_luminosity(set_saturation(front,saturation(back)),luminosity(back)),
        Saturation=>set_luminosity(set_saturation(back,saturation(front)),luminosity(back)),
        Color=>set_luminosity(front,luminosity(back)),Luminosity=>set_luminosity(back,luminosity(front)),
        _=>std::array::from_fn(|c|channel(back[c],front[c],mode)),
    }
}
fn source_over(back:[f64;4],front:[f64;3],alpha:f64,mode:CompositeBlend)->[f64;4] {
    if mode.masks(){let kept=if mode==CompositeBlend::MaskLuminance{alpha*(0.2126*front[0]+0.7152*front[1]+0.0722*front[2])}else{alpha};return [back[0],back[1],back[2],back[3]*kept];}
    if alpha==0.0{return back;}
    let ba=back[3];let out_alpha=alpha+ba*(1.0-alpha);let mixed=blend([back[0],back[1],back[2]],front,mode);
    let mut out=[0.0;4];
    for c in 0..3 {out[c]=(alpha*((1.0-ba)*front[c]+ba*mixed[c])+(1.0-alpha)*ba*back[c])/out_alpha;}
    out[3]=out_alpha;out
}
fn composite_over(back:[f64;4],front:[f64;3],alpha:f64,style:&Style)->[f64;4] {
    if !style.atop||style.blend.masks(){return source_over(back,front,alpha,style.blend);}
    if back[3]==0.0||alpha==0.0{return back;}
    let mixed=blend([back[0],back[1],back[2]],front,style.blend);
    [back[0]+(mixed[0]-back[0])*alpha,back[1]+(mixed[1]-back[1])*alpha,back[2]+(mixed[2]-back[2])*alpha,back[3]]
}

#[derive(semio_framework_value::RetireOwned)]
struct CompileFrame{at:usize,world:CompositeAffine,enabled:bool,end:Option<Style>,begin:usize,content:CompositeRect,level:usize,run:Option<ClippingRun>}
/// ✂️ The open clipping group of one frame: the base at `base` and the clipped layers above it share one buffer.
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
struct ClippingRun{base:usize,opacity:f64,blend:CompositeBlend,hidden:bool,begin:usize,outer:CompositeRect}
fn layers_at<'a>(mut layers:&'a[CompositeLayer],path:&[usize])->&'a[CompositeLayer]{for index in path{let CompositeContent::Group(children)=&layers[*index].content else{unreachable!()};layers=children;}layers}
fn reserve<T>(values:&mut Vec<T>,needed:usize,minimum:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{if values.capacity()>=needed{return Ok(true);}let target=values.capacity().checked_mul(2).ok_or(PixelEditError::Invalid("Compositor capacity overflow"))?.max(needed).max(minimum);work.reserve_vec(values,target,alloc).map_err(PixelEditError::Invalid)}
fn slot<T>(values:&mut Vec<T>,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{let needed=values.len()+1;if !reserve(values,needed,1,work,alloc)?{return Ok(false);}work.vec_slot(values).map_err(PixelEditError::Invalid)}

/// 🧱️ Incremental tile compositor sharing immutable source assets and retaining a private candidate; one work unit of compositing is one pixel of one command inside a tile it covers.
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositeJob {#[doc(hidden)] pub images:Vec<(String,RasterSourceLease)>,#[doc(hidden)] pub layers:Vec<CompositeLayer>,#[doc(hidden)] pub commands:Vec<Step>,#[doc(hidden)] pub buffers:Vec<Vec<[f64;4]>>,#[doc(hidden)] pub candidate:Option<RasterImage>,#[doc(hidden)] pub origin:[f64;2],#[doc(hidden)] pub width:usize,#[doc(hidden)] pub count:usize,#[doc(hidden)] pub total:usize,tile_at:usize,row:usize,command:usize,offset:usize,active:Vec<u32>,selection:Option<Vec<u32>>,measure_at:usize,view:Option<[f64;4]>,refresh:Option<CompositeRefresh>,damage:tiles::Damage,#[doc(hidden)] pub completed:usize,cancelled:bool,phase:&'static str,failed:Option<PixelEditError>,pending:RetirementDemand,last_work:u64,last_semantic:u64,step_cpu:u64,frames:[CompileFrame;33],path:[usize;32],frame_len:usize,nodes:usize,max_depth:usize,validate_at:usize,buffer_at:usize,refused:Option<Step>,banded:bool,band_top:usize,shift:[u32;2]}
impl CompositeJob {
    pub fn new(input:CompositeInput)->Self{Self::from_parts(input.width,input.height,input.origin,input.images.into_iter().collect(),input.layers,false)}
    /// 🎟️ Retains original ordered image and layer backing for explicitly funded retirement.
    pub fn new_owned(width:u32,height:u32,origin:[f64;2],images:Vec<(String,RasterSourceLease)>,layers:Vec<CompositeLayer>)->Self{Self::from_parts(width,height,origin,images,layers,false)}
    /// 🎞️ Composites a canvas one tile row at a time: read [`CompositeJob::band`], then release it with [`CompositeJob::next_band`]. Pixels equal those of a whole-canvas job.
    pub fn new_banded(width:u32,height:u32,origin:[f64;2],images:Vec<(String,RasterSourceLease)>,layers:Vec<CompositeLayer>)->Self{Self::from_parts(width,height,origin,images,layers,true)}
    fn from_parts(width:u32,height:u32,origin:[f64;2],images:Vec<(String,RasterSourceLease)>,layers:Vec<CompositeLayer>,banded:bool)->Self{let result=(||{let count=if banded{validate_canvas(width,height)?}else{validate_extent(width,height)?};if !origin.iter().all(|v|v.is_finite()){return Err(PixelEditError::Invalid("Origin must contain finite coordinates"));}if images.len()>1024{return Err(PixelEditError::Invalid("Image count exceeds compositor budget"));}Ok(count)})();let(count,failed)=match result{Ok(count)=>(count,None),Err(error)=>(0,Some(error))};Self{images,layers,commands:Vec::new(),buffers:Vec::new(),candidate:Some(RasterImage{width,height,pixels:Vec::new()}),origin,width:width as usize,count,total:0,tile_at:0,row:0,command:0,offset:0,active:Vec::new(),selection:None,measure_at:0,view:None,refresh:None,damage:Default::default(),completed:0,cancelled:false,phase:"validating",failed,pending:RetirementDemand{depth:1,..Default::default()},last_work:0,last_semantic:0,step_cpu:0,frames:std::array::from_fn(|_|CompileFrame{at:0,world:IDENTITY,enabled:true,end:None,begin:0,content:tiles::EMPTY,level:0,run:None}),path:[0;32],frame_len:1,nodes:0,max_depth:0,validate_at:0,buffer_at:0,refused:None,banded,band_top:0,shift:[0;2]}}
    fn command(&mut self,step:Step,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<(),PixelEditError>{match work.vec_push(&mut self.commands,step){Ok(())=>Ok(()),Err((error,value))=>{self.refused=Some(value);Err(PixelEditError::Invalid(error))}}}
    fn prepare(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
     if self.phase=="publication"{self.phase="complete";return Ok(true);}
     if self.phase=="validating"{self.step_cpu=1;if let Some((key,image))=self.images.get(self.validate_at){if self.images[..self.validate_at].iter().any(|(id,_)|id==key){return Err(PixelEditError::Invalid("Image identifiers must be unique"));}validate_raster_source(image)?;self.validate_at+=1;return Ok(true);}self.phase="compiling";return Ok(true);}
     if self.phase=="compiling"{self.step_cpu=1;let depth=self.frame_len-1;let frame=&self.frames[depth];let layers=layers_at(&self.layers,&self.path[..depth]);
      if let Some(run)=frame.run{if frame.at!=run.base&&!layers.get(frame.at).is_some_and(|layer|layer.clipping){if !run.hidden{if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let bounds=self.frames[depth].content;let level=self.frames[depth].level;self.commands[run.begin].bounds=bounds;for step in &mut self.commands[run.begin+1..]{step.bounds=tiles::intersect(step.bounds,bounds);}self.command(Step{depth:level,command:Command::End(Style{opacity:run.opacity,blend:run.blend,mask:None,atop:false}),bounds},work,alloc)?;self.frames[depth].level-=1;}self.frames[depth].content=tiles::union(run.outer,self.frames[depth].content);self.frames[depth].run=None;return Ok(true);}}
      else if let Some([base,above])=layers.get(frame.at..frame.at.saturating_add(2)){if !base.clipping&&above.clipping&&!base.blend.masks()&&(!base.visible||matches!(base.content,CompositeContent::Pixels(_)|CompositeContent::Group(_))){if !base.opacity.is_finite()||!(0.0..=1.0).contains(&base.opacity){return Err(PixelEditError::Invalid("Invalid layer opacity"));}let(opacity,blend)=(base.opacity,base.blend);let hidden=!(frame.enabled&&base.visible&&opacity>0.0);let(at,outer)=(frame.at,frame.content);if !hidden{let level=frame.level+1;if level>63{return Err(PixelEditError::Invalid("Layer nesting exceeds compositor budget"));}if !slot(&mut self.commands,work,alloc)?{return Ok(false);}self.command(Step{depth:level,command:Command::Begin,bounds:tiles::EMPTY},work,alloc)?;self.frames[depth].level=level;self.max_depth=self.max_depth.max(level);}let begin=self.commands.len().saturating_sub(1);let frame=&mut self.frames[depth];frame.run=Some(ClippingRun{base:at,opacity,blend,hidden,begin,outer});frame.content=tiles::EMPTY;return Ok(true);}}
      let frame=&self.frames[depth];if frame.at==layers.len(){if depth==0{if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let bounds=[0,0,self.width as u32,(self.count/self.width) as u32];self.command(Step{depth:0,command:Command::Commit,bounds},work,alloc)?;self.phase="buffers";return Ok(true);}if frame.end.is_some(){if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let style=self.frames[depth].end.take().ok_or(PixelEditError::Invalid("end absent"))?;let masking=style.blend.masks();let bounds=if masking{[0,0,self.width as u32,(self.count/self.width) as u32]}else{tiles::intersect(self.frames[depth].content,tiles::mask_bounds(&style.mask,self.origin,self.width as u32,(self.count/self.width) as u32))};let begin=self.frames[depth].begin;self.commands[begin].bounds=bounds;for step in &mut self.commands[begin+1..]{step.bounds=tiles::intersect(step.bounds,bounds);}if !masking{self.frames[depth-1].content=tiles::union(self.frames[depth-1].content,bounds);}let level=self.frames[depth].level;self.command(Step{depth:level,command:Command::End(style),bounds},work,alloc)?;}self.frame_len-=1;return Ok(true);}let at=frame.at;let layer=&layers[at];if self.nodes>=1024{return Err(PixelEditError::Invalid("Layer count exceeds compositor budget"));}if !layer.opacity.is_finite()||!(0.0..=1.0).contains(&layer.opacity){return Err(PixelEditError::Invalid("Invalid layer opacity"));}inverse(layer.transform)?;let world=multiply(frame.world,layer.transform);let inv=inverse(world)?;let level=frame.level;let base=frame.run.is_some_and(|run|run.base==at);let clipped=frame.run.is_some_and(|run|run.base!=at);let enabled=frame.enabled&&!frame.run.is_some_and(|run|run.hidden);let active=enabled&&layer.visible&&layer.opacity>0.0;let mask=if let Some(mask)=&layer.mask{if mask.coverage.len()!=validate_extent(mask.width,mask.height)?{return Err(PixelEditError::Invalid("Invalid mask coverage"));}inverse(mask.transform)?;Some(Mask{width:mask.width,height:mask.height,coverage:MaskLease(Arc::clone(&mask.coverage.0)),invert:mask.invert,inverse:inverse(multiply(world,mask.transform))?})}else{None};let style=Style{opacity:if base{1.0}else{layer.opacity},blend:if base{CompositeBlend::Normal}else{layer.blend},mask,atop:clipped};
      match &layer.content{CompositeContent::Pixels(key)=>{if layer.blend.masks(){return Err(PixelEditError::Invalid("Mask blend requires a group layer"));}let image=self.images.iter().find(|(id,_)|id==key).map(|(_,image)|image).ok_or(PixelEditError::Invalid("Layer image is missing"))?;if active{if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let(width,height)=(self.width as u32,(self.count/self.width) as u32);let bounds=tiles::intersect(tiles::covered(&inv,[0.0,0.0,f64::from(image.width()),f64::from(image.height())],self.origin,width,height),tiles::mask_bounds(&style.mask,self.origin,width,height));let step=Step{depth:level,command:Command::Draw{image:image.clone(),inverse:inv,style},bounds};self.command(step,work,alloc)?;self.frames[depth].content=tiles::union(self.frames[depth].content,bounds);}},CompositeContent::Group(_)=>{if depth==32||level>=63{return Err(PixelEditError::Invalid("Layer nesting exceeds compositor budget"));}if active&&!slot(&mut self.commands,work,alloc)?{return Ok(false);}if active{self.command(Step{depth:level+1,command:Command::Begin,bounds:tiles::EMPTY},work,alloc)?;}self.frames[depth].at+=1;self.frames[depth+1]=CompileFrame{at:0,world,enabled:active,end:active.then_some(style),begin:self.commands.len().saturating_sub(1),content:tiles::EMPTY,level:level+1,run:None};self.path[depth]=at;self.frame_len+=1;self.max_depth=self.max_depth.max(level+1);self.nodes+=1;return Ok(true);},CompositeContent::Adjustment{brightness,contrast}=>{if !brightness.is_finite()||!contrast.is_finite()||!(-1.0..=1.0).contains(brightness)||!(-1.0..=1.0).contains(contrast){return Err(PixelEditError::Invalid("Adjustment exceeds allowed range"));}let slope=2.0_f64.powf(contrast*4.0);if active{if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let bounds=tiles::intersect(self.frames[depth].content,tiles::mask_bounds(&style.mask,self.origin,self.width as u32,(self.count/self.width) as u32));let step=Step{depth:level,command:Command::Adjust{slope,intercept:(brightness-0.5)*slope+0.5,style},bounds};self.command(step,work,alloc)?;}},CompositeContent::Effect(effect)=>{let kernel=Kernel::new(effect).map_err(|_|PixelEditError::Invalid("Adjustment exceeds allowed range"))?;if active{if !slot(&mut self.commands,work,alloc)?{return Ok(false);}let bounds=tiles::intersect(self.frames[depth].content,tiles::mask_bounds(&style.mask,self.origin,self.width as u32,(self.count/self.width) as u32));let step=Step{depth:level,command:Command::Effect{kernel,style},bounds};self.command(step,work,alloc)?;}}}self.frames[depth].at+=1;self.nodes+=1;return Ok(true);
     }
     if self.phase=="buffers"{if self.buffers.len()<=self.max_depth{if !slot(&mut self.buffers,work,alloc)?{return Ok(false);}work.vec_push(&mut self.buffers,Vec::new()).map_err(|(e,_)|PixelEditError::Invalid(e))?;return Ok(true);}if self.buffer_at<self.buffers.len(){let buffer=&mut self.buffers[self.buffer_at];if buffer.capacity()<TILE&&!work.reserve_vec(buffer,TILE,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}if buffer.len()<TILE{let n=(TILE-buffer.len()).min(16);if !work.copy_bytes(n*std::mem::size_of::<[f64;4]>()){return Ok(false);}buffer.resize(buffer.len()+n,[0.0;4]);return Ok(true);}self.buffer_at+=1;return Ok(true);}if self.active.capacity()<self.commands.len(){return work.reserve_vec(&mut self.active,self.commands.len(),alloc).map_err(PixelEditError::Invalid);}if self.active.len()<self.commands.len(){let n=self.commands.len()-self.active.len();if !work.copy_bytes(n*std::mem::size_of::<u32>()){return Ok(false);}self.active.resize(self.commands.len(),0);return Ok(true);}if self.refresh.is_some(){let needed=tiles::tile_count(self.width as u32,(self.count/self.width) as u32);if self.damage.marks.capacity()<needed{return work.reserve_vec(&mut self.damage.marks,needed,alloc).map_err(PixelEditError::Invalid);}let selection=self.selection.get_or_insert_with(Vec::new);if selection.capacity()<needed{return work.reserve_vec(selection,needed,alloc).map_err(PixelEditError::Invalid);}}self.phase="output";return Ok(true);}
     if self.phase=="damage"{self.step_cpu=1;self.damage_step()?;return Ok(true);}
     if self.phase=="measuring"{self.step_cpu=1;if self.measure_at<self.tiles(){let rect=tile_rect(self.tile(self.measure_at),self.width as u32,(self.count/self.width) as u32);tiles::cull(&self.commands,rect,&mut self.active);let pixels=(rect[2]-rect[0]) as usize*(rect[3]-rect[1]) as usize;self.total=pixels.checked_mul(self.active.len()).and_then(|work|self.total.checked_add(work)).ok_or(PixelEditError::Invalid("Compositing work exceeds numeric limits"))?;self.measure_at+=1;return Ok(true);}self.phase=if self.total==0{"publication"}else{"compositing"};return Ok(true);}
     let output=&mut self.candidate.as_mut().ok_or(PixelEditError::Invalid("candidate absent"))?.pixels;let count=if self.banded{self.width*TILE.min(self.count/self.width)*4}else{self.count*4};if output.capacity()<count&&!work.reserve_vec(output,count,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}if output.len()<count{let n=(count-output.len()).min(4096);if !work.copy_bytes(n){return Ok(false);}output.resize(output.len()+n,0);return Ok(true);}self.phase=if self.refresh.is_some(){"damage"}else{"measuring"};Ok(true)
    }
    /// 🧵️ Runs one command over at most `grant` pixels of one tile row and returns how many it covered; zero means the ledger refused the copy.
    fn render_span(&mut self,grant:usize,work:&mut RetainedWorkLedger)->Result<usize,PixelEditError>{
        let rect=tile_rect(self.tile(self.tile_at),self.width as u32,(self.count/self.width) as u32);
        if self.command==0&&self.row==0&&self.offset==0{tiles::cull(&self.commands,rect,&mut self.active);}
        let(left,columns,rows)=(rect[0] as usize,(rect[2]-rect[0]) as usize,(rect[3]-rect[1]) as usize);
        let line=rect[1] as usize+self.row;let from=left+self.offset;let step=&self.commands[self.active[self.command] as usize];
        let mut n=grant.min(columns-self.offset);
        if matches!(step.command,Command::Commit){
            n=n.min(work.remaining().maximum_copy_bytes/4).max(1);
            if !work.copy_bytes(n*4){return Ok(0);}
        }
        let origin=self.origin;let shift=self.shift;let y=origin[1]+line as f64+0.5;let at_x=|px:usize|origin[0]+px as f64+0.5;let slot=self.offset;
        match &step.command {
            Command::Begin=>self.buffers[step.depth][slot..slot+n].fill([0.0;4]),
            Command::Commit=>{
                let start=((line-self.band_top)*self.width+from)*4;let output=&mut self.candidate.as_mut().ok_or(PixelEditError::Invalid("candidate absent"))?.pixels[start..start+n*4];
                if self.active.len()==1{output.fill(0);}else{
                    let buffer=&mut self.buffers[0][slot..slot+n];
                    for(pixel,target) in output.chunks_exact_mut(4).zip(buffer.iter()){for c in 0..4 {pixel[c]=(target[c].clamp(0.0,1.0)*255.0).round() as u8;}}
                    buffer.fill([0.0;4]);
                }
            }
            Command::Draw {image,inverse,style}=>{
                let(low,high)=tiles::row_span(inverse,origin[0],y,image.width(),image.height(),from,from+n);
                let flat=match image{RasterSourceLease::Contiguous(image)=>Some(image.pixels.as_slice()),RasterSourceLease::Paged(_)|RasterSourceLease::Window(..)=>None};
                let(width,height)=(image.width(),image.height());
                for(px,target) in (low..high).zip(&mut self.buffers[step.depth][low-left..high-left]){
                    let x=at_x(px);
                    if let Some(at)=index_at(inverse,x,y,width,height) {
                        let data:[u8;4]=match flat{Some(pixels)=>pixels.get(at*4..at*4+4).and_then(|data|<[u8;4]>::try_from(data).ok()),None=>image.rgba(at)}.ok_or(PixelEditError::Invalid("Captured raster sample disappeared"))?;
                        let amount=style.opacity*coverage(&style.mask,x,y);
                        let front=std::array::from_fn(|c|f64::from(data[c])/255.0);
                        *target=composite_over(*target,front,f64::from(data[3])/255.0*amount,style);
                    }
                }
            }
            Command::End(style)=>{
                let(below,above)=self.buffers.split_at_mut(step.depth);
                for((px,target),back) in (from..).zip(&above[0][slot..slot+n]).zip(&mut below[step.depth-1][slot..slot+n]){
                    let amount=style.opacity*coverage(&style.mask,at_x(px),y);
                    *back=composite_over(*back,[target[0],target[1],target[2]],target[3]*amount,style);
                }
            }
            Command::Adjust {slope,intercept,style}=>{
                for(px,target) in (from..).zip(&mut self.buffers[step.depth][slot..slot+n]){
                    if target[3]>0.0 {
                        let amount=style.opacity*coverage(&style.mask,at_x(px),y);let back=[target[0],target[1],target[2]];
                        let mixed=blend(back,back.map(|c|(c*slope+intercept).clamp(0.0,1.0)),style.blend);
                        for c in 0..3 {target[c]=back[c]*(1.0-amount)+mixed[c]*amount;}
                    }
                }
            }
            Command::Effect {kernel,style}=>{
                for(px,target) in (from..).zip(&mut self.buffers[step.depth][slot..slot+n]){
                    if target[3]>0.0 {
                        let mut pixel=target.map(|v|(v.clamp(0.0,1.0)*255.0).round() as u8);
                        kernel.apply(&mut pixel,px as u32+shift[0],line as u32+shift[1],255);
                        let amount=style.opacity*coverage(&style.mask,at_x(px),y);let back=[target[0],target[1],target[2]];
                        let mixed=blend(back,std::array::from_fn(|c|f64::from(pixel[c])/255.0),style.blend);
                        for c in 0..3 {target[c]=back[c]*(1.0-amount)+mixed[c]*amount;}
                    }
                }
            }
        }
        self.completed+=n;self.offset+=n;
        if self.offset==columns {
            self.offset=0;self.command+=1;
            if self.command==self.active.len(){
                self.command=0;self.row+=1;
                if self.row==rows{self.row=0;self.tile_at+=1;if self.banded&&rect[2] as usize==self.width&&self.completed<self.total{self.phase="band";}}
            }
        }
        if self.completed==self.total{self.phase="publication";}Ok(n)
    }
    /// 🎞️ Whether a banded job holds finished rows: compositing waits until [`CompositeJob::next_band`].
    pub fn band_ready(&self)->bool{self.banded&&!self.cancelled&&self.failed.is_none()&&matches!(self.phase,"band"|"complete")}
    /// 🎞️ First canvas row and tightly packed RGBA rows of the finished band.
    pub fn band(&self)->Option<(u32,&[u8])>{
        if !self.band_ready(){return None;}
        let rows=TILE.min(self.count/self.width-self.band_top);
        self.candidate.as_ref().and_then(|image|image.pixels.get(..rows*self.width*4)).map(|pixels|(self.band_top as u32,pixels))
    }
    /// 🎞️ Releases the finished band so the next tile row may overwrite it.
    pub fn next_band(&mut self){if self.phase=="band"{self.band_top+=TILE;self.phase="compositing";}}
    pub fn progress(&self)->PixelProgress{PixelProgress{completed:self.completed,total:self.total,done:self.phase=="complete"}}
    pub fn next_work_demand(&self)->RetirementDemand{self.pending}
    pub fn last_turn_work(&self)->u64{self.last_work}
    pub fn last_turn_semantic_work(&self)->u64{self.last_semantic}
    pub fn failure_pending(&self)->bool{self.failed.is_some()}
    pub fn settlement_pending(&self)->bool{matches!(self.phase,"publication"|"complete")}
    pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<PixelProgress,PixelEditError>{self.last_work=0;self.last_semantic=0;if self.cancelled{return Err(PixelEditError::Cancelled);}if let Some(error)=&self.failed{return Err(error.clone());}if !(1..=1_048_576).contains(&budget){return Err(PixelEditError::Invalid("Compositing grant must be between 1 and 1048576"));}if !work.admits_absolute(self.pending){work.require_absolute(self.pending);return Ok(self.progress());}let Some(root)=work.enter()else{self.pending=work.next_demand();return Ok(self.progress());};let result=(||{let mut used=0;while used<budget{if matches!(self.phase,"complete"|"band")||!work.can_step(){break;}let semantic=self.phase=="compositing";self.step_cpu=0;let before=work.receipt();let mut units=1;let result=if semantic{let grant=(budget-used).min(work.remaining().maximum_items.max(1));self.render_span(grant,work).map(|n|{units=n.max(1);n>0})}else{self.prepare(work,alloc)};used+=units;if self.step_cpu>0||!matches!(&result,Ok(false))||work.receipt()!=before{self.last_work+=units as u64;for _ in 0..units{work.note_source(root);}}if semantic&&!matches!(&result,Ok(false)){self.last_semantic+=units as u64;}self.pending=work.next_demand();if let Err(error)=result{self.failed=Some(error.clone());return Err(error);}if work.blocked()||(alloc.is_some()&&!semantic){break;}}Ok(self.progress())})();work.exit();result}
    pub fn cancel(&mut self){self.cancelled=true;}
    pub fn result(&self)->Result<&RasterImage,PixelEditError> {
        if self.cancelled{return Err(PixelEditError::Cancelled);}
        if let Some(error)=&self.failed{return Err(error.clone());}if self.phase!="complete"{return Err(PixelEditError::Incomplete);}
        Ok(self.candidate.as_ref().unwrap())
    }
    pub fn into_retirement(mut self)->(CompositeRetirement,Option<RasterImage>){
        let output=if !self.cancelled&&self.failed.is_none()&&self.phase=="complete"{self.candidate.take()}else{None};self.cancelled=true;
        (CompositeRetirement::new(self),output)
    }
}


semio_framework_value::artifact_retire_leaf!(CompositeBlend);
physical_work_retirement!(CompositeRetirement,CompositeJob);


#[path="🗂️layers/🦀️.rs"]
pub mod layers;
