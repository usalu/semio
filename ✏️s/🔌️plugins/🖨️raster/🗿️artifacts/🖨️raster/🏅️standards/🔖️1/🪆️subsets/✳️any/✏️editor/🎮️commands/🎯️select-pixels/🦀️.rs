//! 🎯️ One retained intrinsic selection intent; only completed coverage enters config.
use crate::{RasterCommand,RasterSnapshot,RasterMutation,RasterConfig,RasterConfigMutation};
use crate::commands::work_app::RasterWorkApp;
use crate::config::SetPixelSelectionEdit;
use crate::selection::RasterPixelSelection;
use crate::selection::refinement::{advance_colour_range,RasterRefinement,RasterRefinementJob,RasterSelectionBounds};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,FaultCode,FaultOrigin};
use semio_framework_pixels::editing::{PixelSelectionJob,PixelFloodSelectionJob,SelectionShape,SelectionMerge,SelectionCombineJob};
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterSelectionSpan;
use semio_s_artifact_raster_raster_host_pixel_pipeline::RasterPixelSourceWork;
use semio_s_artifact_raster_raster_io::RasterCompositeWork;
use semio_s_artifact_raster_raster_model::{RasterLayerNode,RasterTransform};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind};
use semio_framework_job::{StepContext,OriginalTurnFailure};
use semio_framework_pixels::RasterImage;
use semio_framework_value::retirement::allocation_return::shared_allocation_work_demand;
use semio_framework_value::retirement::arc_custody::{ArcLease,admit_shared_allocation,shared_allocation_value_demand};
use std::mem::ManuallyDrop;
use std::mem::size_of;

#[path="📦️coverage/🦀️.rs"]
mod coverage;
use coverage::SelectionSpanWriter;

/// ⛽️ The most pixels one step of the selection passes moves; compositing takes the whole step fuel instead.
const SELECTION_TURN_PIXELS:usize=1024;
/// ⛽️ The most pixels one step resamples from the composite, the 32 KiB copy grant in RGBA8.
const SELECTION_SAMPLE_PIXELS:usize=8192;

#[derive(semio_framework_value::RetireOwned)]
struct SelectionGarbage {request:Option<SelectPixels>,publication:Vec<RasterConfigMutation>,points:Vec<[f64;2]>,shape_points:Vec<[f64;2]>,coverage:Vec<u8>,mask:Vec<u8>,flood_mask:Vec<u8>,intersections:Vec<f64>,seen:Vec<bool>,queue:Vec<u32>,source:Option<ArcLease<RasterImage>>,pending_flood_image:Option<RasterImage>,pending_flood_source:Option<ArcLease<RasterImage>>,matched:Vec<u8>,plane:Vec<u16>,ring:Vec<u32>,canvas:Vec<u8>,sampled:Vec<u8>}

#[derive(Clone,Debug,Default,PartialEq,semio_framework_value::ToValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[value(rename_all="camelCase")]
#[dsl(keyword="select-pixels")]
pub struct SelectPixels {
    pub layer_id:String,
    pub target:String,
    pub expected_image_key:Option<String>,
    pub width:u32,
    pub height:u32,
    pub method:String,
    pub mode:String,
    pub path:String,
}

impl SelectPixels{
    /// 📥️ Checks bounded metadata while the actual ingress retains every original argument owner on refusal.
    pub fn validate_original_value(value:&semio_framework_value::DslValue)->Result<(),ValueError>{
        Self::validate_fields(value,false)
    }
    fn validate_fields(value:&semio_framework_value::DslValue,scoped:bool)->Result<(),ValueError>{
        use semio_framework_value::DslValue;
        let DslValue::Object(fields)=value else{return Err(value_refused("selection intent requires an object"));};
        if fields.len()>8+2*usize::from(scoped){return Err(value_refused("selection intent has unknown fields"));}
        let mut seen=0u16;
        for(key,value)in fields{
            let bit=match key.as_str(){"layerId"=>1,"target"=>2,"expectedImageKey"=>4,"width"=>8,"height"=>16,"method"=>32,"mode"=>64,"path"=>128,"windowId" if scoped=>256,"surfaceId" if scoped=>512,_=>return Err(value_refused("selection intent has unknown fields"))};
            if seen&bit!=0{return Err(value_refused("selection intent has duplicate fields"));}seen|=bit;
            let valid=match key.as_str(){
                "path"=>matches!(value,DslValue::String(text)if text.len()<=1_048_576),
                "windowId"|"surfaceId"=>matches!(value,DslValue::String(text)if !text.is_empty()&&text.len()<=4096),
                "layerId"=>matches!(value,DslValue::String(text)if text.chars().take(257).count()<=256),
                "expectedImageKey"=>matches!(value,DslValue::Null)||matches!(value,DslValue::String(text)if text.chars().take(257).count()<=256),
                "target"=>value.as_str().is_some_and(|text|matches!(text,"pixels"|"mask")),
                "method"=>value.as_str().is_some_and(selection_method),
                "mode"=>value.as_str().is_some_and(|text|matches!(text,"replace"|"add"|"subtract"|"intersect")),
                _=>selection_extent(value).is_some(),
            };
            if !valid{return Err(value_refused("selection intent field is invalid"));}
        }
        let semantic=seen & !768 == 35 && fields.iter().any(|(key,value)| key=="method" && value.as_str().is_some_and(pathless_method));
        if !semantic && seen&251!=251{return Err(value_refused("selection intent is missing fields"));}Ok(())
    }
    /// 🪟️ Payload ownership moves out of its scoped action envelope; unused metadata stays with the ingress retirement owner.
    pub fn from_original_action_value(source:&mut Option<semio_framework_value::DslValue>)->Result<Self,ValueError>{
        let value=source.as_ref().ok_or_else(||value_refused("selection intent is missing"))?;Self::validate_fields(value,true)?;
        let Some(semio_framework_value::DslValue::Object(fields))=source.as_mut()else{unreachable!()};Self::take_fields(fields)
    }
    fn take_fields(fields:&mut[(String,semio_framework_value::DslValue)])->Result<Self,ValueError>{
        use semio_framework_value::DslValue;let mut result=Self::default();
        for(key,source)in fields{if key=="windowId"||key=="surfaceId"{continue;}let value=std::mem::replace(source,DslValue::Null);match(key.as_str(),value){
            ("layerId",DslValue::String(text))=>result.layer_id=text,
            ("target",DslValue::String(text))=>result.target=text,
            ("expectedImageKey",DslValue::String(text))=>result.expected_image_key=Some(text),
            ("width",value)=>result.width=selection_extent(&value).ok_or_else(||value_refused("selection intent field is invalid"))?,
            ("height",value)=>result.height=selection_extent(&value).ok_or_else(||value_refused("selection intent field is invalid"))?,
            ("method",DslValue::String(text))=>result.method=text,
            ("mode",DslValue::String(text))=>result.mode=text,
            ("path",DslValue::String(text))=>result.path=text,
            _=>{},
        }}if result.width==0 && result.height==0 && pathless_method(&result.method) {result.mode="replace".into();result.path="[]".into();}Ok(result)
    }
}

impl semio_framework_value::FromValue for SelectPixels{
    fn from_value(value:semio_framework_value::DslValue)->Result<Self,ValueError>{
        use semio_framework_value::DslValue;
        Self::validate_original_value(&value)?;
        let DslValue::Object(mut fields)=value else{unreachable!()};Self::take_fields(&mut fields)
    }
}

/// 🧰️ Methods a request can name without geometry: they read the extent from the layer and take an empty path.
fn pathless_method(method:&str)->bool{matches!(method,"all"|"none"|"invert"|"colorRange"|"opaque")||RasterRefinement::from_method(method).is_some()}
fn selection_method(method:&str)->bool{matches!(method,"rectangle"|"ellipse"|"lasso"|"wand")||pathless_method(method)}

fn selection_extent(value:&semio_framework_value::DslValue)->Option<u32>{
    let semio_framework_value::DslValue::Number(number)=value else{return None};
    let value=number.as_f64();
    (value.is_finite()&&(0.0..=16_384.0).contains(&value)&&value.fract()==0.0).then_some(value as u32)
}

fn refused(message:&'static str)->OriginalTurnFailure{Fault::from(message).into()}
fn value_refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

pub fn handle(_payload:&SelectPixels,_doc:&ArtifactView<'_,RasterSnapshot>,_cfg:&ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault>{Err(Fault::from("raster-select-pixels-requires-retained-work"))}

/// 🧭️ The canvas-space affine `[a, b, c, d, x, y]` of the layer `id` through its groups, with its frame.
fn layer_placement(layers:&[RasterLayerNode],id:&str,parent:[f64;6])->Option<([f64;6],[f64;2])>{
    let composed=|child:&RasterTransform|{let [a,b,c,d,x,y]=parent;let [e,f,g,h,i,j]=child.as_affine();[a*e+c*f,b*e+d*f,a*g+c*h,b*g+d*h,a*i+c*j+x,b*i+d*j+y]};
    layers.iter().find_map(|layer|match layer{
        RasterLayerNode::Pixel{id:own,transform,width,height,..} if own==id=>Some((composed(transform),[f64::from(width.unwrap_or(512)),f64::from(height.unwrap_or(512))])),
        RasterLayerNode::Group{transform,children,..}=>layer_placement(children,id,composed(transform)),
        _=>None,
    })
}

/// 📍️ The byte offset of the canvas pixel under the centre of image pixel `at`; `None` off the canvas.
fn canvas_pixel(matrix:[f64;6],frame:[f64;2],extent:[u32;2],at:[u32;2],canvas:&semio_s_artifact_raster_raster_model::RasterCanvas)->Option<usize>{
    let local:[f64;2]=std::array::from_fn(|axis|(f64::from(at[axis])+0.5)*frame[axis]/f64::from(extent[axis].max(1))-frame[axis]/2.0);
    let [a,b,c,d,x,y]=matrix;
    let (column,row)=((a*local[0]+c*local[1]+x-canvas.x).floor(),(b*local[0]+d*local[1]+y-canvas.y).floor());
    (column>=0.0&&row>=0.0&&column<f64::from(canvas.width)&&row<f64::from(canvas.height)).then(||(row as usize*canvas.width as usize+column as usize)*4)
}

/// 🎯️ The session coverage this request refines or combines with.
fn previous_selection<'a>(config:&'a RasterConfig,request:&SelectPixels)->Option<&'a RasterPixelSelection>{
    config.pixel_selection.as_ref().filter(|selection|selection.layer_id==request.layer_id&&selection.target==request.target&&selection.width==request.width&&selection.height==request.height)
}

/// 🎨️ The sampled pixel of a one-point path, else the foreground colour, or the mask value while the mask is edited.
fn colour_reference(point:Option<&[f64;2]>,pixels:&[u8],width:u32,config:&RasterConfig)->Result<[u8;4],OriginalTurnFailure>{
    if let Some([x,y])=point{
        let offset=(y.floor() as usize*width as usize+x.floor() as usize)*4%pixels.len().max(1);
        return pixels.get(offset..offset+4).and_then(|pixel|pixel.try_into().ok()).ok_or_else(||refused("raster-selection-source-missing"));
    }
    if config.paint_target=="mask"{return Ok([255,255,255,config.mask_value.min(255) as u8]);}
    let channels=crate::commands::paint_stroke::hex_color(&config.brush_color).ok_or_else(||refused("raster-selection-colour-invalid"))?;
    Ok(std::array::from_fn(|index|(channels[index]*255.0).round() as u8))
}

#[derive(Default)]
pub struct SelectPixelsWork {
    request:Option<SelectPixels>,
    publication:Vec<RasterConfigMutation>,
    cursor:usize,
    path_state:u8,
    points:Vec<[f64;2]>,
    source:Option<RasterPixelSourceWork>,
    sample_all:bool,
    composite:ManuallyDrop<Option<RasterCompositeWork>>,
    composited:bool,
    canvas:Vec<u8>,
    sampled:Vec<u8>,
    placement:Option<([f64;6],[f64;2])>,
    shape:Option<PixelSelectionJob>,
    flood:Option<PixelFloodSelectionJob>,
    matched:Vec<u8>,
    bounds:Option<RasterSelectionBounds>,
    refinement:Option<RasterRefinementJob>,
    raster_done:bool,
    coverage:Vec<u8>,
    previous_span:usize,
    previous_active:Option<(usize,usize,u8)>,
    writer:Option<SelectionSpanWriter>,
    combined:usize,
    run_count:usize,
    stage:u8,
    closing:bool,
    snapshot_binding:usize,
    config_binding:usize,
    spent:bool,
    temporary_bytes:usize,
    pixel_writes:Option<usize>,
    cpu_units:usize,
    pending_flood_image:ManuallyDrop<Option<RasterImage>>,
    pending_flood_source:ManuallyDrop<Option<ArcLease<RasterImage>>>,
    vertices:usize,
    garbage:std::mem::ManuallyDrop<Option<SelectionGarbage>>,
    retirement:std::mem::ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
}

impl SelectPixelsWork {
    fn count(&self)->usize{self.request.as_ref().map_or(0,|request|request.width as usize*request.height as usize)}
    fn point_capacity(&self)->usize{self.request.as_ref().map_or(0,|request|match request.method.as_str(){"lasso"=>32768,"rectangle"|"ellipse"=>2,"wand"|"colorRange"=>1,_=>0})}
    fn capacity(&self)->usize{self.points.capacity()*size_of::<[f64;2]>()+self.coverage.capacity()+self.shape.as_ref().map_or(0,PixelSelectionJob::storage_capacity_bytes)+self.flood.as_ref().map_or(0,PixelFloodSelectionJob::storage_capacity_bytes)+self.matched.capacity()+self.canvas.capacity()+self.sampled.capacity()+self.refinement.as_ref().map_or(0,RasterRefinementJob::storage_capacity_bytes)}
    fn initialized(&self)->usize{self.points.len()*size_of::<[f64;2]>()+self.coverage.len()+self.shape.as_ref().map_or(0,PixelSelectionJob::initialized_bytes)+self.flood.as_ref().map_or(0,PixelFloodSelectionJob::initialized_bytes)+self.matched.len()+self.canvas.len()+self.sampled.len()+self.refinement.as_ref().map_or(0,RasterRefinementJob::initialized_bytes)}
    fn path_step(&mut self,maximum_work:usize,continue_work:&mut dyn FnMut()->bool)->Result<bool,OriginalTurnFailure>{
        let capacity=self.point_capacity();let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let path=request.path.as_bytes();
        self.cpu_units=0;
        for _ in 0..64{
            while self.cpu_units<maximum_work&&continue_work()&&path.get(self.cursor).is_some_and(|byte|matches!(*byte,b' '|b'\n'|b'\r'|b'\t')){self.cursor+=1;self.cpu_units+=1;}
            if self.cursor==path.len(){return if self.path_state==4{Ok(true)}else{Err(refused("raster-selection-path-invalid"))};}
            if self.cpu_units==maximum_work||!continue_work(){return Ok(false);}self.cpu_units+=1;
            if self.path_state==4{return Err(refused("raster-selection-path-invalid"));}
            if self.path_state==0{if path[self.cursor]!=b'['{return Err(refused("raster-selection-path-invalid"));}self.cursor+=1;self.path_state=1;continue;}
            if matches!(self.path_state,1|2)&&path[self.cursor]==b']'{self.cursor+=1;self.path_state=4;continue;}
            if self.path_state==2{if path[self.cursor]!=b','{return Err(refused("raster-selection-path-invalid"));}self.cursor+=1;self.path_state=3;continue;}
            if path.get(self.cursor)!=Some(&b'[')||self.points.len()==capacity{return Err(if request.method=="lasso"&&self.points.len()==capacity{Fault::new(FaultOrigin::App,FaultCode::new("raster.selection.too-many-points"),"a lasso outline holds at most 32768 points").into()}else{refused("raster-selection-path-invalid")});}
            let start=self.cursor;let end=path[start..].iter().take(128).position(|byte|*byte==b']').map(|offset|start+offset+1).ok_or_else(||refused("raster-selection-point-invalid"))?;
            let text=std::str::from_utf8(&path[start..end]).map_err(|_|refused("raster-selection-point-invalid"))?;
            let point:[f64;2]=semio_framework_pack_json::from_json_str(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_|refused("raster-selection-point-invalid"))?;
            if !point.iter().all(|value|value.is_finite()){return Err(refused("raster-selection-point-invalid"));}if self.points.capacity()==0{self.points.try_reserve_exact(capacity).map_err(|_|refused("raster-selection-reservation-failed"))?;}self.points.push(point);self.cursor=end;self.path_state=2;
        }Ok(false)
    }
    fn initialize(&mut self,input:&RasterSnapshot,config:&RasterConfig)->Result<(),OriginalTurnFailure>{
        let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;
        if request.path.len()>1024*1024||request.target!=config.paint_target||!matches!(request.mode.as_str(),"replace"|"add"|"subtract"|"intersect")||!selection_method(&request.method){return Err(refused("raster-selection-intent-invalid"));}
        self.snapshot_binding=input as *const RasterSnapshot as usize;self.config_binding=config as *const RasterConfig as usize;
        if request.method=="none"{self.stage=8;return Ok(());}
        if request.layer_id.is_empty()||request.layer_id.chars().take(257).count()>256{return Err(refused("raster-selection-target-invalid"));}
        if request.width!=0 || request.height!=0 || !pathless_method(&request.method) {semio_framework_pixels::editing::validate_extent(request.width,request.height).map_err(|_|refused("raster-selection-extent-invalid"))?;}
        self.stage=11;Ok(())
    }
    fn initialize_raster(&mut self,config:&RasterConfig)->Result<(),OriginalTurnFailure>{
        self.vertices=self.points.len();
        self.sample_all=config.paint_tools.sample_all_layers&&self.request.as_ref().is_some_and(|request|request.method=="wand"&&request.target=="pixels");
        if let Some(request)=self.request.as_mut().filter(|request|request.method=="wand"&&!config.paint_tools.magic_contiguous){request.method="colorRange".into();}
        let tolerance=config.fill_tolerance.min(255) as u8;
        let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;
        if RasterRefinement::from_method(&request.method).is_some(){
            if !self.points.is_empty(){return Err(refused("raster-selection-path-invalid"));}
            if previous_selection(config,request).is_none_or(|selection|selection.spans.is_empty()){return Err(refused("raster-selection-empty"));}
            self.stage=4;return Ok(());
        }
        if matches!(request.method.as_str(),"colorRange"|"opaque"){
            if self.points.first().is_some_and(|point|point[0]<0.0||point[1]<0.0||point[0]>=f64::from(request.width)||point[1]>=f64::from(request.height)){return Err(refused("raster-selection-seed-invalid"));}
            if self.points.len()>1{return Err(refused("raster-selection-path-invalid"));}
            let count=self.count();self.matched.try_reserve_exact(count).map_err(|_|refused("raster-selection-reservation-failed"))?;
            self.stage=if self.sample_all{13}else if self.request.as_ref().is_some_and(|request|request.expected_image_key.is_none()){3}else{2};return Ok(());
        }
        if request.method == "invert" {
            if !self.points.is_empty(){return Err(refused("raster-selection-path-invalid"));}
            self.shape=Some(PixelSelectionJob::begin(request.width,request.height,SelectionShape::Box {ellipse:false,x:0.0,y:0.0,width:f64::from(request.width),height:f64::from(request.height)}).map_err(|_|refused("raster-selection-shape-invalid"))?);self.stage=3;return Ok(());
        }
        let first=self.points.first().copied().ok_or_else(||refused("raster-selection-path-empty"))?;
        let shape=match request.method.as_str(){
            "lasso" if self.points.len()>=3=>Some(SelectionShape::Polygon(std::mem::take(&mut self.points))),
            "rectangle"|"ellipse" if self.points.len()==2=>{let last=self.points[1];Some(SelectionShape::Box {ellipse:request.method=="ellipse",x:first[0].min(last[0]),y:first[1].min(last[1]),width:(last[0]-first[0]).abs(),height:(last[1]-first[1]).abs()})},
            "wand" if self.points.len()==1=>None,
            _=>return Err(refused("raster-selection-method-invalid")),
        };
        let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;
        if let Some(shape)=shape{self.shape=Some(PixelSelectionJob::begin(request.width,request.height,shape).map_err(|_|refused("raster-selection-shape-invalid"))?);self.stage=3;return Ok(());}
        if first[0]<0.0||first[1]<0.0||first[0]>=f64::from(request.width)||first[1]>=f64::from(request.height){return Err(refused("raster-selection-seed-invalid"));}
        if self.sample_all{self.stage=13;}else if request.expected_image_key.is_none(){self.flood=Some(PixelFloodSelectionJob::uniform(request.width,request.height,if request.target=="mask"{[255;4]}else{[0;4]},first[0].floor() as u32,first[1].floor() as u32,tolerance).map_err(|_|refused("raster-selection-flood-invalid"))?);self.flood.as_mut().unwrap().reserve_queue().map_err(|_|refused("raster-selection-reservation-failed"))?;self.stage=3;}else{self.stage=2;}
        Ok(())
    }
    fn validate_work_roots(&self,snapshot:&RasterSnapshot,config:&RasterConfig)->Result<(),OriginalTurnFailure>{
        if self.snapshot_binding!=0&&(self.snapshot_binding!=snapshot as *const RasterSnapshot as usize||self.config_binding!=config as *const RasterConfig as usize){return Err(refused("raster-selection-source-changed"));}
        Ok(())
    }
    fn advance_controlled(&mut self,snapshot:&RasterSnapshot,config:&RasterConfig,grant:semio_framework_value::RetainedCloneGrant,maximum_work:usize,continue_work:&mut dyn FnMut()->bool)->Result<(bool,RetainedCloneProgress),OriginalTurnFailure>{
        if self.closing||self.spent{return Err(refused("raster-selection-work-closed"));}
        self.temporary_bytes=0;
        self.pixel_writes=None;
        self.cpu_units=1;
        self.validate_work_roots(snapshot,config)?;
        let mut receipt=RetainedCloneProgress::default();
        match self.stage {
            0=>self.initialize(snapshot,config)?,
            1 => {
                if self.path_step(maximum_work, continue_work)? {
                    self.stage = if self.request.as_ref().is_some_and(|request| request.method == "all") { 6 } else { 10 };
                }
            }
            11=>{
                if self.source.is_none(){let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;if let Some((source,progress))=RasterPixelSourceWork::begin(snapshot,&request.layer_id,&request.target,grant)?{receipt=progress;self.source=Some(source);}return Ok((false,receipt));}
                let source=self.source.as_mut().ok_or_else(||refused("raster-selection-source-missing"))?;
                let step=source.advance_geometry(snapshot,grant)?;let done=matches!(step,RetainedCloneStep::Complete(_));receipt=step.progress();
                if done{let descriptor=source.descriptor()?;let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;if !descriptor.visible{return Err(refused("raster.paint.layer-hidden"));}if request.width==0 && request.height==0 && pathless_method(&request.method) {let request=self.request.as_mut().unwrap();request.width=descriptor.width;request.height=descriptor.height;request.expected_image_key=descriptor.image_key.clone();}else if descriptor.width!=request.width||descriptor.height!=request.height||descriptor.image_key!=request.expected_image_key{return Err(refused("raster-selection-source-changed"));}self.stage=1;}
            }
            2=>{
                if self.source.is_none(){let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;if let Some((source,progress))=RasterPixelSourceWork::begin(snapshot,&request.layer_id,&request.target,grant)?{receipt=progress;self.source=Some(source);}return Ok((false,receipt));}
                let source=self.source.as_mut().ok_or_else(||refused("raster-selection-source-missing"))?;
                let step=source.advance(snapshot,grant)?;let done=matches!(step,RetainedCloneStep::Complete(_));receipt=match step{RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress)=>progress};
                if done{
                    if self.request.as_ref().is_some_and(|request|matches!(request.method.as_str(),"colorRange"|"opaque")){*self.pending_flood_image=Some(source.take_pixels().ok_or_else(||refused("raster-selection-source-missing"))?);self.stage=3;}else{self.stage=9;}
                }
            }
            3=>{
                let progress=if self.request.as_ref().is_some_and(|request|request.method=="opaque"){
                    let mask=self.request.as_ref().is_some_and(|request|request.target=="mask");let count=self.count();
                    let before=self.matched.len();let end=count.min(before+maximum_work.min(grant.maximum_copy_bytes.min(32768)));
                    let pixels=self.pending_flood_image.as_ref().map(|image|image.pixels.as_slice());
                    for index in before..end{
                        let coverage=match pixels{Some(pixels)=>{let pixel:[u8;4]=pixels.get(index*4..index*4+4).and_then(|pixel|pixel.try_into().ok()).ok_or_else(||refused("raster-selection-source-missing"))?;if mask{semio_framework_pixels::compositing::layers::mask_coverage(pixel)}else{pixel[3]}},None=>if mask{255}else{0}};
                        self.matched.push(coverage);
                    }
                    self.cpu_units=end-before;self.pixel_writes=Some(self.cpu_units);Ok(semio_framework_pixels::editing::PixelProgress {completed:end,total:count,done:end==count})
                }else if self.request.as_ref().is_some_and(|request|request.method=="colorRange"){
                    let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let count=self.count();
                    let uniform=if request.target=="mask"{[255;4]}else{[0;4]};
                    let pixels=self.pending_flood_image.as_ref().map_or(&uniform[..],|image|image.pixels.as_slice());
                    let reference=colour_reference(self.points.first(),pixels,request.width,config)?;
                    let before=self.matched.len();
                    let progress=advance_colour_range(pixels,reference,config.fill_tolerance.min(255) as u8,count,&mut self.matched,maximum_work.min(grant.maximum_copy_bytes.min(32768)),continue_work).map_err(refused)?;
                    self.cpu_units=self.matched.len()-before;self.pixel_writes=Some(self.cpu_units);Ok(progress)
                }else if let Some(shape)=self.shape.as_mut(){let progress=shape.advance_budget_with_control(maximum_work,grant.maximum_copy_bytes.min(32768),continue_work);self.pixel_writes=Some(shape.last_write_bytes());self.cpu_units=shape.last_work_units();progress}else{let flood=self.flood.as_mut().ok_or_else(||refused("raster-selection-job-missing"))?;let progress=flood.advance((grant.maximum_copy_bytes.min(32768)/16).max(1).min(maximum_work.max(1)));self.pixel_writes=Some(flood.last_write_bytes());self.cpu_units=flood.last_work_units();progress}.map_err(|_|refused("raster-selection-raster-failed"))?;
                if progress.done{self.raster_done=true;self.stage=4;}
            }
            4=>{
                let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let count=self.count();let budget=grant.maximum_copy_bytes.min(32768);let mut written=0;self.cpu_units=0;
                if self.coverage.capacity()==0{self.coverage.try_reserve_exact(count).map_err(|_|refused("raster-selection-reservation-failed"))?;}
                let previous=previous_selection(config,request);let refining=RasterRefinement::from_method(&request.method).is_some();
                while self.coverage.len()<count&&self.cpu_units<maximum_work&&continue_work(){
                    let index=self.coverage.len();
                    if self.previous_active.is_some_and(|(_,end,_)|end<=index){self.previous_active=None;self.previous_span+=1;}
                    if self.previous_active.is_none(){if let Some(previous)=previous.filter(|previous|self.previous_span<previous.spans.len()){
                        if budget.saturating_sub(written)<size_of::<RasterSelectionSpan>(){break;}
                        let demand=previous.spans.rank_observation_demand(self.previous_span)?;if grant.maximum_depth<demand.depth{break;}
                        let bound=2+16*demand.depth.saturating_sub(1);if maximum_work.saturating_sub(self.cpu_units)<bound{break;}
                        let(span,work)=previous.spans.get_with_work(self.previous_span);self.cpu_units+=work as usize;let span=span.ok_or_else(||refused("raster-selection-previous-span-missing"))?;if refining{RasterSelectionBounds::include_span(&mut self.bounds,span.start as usize,span.length as usize,request.width as usize);}self.previous_active=Some((span.start as usize,span.start as usize+span.length as usize,span.coverage.min(255)as u8));written+=size_of::<RasterSelectionSpan>();continue;
                    }}
                    if written==budget{break;}self.coverage.push(self.previous_active.filter(|(start,_,_)|*start<=index).map_or(0,|(_,_,alpha)|alpha));written+=1;self.cpu_units+=1;
                }
                self.pixel_writes=Some(written);if self.coverage.len()==count{self.stage=if refining{12}else{5};}
            }
            5=>{
                let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let count=self.count();let factor=if request.method=="invert"{3}else{2};let chunk=(grant.maximum_copy_bytes.min(32768)/factor).min(maximum_work/factor);if chunk==0{self.cpu_units=0;self.pixel_writes=Some(0);return Ok((false,receipt));}let end=count.min(self.combined+chunk);
                let refined=RasterRefinement::from_method(&request.method).is_some();
                let next:&[u8]=if refined{&self.coverage}else if matches!(request.method.as_str(),"colorRange"|"opaque"){&self.matched}else if let Some(shape)=&self.shape{shape.result().map_err(|_|refused("raster-selection-result-missing"))?}else{self.flood.as_ref().ok_or_else(||refused("raster-selection-job-missing"))?.result().map_err(|_|refused("raster-selection-result-missing"))?};
                let mode=if request.method=="invert"||refined{SelectionMerge::Replace}else{match request.mode.as_str(){"add"=>SelectionMerge::Add,"subtract"=>SelectionMerge::Subtract,"intersect"=>SelectionMerge::Intersect,_=>SelectionMerge::Replace}};
                let inverted:Option<Vec<u8>>=(request.method=="invert").then(||self.coverage[self.combined..end].iter().map(|coverage|255-*coverage).collect());let next=inverted.as_deref().unwrap_or(&next[self.combined..end]);
                let mut job=SelectionCombineJob::new(Some(&self.coverage[self.combined..end]),next,mode).map_err(|_|refused("raster-selection-combine-invalid"))?;job.advance(32768).map_err(|_|refused("raster-selection-combine-failed"))?;
                self.temporary_bytes=job.output.capacity()+inverted.as_ref().map_or(0,Vec::capacity);
                let output=job.into_result().map_err(|_|refused("raster-selection-combine-failed"))?;self.cpu_units=(end-self.combined)*factor;self.pixel_writes=Some(self.cpu_units);
                for (offset,coverage) in output.iter().copied().enumerate(){
                    let index=self.combined+offset;
                    if coverage>0&&(index==0||self.coverage[index-1]!=coverage){self.run_count+=1;}self.coverage[index]=coverage;
                }self.combined=end;if end==count{self.stage=6;}
            }
            6 => {
                let request = self.request.as_ref().ok_or_else(|| refused("raster-selection-request-missing"))?;
                let count = self.count();
                if request.method == "opaque" && self.run_count == 0 {
                    return Err(refused("raster-selection-empty"));
                }
                let writer = if request.method == "all" {
                    semio_framework_pixels::editing::validate_extent(request.width, request.height).map_err(|_| refused("raster-selection-extent-invalid"))?;
                    SelectionSpanWriter::full(count)?
                } else {
                    SelectionSpanWriter::new(self.run_count, count)?
                };
                self.writer = Some(writer);
                self.pixel_writes = Some(size_of::<SelectionSpanWriter>());
                self.stage = 7;
            }
            10=>self.initialize_raster(config)?,
            14=>{
                let (matrix,frame)=self.placement.ok_or_else(||refused("raster-selection-target-invalid"))?;
                let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let count=self.count();
                if self.sampled.capacity()==0{self.sampled.try_reserve_exact(count*4).map_err(|_|refused("raster-selection-reservation-failed"))?;}
                let start=self.sampled.len()/4;let end=count.min(start+maximum_work.min(grant.maximum_copy_bytes.min(32768)/4));
                for index in start..end{
                    let at=[(index%request.width as usize) as u32,(index/request.width as usize) as u32];
                    let pixel=canvas_pixel(matrix,frame,[request.width,request.height],at,&snapshot.canvas).and_then(|offset|self.canvas.get(offset..offset+4));
                    self.sampled.extend_from_slice(pixel.unwrap_or(&[0;4]));
                }
                self.cpu_units=end-start;self.pixel_writes=Some(self.cpu_units*4);
                if end==count{
                    *self.pending_flood_image=Some(RasterImage {width:request.width,height:request.height,pixels:std::mem::take(&mut self.sampled)});
                    self.stage=if request.method=="colorRange"{3}else{9};
                }
            }
            12=>{
                if let Some(job)=self.refinement.as_mut(){
                    let progress=job.advance(&mut self.coverage,maximum_work.min(grant.maximum_copy_bytes.min(32768)/2),continue_work).map_err(refused)?;
                    self.cpu_units=job.last_work_units();self.pixel_writes=Some(job.last_write_bytes());
                    if progress.done{self.stage=5;}
                }else{
                    let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;
                    let kind=RasterRefinement::from_method(&request.method).ok_or_else(||refused("raster-selection-method-invalid"))?;
                    let bounds=self.bounds.ok_or_else(||refused("raster-selection-empty"))?;
                    self.refinement=Some(RasterRefinementJob::new(request.width,request.height,bounds,kind,config.selection_radius).map_err(refused)?);
                    self.pixel_writes=Some(0);
                }
            }
            _=>return Ok((true,receipt)),
        }Ok((self.stage==8,receipt))
    }
    /// 🖼️ Composites the visible canvas with the tiled compositor, one granted turn at a time, then releases its owner.
    fn advance_composite(&mut self,snapshot:&RasterSnapshot,config:&RasterConfig,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
        self.validate_work_roots(snapshot,config)?;
        if self.composite.is_none(){
            if self.composited{
                let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;
                self.placement=Some(layer_placement(&snapshot.layers,&request.layer_id,RasterTransform::default().as_affine()).ok_or_else(||refused("raster-selection-target-invalid"))?);
                self.stage=14;
            }else{*self.composite=Some(RasterCompositeWork::new(snapshot)?);}
            cx.consume_fuel(1);return Ok(());
        }
        let composite=self.composite.as_mut().ok_or_else(||refused("raster-selection-composite-missing"))?;
        if !self.composited&&composite.output_ready(){
            let turn=composite.take_result(cx.retained_grant());
            if let Some((result,progress))=turn.result?{
                cx.consume_retained(progress)?;self.canvas=result.image.pixels;self.composited=true;composite.cancel();
            }
            cx.consume_fuel(1);return Ok(());
        }
        let grant=cx.retained_grant();
        if self.composited{
            if let Some((poll,work))=cx.with_original_effect(grant,|_,effect|composite.close_step(32768,effect))?{
                let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
                semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;
            }
            if composite.terminal_is_empty(){self.composite.take();}
        }else if let Some((turn,work))=cx.with_original_effect(grant,|_,effect|composite.advance(snapshot,32768,effect))?{
            semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;
        }
        Ok(())
    }
    fn flood_source_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.pending_flood_source.is_some(){
            return Ok(RetirementDemand{copy_bytes:size_of::<Option<PixelFloodSelectionJob>>()+size_of::<Option<ArcLease<RasterImage>>>(),capacity_bytes:self.count()*6,depth:1,..Default::default()});
        }
        let mut demand=shared_allocation_value_demand::<RasterImage>()?;
        demand.copy_bytes+=size_of::<Option<RasterImage>>()+size_of::<Option<ArcLease<RasterImage>>>();
        Ok(demand)
    }
    fn advance_flood_source(&mut self,snapshot:&RasterSnapshot,config:&RasterConfig,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
        self.validate_work_roots(snapshot,config)?;
        let demand=self.flood_source_demand()?;
        let grant=cx.retained_grant();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(())}
        if let Some(source)=self.pending_flood_source.as_ref(){
            if cx.fuel_remaining()==0{return Ok(())}
            let first=self.points[0];
            let mut job=PixelFloodSelectionJob::new(source.0.as_ref().ok_or_else(||value_refused("raster-selection-source-missing"))?.clone(),first[0].floor() as u32,first[1].floor() as u32,config.fill_tolerance.min(255) as u8).map_err(|_|refused("raster-selection-flood-invalid"))?;
            let reserved=job.reserve_queue();
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:job.storage_capacity_bytes(),..Default::default()};
            self.flood=Some(job);
            self.pending_flood_source.take();
            cx.consume_fuel(1);cx.consume_retained(progress)?;
            reserved.map_err(|_|refused("raster-selection-reservation-failed"))?;
            self.stage=3;return Ok(());
        }
        if cx.fuel_remaining()<shared_allocation_work_demand(){return Ok(())}
        let Some((turn,performed))=cx.with_original_source_effect(grant,|_,effect|{
            let image=self.pending_flood_image.take().or_else(||self.source.as_mut().and_then(RasterPixelSourceWork::take_pixels)).ok_or_else(||value_refused("raster-selection-source-missing"))?;
            let turn=admit_shared_allocation(image,effect.grant(),effect.actual());
            let result=match turn.result{
                Ok((source,mut receipt))=>{*self.pending_flood_source=Some(ArcLease::new(source));receipt.copied_bytes=demand.copy_bytes;Ok(receipt)},
                Err((error,image))=>{*self.pending_flood_image=Some(image);Err(error)},
            };
            let work=turn.work as u64;
            if work!=0&&!effect.performed(work)?{return Err(value_refused("raster selection shared source work limit"))}
            result
        })?else{return Ok(())};
        cx.consume_work(performed);
        let receipt=turn.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;
        cx.consume_retained(receipt)?;
        Ok(())
    }
    fn advance_spans(&mut self,snapshot:&RasterSnapshot,config:&RasterConfig,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_work_roots(snapshot,config)?;
        let grant=cx.retained_grant();
        let writer=self.writer.as_mut().ok_or_else(||refused("selection page writer missing"))?;
        let Some((result,performed))=cx.with_original_source_effect(grant,|same,effect|writer.advance(&self.coverage,effect,&mut||!same.should_yield()&&!same.is_cancelled()))?else{return Ok(false)};
        cx.consume_work(performed);
        let (done,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;
        cx.consume_retained(progress)?;
        if done{self.stage=8;}
        Ok(done)
    }
    fn take_result(&mut self)->Result<Option<RasterPixelSelection>,OriginalTurnFailure>{
        if self.stage!=8||self.closing||self.spent{return Err(refused("raster-selection-result-incomplete"));}self.spent=true;
        let request=self.request.as_mut().ok_or_else(||refused("raster-selection-request-missing"))?;
        if request.method=="none"{return Ok(None);}
        let spans=self.writer.as_mut().and_then(SelectionSpanWriter::take).ok_or_else(||refused("selection page result missing"))?;
        Ok(Some(RasterPixelSelection {layer_id:std::mem::take(&mut request.layer_id),target:std::mem::take(&mut request.target),width:request.width,height:request.height,spans}))
    }
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(composite)=self.composite.as_ref(){return if composite.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<RasterCompositeWork>>(),depth:1,..Default::default()})}else{composite.close_demands(body)};}
        if let Some(source)=&self.source{return if source.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<RasterPixelSourceWork>>(),depth:1,..Default::default()})}else{source.close_demands(body)};}
        if let Some(writer)=&self.writer{return if writer.empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<SelectionSpanWriter>>(),depth:1,..Default::default()})}else{writer.close_demands(body)};}
        if let Some(active)=self.retirement.as_ref(){return store::os_store::snapshot_read::artifact_retirement_box_demands(active,body);}
        if self.garbage.is_some(){return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.garbage);}Ok(Default::default())
    }
    fn begin_closing(&mut self){
        if self.closing{return;}self.closing=true;
        let (mask,intersections,extra_points)=self.shape.take().map(|job|{let storage=job.into_storage();(storage.mask,storage.intersections,storage.points)}).unwrap_or_default();
        let (flood_mask,seen,queue,source)=self.flood.take().map(|job|{let storage=job.into_storage();(storage.mask,storage.seen,storage.queue,storage.source.map(ArcLease::new))}).unwrap_or_default();
        let (plane,ring)=self.refinement.take().map(|job|(job.plane,job.ring)).unwrap_or_default();
        if let Some(composite)=self.composite.as_mut(){composite.cancel();}
        self.garbage.replace(SelectionGarbage {request:self.request.take(),publication:std::mem::take(&mut self.publication),points:std::mem::take(&mut self.points),shape_points:extra_points,coverage:std::mem::take(&mut self.coverage),mask,flood_mask,intersections,seen,queue,source,pending_flood_image:self.pending_flood_image.take(),pending_flood_source:self.pending_flood_source.take(),matched:std::mem::take(&mut self.matched),plane,ring,canvas:std::mem::take(&mut self.canvas),sampled:std::mem::take(&mut self.sampled)});
    }
    fn close_one(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let grant=effect.grant();
        self.begin_closing();
        if let Some(composite)=self.composite.as_mut(){if !composite.terminal_is_empty(){return composite.close_step(body,effect)}let bytes=size_of::<Option<RasterCompositeWork>>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}self.composite.take();return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));}
        if let Some(owner)=self.source.as_mut(){if !owner.terminal_is_empty(){let turn=owner.close_step(effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}let bytes=size_of::<Option<RasterPixelSourceWork>>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}self.source=None;return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));}
        if let Some(owner)=self.writer.as_mut(){if !owner.empty(){return owner.close_step(body,effect)}let bytes=size_of::<Option<SelectionSpanWriter>>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}self.writer=None;return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));}
        if self.retirement.is_some(){store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement,body,effect)}else{let turn=store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.garbage,&mut self.retirement,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}
    }
    fn empty(&self)->bool{self.closing&&self.request.is_none()&&self.composite.is_none()&&self.source.is_none()&&self.writer.is_none()&&self.shape.is_none()&&self.flood.is_none()&&self.refinement.is_none()&&self.pending_flood_image.is_none()&&self.pending_flood_source.is_none()&&self.garbage.is_none()&&self.retirement.is_none()}
}

#[cfg(not(feature = "command-whitebox-tests"))]
impl<A:RasterWorkApp> ArtifactCommandWork<A> for SelectPixelsWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self)->&'static str{"selectPixels"}
    fn receive_original_command(&mut self,command:&mut RasterCommand,_cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.request.is_none(){let RasterCommand::SelectPixels(request)=command else{return Err(refused("raster-selection-route-mismatch"));};self.request=Some(std::mem::take(request));}Ok(true)}
    fn extent(&self,command:&RasterCommand,_snapshot:&RasterSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{matches!(command,RasterCommand::SelectPixels(_)).then_some(1)}
    fn work_demands(&self,input:&ArtifactCommandInputs<'_,A>,maximum_copy_bytes:usize)->Result<RetirementDemand,ValueError>{
        if self.stage==8{return Ok(RetirementDemand{copy_bytes:size_of::<Vec<RasterConfigMutation>>()+size_of::<RasterConfigMutation>(),capacity_bytes:if self.publication.capacity()==0{size_of::<RasterConfigMutation>()}else{0},depth:4,..Default::default()});}
        if self.stage==9{return self.flood_source_demand();}
        if self.stage==13{
            return match self.composite.as_ref(){
                Some(composite) if self.composited=>composite.close_demands(32768),
                Some(composite) if !composite.output_ready()=>composite.demands(32768),
                _=>Ok(RetirementDemand{copy_bytes:32768,depth:4,..Default::default()}),
            };
        }
        if self.stage==7{return self.writer.as_ref().ok_or_else(||value_refused("selection writer missing"))?.demands(maximum_copy_bytes);}
        if matches!(self.stage,2|11){if let Some(source)=&self.source{return if self.stage==11{source.geometry_demands(maximum_copy_bytes)}else{source.demands(maximum_copy_bytes)};}let request=self.request.as_ref().ok_or_else(||value_refused("selection request missing"))?;return RasterPixelSourceWork::begin_demands(input.snapshot,&request.layer_id,&request.target);}
        let capacity=match self.stage{1 if self.points.capacity()==0=>self.point_capacity()*size_of::<[f64;2]>(),4 if self.coverage.capacity()==0=>self.count(),5=>32768,10=>self.count()*6+self.points.len()*size_of::<f64>(),14 if self.sampled.capacity()==0=>self.count()*4,12 if self.refinement.is_none()=>{let request=self.request.as_ref().ok_or_else(||value_refused("selection request missing"))?;let kind=RasterRefinement::from_method(&request.method).ok_or_else(||value_refused("raster-selection-method-invalid"))?;RasterRefinementJob::capacity_bytes(request.width,request.height,self.bounds.ok_or_else(||value_refused("raster-selection-empty"))?,kind,input.config.selection_radius).map_err(value_refused)?},_=>0};
        let copy=32768;
        let depth=if self.stage==4{input.config.pixel_selection.as_ref().filter(|selection|self.previous_span<selection.spans.len()).map_or(Ok(4),|selection|selection.spans.rank_observation_demand(self.previous_span).map(|demand|demand.depth.max(4)))?}else{4};
        Ok(RetirementDemand {copy_bytes:copy,capacity_bytes:capacity,release_bytes:if self.stage==5{32768}else{0},depth})
    }
    fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,OriginalTurnFailure>{
        if cx.is_cancelled(){return Err(refused("raster-selection-cancelled"));}
        if cx.should_yield(){return Ok(ArtifactCommandWorkStep::Pending {stage:"selection-grant",preview:b""});}
        if self.request.is_none(){return Err(refused("raster-selection-original-command-required"));}
        if self.stage==8{
            let demand=RetirementDemand{copy_bytes:size_of::<Vec<RasterConfigMutation>>()+size_of::<RasterConfigMutation>(),capacity_bytes:if self.publication.capacity()==0{size_of::<RasterConfigMutation>()}else{0},depth:4,..Default::default()};
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(ArtifactCommandWorkStep::Pending{stage:"selection-publication",preview:b""});}
            if self.publication.capacity()==0{
                self.publication.try_reserve_exact(1).map_err(|_|refused("raster-selection-publication-reservation-failed"))?;
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<RasterConfigMutation>>(),retained_capacity_bytes:self.publication.capacity()*size_of::<RasterConfigMutation>(),..Default::default()};
                cx.consume_fuel(1);cx.consume_retained(progress)?;
                return Ok(ArtifactCommandWorkStep::Progress{stage:"selection-publication",preview:b""});
            }
            let selection=self.take_result()?;
            self.publication.push(RasterConfigMutation::SetPixelSelection(SetPixelSelectionEdit{selection}));
            cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterConfigMutation>()+size_of::<Vec<RasterConfigMutation>>(),..Default::default()})?;
            return Ok(ArtifactCommandWorkStep::Complete(Emit::config(std::mem::take(&mut self.publication))));
        }
        if self.stage==13{self.advance_composite(input.snapshot,input.config,cx)?;return Ok(ArtifactCommandWorkStep::Progress{stage:"selection-composite",preview:b""})}
        if self.stage==9{self.advance_flood_source(input.snapshot,input.config,cx)?;return Ok(ArtifactCommandWorkStep::Progress{stage:"selection-source",preview:b""})}
        if self.stage==7{self.advance_spans(input.snapshot,input.config,cx)?;return Ok(ArtifactCommandWorkStep::Progress{stage:"selection-spans",preview:b""})}
        let before=self.capacity();let initialized=self.initialized();let source_step=matches!(self.stage,2|11);
        let maximum_work=cx.fuel_remaining().min(if self.stage==14{SELECTION_SAMPLE_PIXELS}else{SELECTION_TURN_PIXELS} as u64)as usize;
        let advanced=self.advance_controlled(input.snapshot,input.config,cx.retained_grant(),maximum_work,&mut||!cx.should_yield()&&!cx.is_cancelled());cx.consume_fuel(self.cpu_units as u64);
        let (done,receipt)=advanced?;cx.consume_retained(receipt)?;
        if !source_step{cx.consume_retained(RetainedCloneProgress {copied_items:1,copied_bytes:self.pixel_writes.unwrap_or_else(||self.initialized().saturating_sub(initialized)+self.temporary_bytes),retained_capacity_bytes:self.capacity().saturating_sub(before)+self.temporary_bytes,released_bytes:self.temporary_bytes})?;}
        if !done{return Ok(ArtifactCommandWorkStep::Progress {stage:if self.stage==13{"selection-composite"}else if self.stage==14{"selection-sample"}else if self.stage==12{"selection-refine"}else{["selection-target","selection-path","selection-source","selection-raster","selection-restore","selection-combine","selection-reserve","selection-spans"][self.stage.min(7) as usize]},preview:b""});}
        Ok(ArtifactCommandWorkStep::Progress{stage:"selection-publication",preview:b""})
    }
    fn begin_close(&mut self){self.begin_closing();}
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{
        let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;let result=semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_one(body,effect))?;
        let progress=result.progress();
        Ok(if self.empty(){semio_framework_job::InteractiveJobCloseStep::Complete {progress}}else{semio_framework_job::InteractiveJobCloseStep::Pending {progress}})
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.depth)}
    fn terminal_is_empty(&self)->bool{self.empty()}
}

#[cfg(all(test, feature = "command-whitebox-tests"))]
#[path="../🧪️tests/🥣️companion/🎯️select-pixels/🦀️.rs"]
mod tests;

