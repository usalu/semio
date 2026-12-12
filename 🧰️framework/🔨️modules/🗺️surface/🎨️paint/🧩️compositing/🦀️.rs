//! 🧩️ Retained document composites shared by browser and native raster surfaces.
use super::*;
use semio_framework_pixels::{compositing::{layers::{RasterStackContent,RasterStackInput,RasterStackJob,RasterStackLayer,RasterStackMask,RasterStackResult,RasterStackTransform},CompositeBlend},editing::PixelProgress,RasterImage as PixelImage};
use std::collections::BTreeMap;
use semio_framework_value::{work::RetainedWorkLedger,RetainedCloneGrant};

const TURN_WORK:u64=1_000_000_000;

/// 🧮️ One composite step is one pixel of one compositing command (one layer node while planning); a frame advances at most this many.
pub(super) const FRAME_COMPOSITE_STEPS:usize=65536;
/// 🎞️ The slice a scene build advances itself, a few milliseconds of pixel work.
pub(super) const SCENE_COMPOSITE_STEPS:usize=16384;

const STOCK:RetainedCloneGrant=RetainedCloneGrant {maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<25,maximum_release_bytes:1<<26,maximum_depth:256};

fn transform(value:&TransformJson)->RasterStackTransform {RasterStackTransform {x:value.x,y:value.y,a:value.a,b:value.b,c:value.c,d:value.d}}
fn mask(value:&Option<MaskJson>)->Option<RasterStackMask>{value.as_ref().map(|m|RasterStackMask {enabled:m.enabled,linked:m.linked,invert:m.invert,width:m.width,height:m.height,image_key:m.image_key.clone(),transform:transform(&m.transform)})}
pub(super) fn layers(source:&[LayerNodeJson])->Result<Vec<RasterStackLayer>,String>{
    fn visit(source:&[LayerNodeJson],depth:usize,nodes:&mut usize)->Result<Vec<RasterStackLayer>,String>{
        if depth>32{return Err("Layer nesting exceeds compositor budget".into());}
        source.iter().map(|layer|{
            *nodes+=1;if *nodes>1024{return Err("Layer count exceeds compositor budget".into());}
            let (id,visible,opacity,blend,placement,mask,content)=match layer{
                LayerNodeJson::Pixel {id,visible,locked:_,opacity,blend_mode,transform,mask:layer_mask,width,height,image_key}=>
                    (id,*visible,*opacity,blend_mode,transform,mask(layer_mask),RasterStackContent::Pixel {width:*width,height:*height,image_key:image_key.clone()}),
                LayerNodeJson::Group {id,visible,locked:_,opacity,blend_mode,transform,mask:layer_mask,children}=>
                    (id,*visible,*opacity,blend_mode,transform,mask(layer_mask),RasterStackContent::Group(visit(children,depth+1,nodes)?)),
                LayerNodeJson::Adjustment {id,visible,opacity,blend_mode,transform,adjustment_kind,params}=>{
                    if adjustment_kind!="brightnessContrast"{return Err(format!("Unsupported adjustment {adjustment_kind}"));}
                    (id,*visible,*opacity,blend_mode,transform,None,RasterStackContent::BrightnessContrast {brightness:f64::from(params.brightness.unwrap_or(0.0)),contrast:f64::from(params.contrast.unwrap_or(0.0))})
                }
            };
            Ok(RasterStackLayer {id:id.clone(),visible,opacity:f64::from(opacity),blend_mode:if blend.is_empty(){CompositeBlend::Normal}else{blend.parse().map_err(|e:semio_framework_pixels::editing::PixelEditError|e.to_string())?},transform:transform(placement),mask,content})
        }).collect()
    }
    visit(source,0,&mut 0)
}

fn same_transform(a:&RasterStackTransform,b:&RasterStackTransform)->bool{[a.x,a.y,a.a,a.b,a.c,a.d]==[b.x,b.y,b.a,b.b,b.c,b.d]}
fn same_mask(a:&Option<RasterStackMask>,b:&Option<RasterStackMask>)->bool{match (a,b){(None,None)=>true,(Some(a),Some(b))=>a.enabled==b.enabled&&a.linked==b.linked&&a.invert==b.invert&&a.width==b.width&&a.height==b.height&&a.image_key==b.image_key&&same_transform(&a.transform,&b.transform),_=>false}}
fn same_content(a:&RasterStackContent,b:&RasterStackContent)->bool{match (a,b){
    (RasterStackContent::Pixel {width:w0,height:h0,image_key:k0},RasterStackContent::Pixel {width:w1,height:h1,image_key:k1})=>w0==w1&&h0==h1&&k0==k1,
    (RasterStackContent::Group(a),RasterStackContent::Group(b))=>same_layers(a,b),
    (RasterStackContent::BrightnessContrast {brightness:b0,contrast:c0},RasterStackContent::BrightnessContrast {brightness:b1,contrast:c1})=>b0==b1&&c0==c1,
    _=>false,
}}
/// 🟰️ Whether two layer trees composite to the same pixels, field by field.
pub(super) fn same_layers(a:&[RasterStackLayer],b:&[RasterStackLayer])->bool{
    a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|a.id==b.id&&a.visible==b.visible&&a.opacity==b.opacity&&a.blend_mode==b.blend_mode&&same_transform(&a.transform,&b.transform)&&same_mask(&a.mask,&b.mask)&&same_content(&a.content,&b.content))
}

fn referenced(layers:&[RasterStackLayer],buffers:&HashMap<String,Arc<PixelImage>>,images:&mut BTreeMap<String,Arc<PixelImage>>){
    for layer in layers{
        if let Some(image)=layer.mask.as_ref().and_then(|mask|mask.image_key.as_ref()).and_then(|key|buffers.get(key).map(|image|(key,image))){images.insert(image.0.clone(),Arc::clone(image.1));}
        match &layer.content{
            RasterStackContent::Pixel {image_key,..}=>{let key=image_key.clone().unwrap_or_else(||RasterHost::layer_pixel_buffer_key(&layer.id));if let Some(image)=buffers.get(&key){images.insert(key,Arc::clone(image));}}
            RasterStackContent::Group(children)=>referenced(children,buffers,images),
            RasterStackContent::BrightnessContrast {..}=>{}
        }
    }
}

#[derive(Clone,PartialEq,Eq,Default)]
pub(super) enum View {#[default] Composite,Layer(String),Mask(String)}

/// 🔖️ Everything a composite reads: the view, the layer tree and the very image buffers it references; equal revisions composite to equal pixels.
pub(super) struct Revision {view:View,stack:Arc<Vec<RasterStackLayer>>,images:Vec<(String,Arc<PixelImage>)>}
impl PartialEq for Revision {
    fn eq(&self,other:&Self)->bool{
        self.view==other.view&&(Arc::ptr_eq(&self.stack,&other.stack)||same_layers(&self.stack,&other.stack))&&self.images.len()==other.images.len()&&self.images.iter().zip(&other.images).all(|(a,b)|a.0==b.0&&Arc::ptr_eq(&a.1,&b.1))
    }
}

/// 🖼️ A finished composite whose pixels are shared, never copied, with the scene image drawn from them.
pub(super) struct CompositeOutput {pub width:u32,pub height:u32,pub origin:[f64;2],pub pixels:Arc<Vec<u8>>}

#[derive(Default)]
pub(super) struct RetainedComposite {
    pub output:Option<CompositeOutput>,
    pub image:Option<Arc<RasterImage>>,
    pub pending:bool,
    pub error:Option<String>,
    pub view:View,
    job:Option<RasterStackJob>,
    progress:Option<PixelProgress>,
    target:Option<Revision>,
    built:Option<Revision>,
}
impl RetainedComposite {
    fn revision(&self,stack:&Arc<Vec<RasterStackLayer>>,buffers:&HashMap<String,Arc<PixelImage>>)->Revision{
        let mut images=BTreeMap::new();referenced(stack,buffers,&mut images);
        Revision {view:self.view.clone(),stack:Arc::clone(stack),images:images.into_iter().collect()}
    }
    /// 🔁️ Restarts compositing only when what it reads changed; a job in flight or a finished composite of the same revision is kept.
    pub fn invalidate(&mut self,stack:&Arc<Vec<RasterStackLayer>>,buffers:&HashMap<String,Arc<PixelImage>>){
        let revision=self.revision(stack,buffers);
        let current=if self.pending{self.target.as_ref()}else{self.built.as_ref()};
        if self.error.is_none()&&current==Some(&revision){return;}
        self.job=None;self.pending=true;self.error=None;self.progress=None;self.target=Some(revision);
    }
    pub fn select(&mut self,view:View){if self.view!=view{self.view=view;self.output=None;self.image=None;self.built=None;self.target=None;self.job=None;self.pending=true;self.error=None;self.progress=None;}}
    pub fn cancel(&mut self){self.job=None;self.target=None;self.pending=false;self.error=None;self.progress=None;}
    pub fn progress_json(&self)->String{serde_json::json!({"pending":self.pending,"completed":self.progress.as_ref().map_or(0,|p|p.completed),"total":self.progress.as_ref().map_or(0,|p|p.total),"error":self.error}).to_string()}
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
                        let child=RasterStackLayer {id:key.into(),visible:true,opacity:1.0,blend_mode:CompositeBlend::Normal,transform:mask.transform,mask:Some(RasterStackMask {enabled:true,linked:true,invert:mask.invert,width:Some(width),height:Some(height),image_key:mask.image_key,transform:identity}),content:RasterStackContent::Pixel {width:Some(width),height:Some(height),image_key:Some(key.into())}};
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
                if let Some(mask)=&layer.mask{if mask.enabled{if let Some(key)=&mask.image_key{if let Some(image)=buffers.get(key){images.insert(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(Arc::clone(image))));}}}}
                match &mut layer.content{
                    RasterStackContent::Pixel {image_key,..}=>{
                        if image_key.is_none(){let key=RasterHost::layer_pixel_buffer_key(&layer.id);if buffers.contains_key(&key){*image_key=Some(key);}}
                        if let Some(key)=image_key{if let Some(image)=buffers.get(key){images.insert(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(Arc::clone(image))));}}
                    }
                    RasterStackContent::Group(children)=>collect(children,buffers,images),
                    RasterStackContent::BrightnessContrast {..}=>{}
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
                self.job=Some(RasterStackJob::new(self.input(layers,buffers)?));
            }
            let job=self.job.as_mut().ok_or_else(||String::from("Compositing lost its job"))?;
            let (mut progress,mut worked)=(job.progress(),0);
            for _ in 0..budget{progress=job.advance(1,&mut RetainedWorkLedger::new(STOCK),&mut None).map_err(|e|e.to_string())?;worked+=job.last_turn_work();if progress.done{break;}}
            if !progress.done&&worked==0{return Err("Compositing made no progress under its ledger".into());}
            if progress.done{
                let output=self.job.take().ok_or_else(||String::from("Compositing lost its job"))?.into_result(&mut semio_framework_pixels::BlockingTurns::new(TURN_WORK)).map_err(|e|e.to_string())?;
                let RasterStackResult {image,origin,empty}=output;let (width,height)=(image.width,image.height);let pixels=Arc::new(image.pixels);
                self.image=(!empty).then(||Arc::new(RasterImage::rgba8(width,height,Arc::clone(&pixels))));
                self.output=Some(CompositeOutput {width,height,origin,pixels});self.built=self.target.take();self.pending=false;
            }
            self.progress=Some(progress);Ok(progress)
        })();
        if let Err(error)=&result{self.error=Some(error.clone());self.pending=false;self.job=None;self.target=None;}result
    }
    pub fn close_step(&mut self)->bool{
        if self.job.take().is_some(){return false;}
        if self.image.take().is_some(){return false;}
        if self.output.take().is_some(){return false;}
        if self.target.take().is_some()||self.built.take().is_some(){return false;}
        self.error=None;self.progress=None;self.pending=false;self.view=View::Composite;true
    }
}
