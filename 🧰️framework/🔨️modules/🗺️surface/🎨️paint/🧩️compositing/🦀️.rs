//! 🧩️ Retained document composites shared by browser and native raster surfaces.
use crate::document::{LayerNodeJson, MaskJson, TransformJson};
use crate::layer_pixel_buffer_key;
use canvas::RasterImage;
use std::sync::Arc;
use semio_framework_pixels::{compositing::{layers::{RasterStackContent,RasterStackInput,RasterStackJob,RasterStackLayer,RasterStackMask,RasterStackTransform},tiles::{tile_rect,CompositePlan,CompositeRefresh},CompositeBlend},editing::PixelProgress,retirement::{MaskLease,RasterLease,RasterSourceLease},RasterImage as PixelImage};
use std::collections::{BTreeMap, HashMap};
use semio_framework_pixels_layer_style::LayerStyle;
use semio_framework_pixels_layer_style_render::{StyleCache,StyledStackJob};
use semio_framework_value::{work::RetainedWorkLedger,RetainedCloneGrant};

const TURN_WORK:u64=1_000_000_000;

/// 🧮️ One composite step is one pixel of one compositing command inside a tile it covers (one layer node, mask chunk or compared pixel run while planning); a frame advances at most this many.
pub const FRAME_COMPOSITE_STEPS:usize=1<<19;
/// 🎞️ The slice a scene build advances itself.
pub const SCENE_COMPOSITE_STEPS:usize=1<<18;

const STOCK:RetainedCloneGrant=RetainedCloneGrant {maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};

fn transform(value:&TransformJson)->RasterStackTransform {RasterStackTransform {x:value.x,y:value.y,a:value.a,b:value.b,c:value.c,d:value.d}}
fn mask(value:&Option<MaskJson>)->Option<RasterStackMask>{value.as_ref().map(|m|RasterStackMask {enabled:m.enabled,linked:m.linked,invert:m.invert,width:m.width,height:m.height,image_key:m.image_key.clone(),transform:transform(&m.transform)})}
pub fn layers(source:&[LayerNodeJson])->Result<Vec<RasterStackLayer>,String>{
    fn visit(source:&[LayerNodeJson],depth:usize,nodes:&mut usize)->Result<Vec<RasterStackLayer>,String>{
        if depth>32{return Err("Layer nesting exceeds compositor budget".into());}
        source.iter().map(|layer|{
            *nodes+=1;if *nodes>1024{return Err("Layer count exceeds compositor budget".into());}
            let (id,clipping,visible,opacity,blend,placement,mask,content)=match layer{
                LayerNodeJson::Pixel {id,clipping,visible,locked:_,opacity,blend_mode,transform,mask:layer_mask,width,height,image_key,style:_}=>
                    (id,*clipping,*visible,*opacity,blend_mode,transform,mask(layer_mask),RasterStackContent::Pixel {width:*width,height:*height,image_key:image_key.clone()}),
                LayerNodeJson::Group {id,clipping,visible,locked:_,opacity,blend_mode,transform,mask:layer_mask,children,style:_}=>
                    (id,*clipping,*visible,*opacity,blend_mode,transform,mask(layer_mask),RasterStackContent::Group(visit(children,depth+1,nodes)?)),
                LayerNodeJson::Adjustment {id,clipping,visible,opacity,blend_mode,transform,adjustment_kind,params}=>{
                    if adjustment_kind!="brightnessContrast"{return Err(format!("Unsupported adjustment {adjustment_kind}"));}
                    (id,*clipping,*visible,*opacity,blend_mode,transform,None,RasterStackContent::BrightnessContrast {brightness:f64::from(params.brightness.unwrap_or(0.0)),contrast:f64::from(params.contrast.unwrap_or(0.0))})
                }
            };
            Ok(RasterStackLayer {clipping,id:id.clone(),visible,opacity:f64::from(opacity),blend_mode:if blend.is_empty(){CompositeBlend::Normal}else{blend.parse().map_err(|e:semio_framework_pixels::editing::PixelEditError|e.to_string())?},transform:transform(placement),mask,content})
        }).collect()
    }
    visit(source,0,&mut 0)
}

fn same_transform(a:&RasterStackTransform,b:&RasterStackTransform)->bool{[a.x,a.y,a.a,a.b,a.c,a.d]==[b.x,b.y,b.a,b.b,b.c,b.d]}
fn same_mask(a:&Option<RasterStackMask>,b:&Option<RasterStackMask>)->bool{match (a,b){(None,None)=>true,(Some(a),Some(b))=>a.enabled==b.enabled&&a.linked==b.linked&&a.invert==b.invert&&a.width==b.width&&a.height==b.height&&a.image_key==b.image_key&&same_transform(&a.transform,&b.transform),_=>false}}
fn same_content(a:&RasterStackContent,b:&RasterStackContent)->bool{match (a,b){
    (RasterStackContent::Pixel {width:w0,height:h0,image_key:k0},RasterStackContent::Pixel {width:w1,height:h1,image_key:k1})=>w0==w1&&h0==h1&&k0==k1,
    (RasterStackContent::Group(a),RasterStackContent::Group(b))=>same_layers(a,b),
    (RasterStackContent::Effect(a),RasterStackContent::Effect(b))=>a==b,
    (RasterStackContent::BrightnessContrast {brightness:b0,contrast:c0},RasterStackContent::BrightnessContrast {brightness:b1,contrast:c1})=>b0==b1&&c0==c1,
    _=>false,
}}
/// 🟰️ Whether two layer trees composite to the same pixels, field by field.
pub fn same_layers(a:&[RasterStackLayer],b:&[RasterStackLayer])->bool{
    a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|a.id==b.id&&a.clipping==b.clipping&&a.visible==b.visible&&a.opacity==b.opacity&&a.blend_mode==b.blend_mode&&same_transform(&a.transform,&b.transform)&&same_mask(&a.mask,&b.mask)&&same_content(&a.content,&b.content))
}

fn referenced(layers:&[RasterStackLayer],buffers:&HashMap<String,Arc<PixelImage>>,images:&mut BTreeMap<String,Arc<PixelImage>>){
    for layer in layers{
        if let Some(image)=layer.mask.as_ref().and_then(|mask|mask.image_key.as_ref()).and_then(|key|buffers.get(key).map(|image|(key,image))){images.insert(image.0.clone(),Arc::clone(image.1));}
        match &layer.content{
            RasterStackContent::Pixel {image_key,..}=>{let key=image_key.clone().unwrap_or_else(||layer_pixel_buffer_key(&layer.id));if let Some(image)=buffers.get(&key){images.insert(key,Arc::clone(image));}}
            RasterStackContent::Group(children)=>referenced(children,buffers,images),
            RasterStackContent::BrightnessContrast {..}|RasterStackContent::Effect(_)=>{}
        }
    }
}

#[derive(Clone,PartialEq,Eq,Default)]
pub enum View {#[default] Composite,Layer(String),Mask(String)}

/// 🔖️ Everything a composite reads: the view, the layer tree and the very image buffers it references; equal revisions composite to equal pixels.
pub struct Revision {view:View,styles:Arc<BTreeMap<String,LayerStyle>>,stack:Arc<Vec<RasterStackLayer>>,images:Vec<(String,Arc<PixelImage>)>}
impl PartialEq for Revision {
    fn eq(&self,other:&Self)->bool{
        self.view==other.view&&self.styles==other.styles&&(Arc::ptr_eq(&self.stack,&other.stack)||same_layers(&self.stack,&other.stack))&&self.images.len()==other.images.len()&&self.images.iter().zip(&other.images).all(|(a,b)|a.0==b.0&&Arc::ptr_eq(&a.1,&b.1))
    }
}

impl Revision {
    /// 💄️ Whether `next` reads the same pictures and differs only in the layer styles.
    fn restyled(&self,next:&Self)->bool{
        self.view==next.view&&self.styles!=next.styles&&same_layers(&self.stack,&next.stack)&&self.images.len()==next.images.len()&&self.images.iter().zip(&next.images).all(|(a,b)|a.0==b.0&&Arc::ptr_eq(&a.1,&b.1))
    }
}

/// 🖼️ A finished composite whose pixels are shared, never copied, with the scene image drawn from them.
pub struct CompositeOutput {pub width:u32,pub height:u32,pub origin:[f64;2],pub pixels:Arc<Vec<u8>>}

/// 🧾️ What the shown pixels are: every tile outside `stale` equals the composite of `plan`.
struct Base {plan:CompositePlan,stale:Vec<u32>}

#[derive(Default)]
pub struct RetainedComposite {
    visible_generation:u64,
    pub output:Option<CompositeOutput>,
    pub image:Option<Arc<RasterImage>>,
    pub pending:bool,
    pub error:Option<String>,
    pub view:View,
    job:Option<RasterStackJob>,
    /// 💄️ The layer styles the next composite paints.
    pub styles:Arc<BTreeMap<String,LayerStyle>>,
    styling:Option<StyledStackJob>,
    /// 🗃️ The styled layers as last rendered; an untouched one is not rendered again.
    style_cache:StyleCache,
    progress:Option<PixelProgress>,
    target:Option<Revision>,
    built:Option<Revision>,
    /// 🔭️ World rectangle in view, composited first.
    pub priority:Option<[f64;4]>,
    base:Option<Base>,
    changed:Option<(usize,[u32;4])>,
    changed_since_job:bool,
    canvas:Vec<u8>,
    masks:Vec<(RasterSourceLease,MaskLease)>,
    shown:usize,
    adopted:bool,
}
impl RetainedComposite {
    pub fn visible_generation(&self)->u64{self.visible_generation}
    fn revision(&self,stack:&Arc<Vec<RasterStackLayer>>,buffers:&HashMap<String,Arc<PixelImage>>)->Revision{
        let mut images=BTreeMap::new();referenced(stack,buffers,&mut images);
        Revision {view:self.view.clone(),styles:Arc::clone(&self.styles),stack:Arc::clone(stack),images:images.into_iter().collect()}
    }
    /// 🔁️ Restarts compositing only when what it reads changed; a job in flight or a finished composite of the same revision is kept.
    pub fn invalidate(&mut self,stack:&Arc<Vec<RasterStackLayer>>,buffers:&HashMap<String,Arc<PixelImage>>){
        let revision=self.revision(stack,buffers);
        let current=if self.pending{self.target.as_ref()}else{self.built.as_ref()};
        if self.error.is_none()&&current==Some(&revision){return;}
        if self.pending&&(self.styling.is_some()||self.job.is_some())&&self.target.as_ref().is_some_and(|target|target.restyled(&revision)){return;}
        self.abandon();self.pending=true;self.error=None;self.progress=None;self.target=Some(revision);
    }
    /// 🎯️ Says that `image` differs from the one it replaces only inside `rect` `[x0,y0,x1,y1]` of its pixels, so that
    /// the next composite compares just that rectangle.
    pub fn changed_within(&mut self,image:&Arc<PixelImage>,rect:[u32;4]){
        let rect=self.changed.map_or(rect,|(_,old)|[old[0].min(rect[0]),old[1].min(rect[1]),old[2].max(rect[2]),old[3].max(rect[3])]);
        self.changed=Some((Arc::as_ptr(image) as usize,rect));self.changed_since_job=true;
    }
    /// 🗃️ Ends the style pass in flight and keeps every layer it or an earlier one finished.
    fn end_styling(&mut self){if let Some(mut styling)=self.styling.take(){self.style_cache=styling.take_cache();}}
    /// ♻️ Drops the job in flight and keeps what the next one can reuse; published tiles stay.
    fn abandon(&mut self){
        self.end_styling();
        let Some(mut job)=self.job.take() else{return};
        if !job.masks().is_empty(){self.masks=job.masks().to_vec();}
        if let Some(composite)=job.composite_mut(){self.canvas=composite.take_canvas();}
    }
    pub fn select(&mut self,view:View){if self.view!=view{self.abandon();self.view=view;if self.output.is_some()||self.image.is_some(){self.visible_generation=self.visible_generation.wrapping_add(1);}self.output=None;self.image=None;self.base=None;self.built=None;self.target=None;self.pending=true;self.error=None;self.progress=None;}}
    pub fn cancel(&mut self){self.abandon();self.target=None;self.pending=false;self.error=None;self.progress=None;}
    pub fn progress_json(&self)->String{serde_json::json!({"pending":self.pending,"completed":self.progress.as_ref().map_or(0,|p|p.completed),"total":self.progress.as_ref().map_or(0,|p|p.total),"error":self.error}).to_string()}
    /// 🫥️ What the job composites: a pixel layer whose picture has not arrived is transparent and a mask whose picture
    /// has not arrived hides nothing, so one missing picture never fails the composite.
    fn input(&self,source:&[RasterStackLayer],buffers:&HashMap<String,Arc<PixelImage>>)->Result<RasterStackInput,String>{
        fn isolated(layers:&[RasterStackLayer],id:&str)->Option<RasterStackLayer>{
            for layer in layers{
                if layer.id==id{let mut result=layer.clone();result.visible=true;return Some(result);}
                if let RasterStackContent::Group(children)=&layer.content{if let Some(child)=isolated(children,id){let mut result=layer.clone();result.visible=true;result.opacity=1.0;result.blend_mode=CompositeBlend::Normal;result.mask=None;result.content=RasterStackContent::Group(vec![child]);return Some(result);}}
            }
            None
        }
        let mut layers=match &self.view{View::Composite=>source.to_vec(),View::Layer(id)|View::Mask(id)=>isolated(source,id).into_iter().collect()};
        let mut images=BTreeMap::new();
        if let View::Mask(id)=&self.view{
            fn contains_id(layers:&[RasterStackLayer],id:&str)->bool{layers.iter().any(|layer|layer.id==id||matches!(&layer.content,RasterStackContent::Group(children) if contains_id(children,id)))}
            let mut white_key="surface-mask-white".to_owned();while buffers.contains_key(&white_key)||contains_id(source,&white_key){white_key.push('_');}
            fn replace(layers:&mut Vec<RasterStackLayer>,id:&str,key:&str,buffers:&HashMap<String,Arc<PixelImage>>){
                for layer in layers.iter_mut(){
                    if layer.id==id{
                        let Some(mask)=layer.mask.take() else{layers.clear();return};
                        let image=mask.image_key.as_ref().and_then(|key|buffers.get(key));
                        let width=mask.width.or_else(||image.map(|i|i.width)).unwrap_or(512);let height=mask.height.or_else(||image.map(|i|i.height)).unwrap_or(512);
                        let identity=RasterStackTransform {x:0.0,y:0.0,a:1.0,b:0.0,c:0.0,d:1.0};
                        let child=RasterStackLayer {clipping:false,id:key.into(),visible:true,opacity:1.0,blend_mode:CompositeBlend::Normal,transform:mask.transform,mask:Some(RasterStackMask {enabled:true,linked:true,invert:mask.invert,width:Some(width),height:Some(height),image_key:mask.image_key,transform:identity}),content:RasterStackContent::Pixel {width:Some(width),height:Some(height),image_key:Some(key.into())}};
                        if !mask.linked{layer.transform=identity;}layer.opacity=1.0;layer.blend_mode=CompositeBlend::Normal;layer.content=RasterStackContent::Group(vec![child]);return;
                    }
                    if let RasterStackContent::Group(children)=&mut layer.content{replace(children,id,key,buffers);}
                }
            }
            replace(&mut layers,id,&white_key,buffers);
            images.insert(white_key,semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(Arc::new(PixelImage {width:1,height:1,pixels:vec![255;4]}))));
        }
        fn collect(layers:&mut [RasterStackLayer],buffers:&HashMap<String,Arc<PixelImage>>,images:&mut BTreeMap<String,semio_framework_pixels::retirement::RasterSourceLease>){
            for layer in layers{
                if let Some(mask)=&layer.mask{if mask.enabled{if let Some(key)=&mask.image_key{match buffers.get(key){Some(image)=>{images.insert(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(Arc::clone(image))));}None=>layer.mask=None}}}}
                match &mut layer.content{
                    RasterStackContent::Pixel {image_key,..}=>{
                        if image_key.is_none(){let key=layer_pixel_buffer_key(&layer.id);if buffers.contains_key(&key){*image_key=Some(key);}}
                        if let Some(key)=image_key{match buffers.get(key){Some(image)=>{images.insert(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(Arc::clone(image))));}None=>if !images.contains_key(key){*image_key=None}}}
                    }
                    RasterStackContent::Group(children)=>collect(children,buffers,images),
                    RasterStackContent::BrightnessContrast {..}|RasterStackContent::Effect(_)=>{}
                }
            }
        }
        collect(&mut layers,buffers,&mut images);Ok(RasterStackInput {layers,images:images.into_iter().collect()})
    }
    pub fn advance(&mut self,budget:usize,layers:&Arc<Vec<RasterStackLayer>>,buffers:&HashMap<String,Arc<PixelImage>>)->Result<PixelProgress,String>{
        if !(1..=1048576).contains(&budget){return Err("Compositing grant must be between 1 and 1048576".into());}
        let budget=budget.min(FRAME_COMPOSITE_STEPS);
        if !self.pending{return self.error.clone().map_or_else(||Ok(self.progress.unwrap_or(PixelProgress {completed:0,total:0,done:true})),Err);}
        let result:Result<PixelProgress,String>=(||{
            if self.job.is_none(){
                if self.target.is_none(){self.target=Some(self.revision(layers,buffers));}
                if self.styles.is_empty(){self.style_cache=StyleCache::default();}
                let input=if self.styles.is_empty()||matches!(self.view,View::Mask(_)){self.input(layers,buffers)?}else{
                    if self.styling.is_none(){let input=self.input(layers,buffers)?;self.styling=Some(StyledStackJob::new(input,(*self.styles).clone(),None).reusing(std::mem::take(&mut self.style_cache)));}
                    let styling=self.styling.as_mut().ok_or_else(||String::from("Compositing lost its style pass"))?;
                    let progress=styling.advance(budget).map_err(|error|error.to_string())?;
                    if !progress.done{self.progress=Some(progress);return Ok(progress);}
                    let input=styling.take_input().map_err(|error|error.to_string())?;
                    self.end_styling();
                    input
                };
                let mut job=RasterStackJob::new(input);
                self.masks.retain(|(image,_)|matches!(image,RasterSourceLease::Contiguous(RasterLease(image)) if buffers.values().any(|current|Arc::ptr_eq(current,image))));
                job.seed_masks(self.masks.clone());
                self.changed_since_job=false;
                job.refresh(CompositeRefresh {plan:self.base.as_ref().map(|base|base.plan.clone()),stale:self.base.as_ref().map_or_else(Vec::new,|base|base.stale.clone()),view:self.priority,canvas:std::mem::take(&mut self.canvas),changed:self.changed});
                self.job=Some(job);self.shown=0;self.adopted=false;
            }
            let job=self.job.as_mut().ok_or_else(||String::from("Compositing lost its job"))?;
            if let (Some(view),Some(composite))=(self.priority,job.composite_mut()){composite.prioritize(view);}
            let (mut progress,mut left,mut worked)=(job.progress(),budget,0);
            while left>0&&!progress.done{
                progress=job.advance(left,&mut RetainedWorkLedger::new(STOCK),&mut None).map_err(|e|e.to_string())?;
                let work=job.last_turn_work();if work==0{break;}
                worked+=work;left=left.saturating_sub(work as usize);
            }
            if !progress.done&&worked==0{return Err("Compositing made no progress under its ledger".into());}
            self.publish(progress.done)?;
            if progress.done{
                let job=self.job.take().ok_or_else(||String::from("Compositing lost its job"))?;
                self.masks=job.masks().to_vec();
                self.canvas=job.into_result(&mut semio_framework_pixels::BlockingTurns::new(TURN_WORK)).map_err(|e|e.to_string())?.image.pixels;
                self.built=self.target.take();self.pending=false;
                if !self.changed_since_job{self.changed=None;}
                if self.built.as_ref().is_some_and(|built|built.styles!=self.styles){self.pending=true;progress.done=false;}
            }
            self.progress=Some(progress);Ok(progress)
        })();
        if let Err(error)=&result{self.end_styling();self.error=Some(error.clone());self.pending=false;self.job=None;self.target=None;}result
    }
    /// 🖼️ Moves the finished tiles of the job in flight onto the shown picture. The first and the last picture of a new canvas appear whole;
    /// a changed canvas keeps the old pixels where both sample the same world points.
    fn publish(&mut self,done:bool)->Result<(),String>{
        let Some(job)=self.job.as_ref() else{return Ok(())};
        let Some(composite)=job.composite().filter(|composite|composite.tiling()) else{return Ok(())};
        let (finished,total)=(composite.finished_tiles(),composite.tiles());
        if !done&&(finished==self.shown||finished==total){return Ok(());}
        let source:&[u8]=if done{&job.result().map_err(|e|e.to_string())?.image.pixels}else{composite.canvas()};
        let (origin,width,height)=composite.geometry();
        let same=self.output.as_ref().is_some_and(|output|output.origin==origin&&output.width==width&&output.height==height);
        if !same{
            let offset=self.base.as_ref().and_then(|base|base.plan.carry(origin));
            if !done&&self.output.is_some()&&offset.is_none(){return Ok(());}
            let mut pixels=vec![0;width as usize*height as usize*4];
            if let (Some(old),Some([dx,dy]))=(&self.output,offset){carry(&old.pixels,[old.width,old.height],&mut pixels,[width,height],[dx,dy]);}
            self.image=None;self.output=Some(CompositeOutput {width,height,origin,pixels:Arc::new(pixels)});
        }
        let empty=job.is_empty_stack();
        if !same||finished>self.shown||self.image.is_none()!=empty{self.visible_generation=self.visible_generation.wrapping_add(1);}
        if finished>self.shown||self.image.is_none()!=empty{
            self.image=None;
            let output=self.output.as_mut().ok_or_else(||String::from("Compositing lost its picture"))?;
            if finished>self.shown{
                let target=Arc::make_mut(&mut output.pixels);
                for at in self.shown..finished{
                    let [left,top,right,bottom]=tile_rect(composite.tile(at),width,height);
                    for y in top..bottom{let row=(y as usize*width as usize+left as usize)*4..(y as usize*width as usize+right as usize)*4;target[row.clone()].copy_from_slice(&source[row]);}
                }
            }
            self.image=(!empty).then(||Arc::new(RasterImage::rgba8(width,height,Arc::clone(&output.pixels))));
        }
        self.shown=finished;
        let stale=(finished..total).map(|at|composite.tile(at)).collect();
        match self.base.as_mut(){
            Some(base) if self.adopted=>base.stale=stale,
            _=>{self.base=Some(Base {plan:composite.plan(),stale});self.adopted=true;}
        }
        if !done{self.built=None;}
        Ok(())
    }
    pub fn close_step(&mut self)->bool{
        if self.styling.take().is_some()||self.job.take().is_some(){return false;}
        if !std::mem::take(&mut self.style_cache).is_empty(){return false;}
        if self.base.take().is_some()||!std::mem::take(&mut self.canvas).is_empty()||!std::mem::take(&mut self.masks).is_empty(){return false;}
        if self.image.take().is_some(){return false;}
        if self.output.take().is_some(){return false;}
        if self.target.take().is_some()||self.built.take().is_some(){return false;}
        self.error=None;self.progress=None;self.pending=false;self.view=View::Composite;true
    }
}

/// 🚚️ Copies the part of the old picture that stays on the new canvas, `offset` being where its first pixel lands.
fn carry(old:&[u8],from:[u32;2],new:&mut [u8],to:[u32;2],offset:[i64;2]){
    let low=|axis:usize|offset[axis].clamp(0,i64::from(to[axis]));
    let high=|axis:usize|(offset[axis]+i64::from(from[axis])).clamp(0,i64::from(to[axis]));
    let (left,right)=(low(0),high(0));
    if left>=right{return;}
    let length=(right-left) as usize*4;
    for y in low(1)..high(1){
        let target=(y*i64::from(to[0])+left) as usize*4;let source=((y-offset[1])*i64::from(from[0])+left-offset[0]) as usize*4;
        new[target..target+length].copy_from_slice(&old[source..source+length]);
    }
}
