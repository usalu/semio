//! 🖌️ Bounded pixel and mask edit intent: the layer, the tool and the samples in the target image's pixels — a brush or
//! eraser stroke dispatched as `paintStroke` (once on release when short, else streamed in batches of
//! [`RASTER_STROKE_STREAM_BATCH`] samples under one press id and committed on release), a bucket click dispatched at once
//! as `fillRegion`. The editor's tools build the parametric leaf from them and the session style, and its ONE
//! deterministic engine paints or floods it — the editor previews a streamed stroke from its window transient. A stroke
//! holds while its target's placement holds (the layer selected, paintable, at the same pixel grid in the world): the
//! leaf names samples and brush, never the image under them, so the image's content changing — a preview, a peer's
//! edit — never cancels it.
use super::{affine_from_json,rollover_stroke,Affine,LayerNode,MaskState,Point,RasterHost,STROKE_POINT_CAP};
pub use semio_framework_surface_paint_model::{EditParams, PaintEditCommand, PaintTarget};
use std::sync::atomic::{AtomicU64,Ordering};

#[path = "🖌️live-stroke/🦀️.rs"]
pub(super) mod live_stroke;
#[path = "👣️retouch-preview/🦀️.rs"]
pub(super) mod retouch_preview;
pub(super) use semio_framework_surface_paint_model::held_previews;
#[path = "⏳️settling/🦀️.rs"]
pub(super) mod settling;
pub(super) use semio_framework_surface_paint_model::resend;
use semio_framework_surface_paint_model::compaction;

/// 🌊️ How many new samples a stroke gathers before it streams them as one `paintStroke{phase: stream}` tick.
pub const RASTER_STROKE_STREAM_BATCH:usize=16;

/// 🆔️ Numbers every edit of this process, so that no press id is ever reused.
static STROKE_PRESS:AtomicU64=AtomicU64::new(0);

pub(super) struct PaintGesture {
    pub(super) command:PaintEditCommand,
    pub(super) world:Affine,
    inverse:Affine,
    extent:(u32,u32),
    pub(super) points:Vec<[f64;2]>,
    pub(super) pressures:Vec<u8>,
    sent:usize,
    pub(super) live:Option<live_stroke::LiveStroke>,
    settled:usize,
    pub(super) full:bool,
    spacing:f64,
    pub(super) retouch:Option<retouch_preview::RetouchPreview>,
}

fn next_press()->String{format!("press:{}",STROKE_PRESS.fetch_add(1,Ordering::Relaxed))}

fn centered(world:Affine,width:u32,height:u32,extent:(u32,u32))->Affine {
    world*Affine::new([f64::from(width)/f64::from(extent.0.max(1)),0.0,0.0,f64::from(height)/f64::from(extent.1.max(1)),-f64::from(width)/2.0,-f64::from(height)/2.0])
}

fn mask_placement(host:&RasterHost,mask:&MaskState,parent:Affine,owner:Affine)->(Affine,(u32,u32)){
    let descriptor=&mask.descriptor;
    let extent=descriptor.image_key.as_deref().and_then(|key|host.buffers.paint.get(key)).map(|image|(image.width,image.height)).unwrap_or((mask.width,mask.height));
    let world=if descriptor.linked{parent*owner}else{parent}*affine_from_json(&descriptor.transform);
    (centered(world,descriptor.width.unwrap_or(extent.0),descriptor.height.unwrap_or(extent.1),extent),extent)
}

/// 🎯️ Where the selected layer's paint target sits: its pixel grid in the world and its pixel extent; `None` when the
/// layer is hidden, protected, missing or has no such target.
pub(super) fn target(host:&RasterHost,layers:&[LayerNode],id:&str,parent:Affine,selecting:bool)->Option<(Affine,(u32,u32))>{
    for layer in layers {match layer{
        LayerNode::Pixel {id:layer_id,visible:true,locked,transform,width,height,image_key,mask,..} if layer_id==id&&(selecting||!*locked)=>{
            return match host.paint_target{
                PaintTarget::Mask=>mask.as_ref().map(|mask|mask_placement(host,mask,parent,*transform)),
                PaintTarget::Pixels=>{
                    let fallback=RasterHost::layer_pixel_buffer_key(id);let extent=host.buffers.paint.get(image_key.as_deref().unwrap_or(&fallback)).map(|image|(image.width,image.height)).unwrap_or((*width,*height));
                    Some((centered(parent* *transform,*width,*height,extent),extent))
                }
            };
        }
        LayerNode::Group {id:layer_id,visible:true,locked,transform,children,mask,..} if selecting||!*locked=>{
            if layer_id==id&&host.paint_target==PaintTarget::Mask{return mask.as_ref().map(|mask|mask_placement(host,mask,parent,*transform));}
            if let Some(value)=target(host,children,id,parent* *transform,selecting){return Some(value);}
        }
        _=>{}
    }}
    None
}

/// 🔁️ The inverse of a pixel grid placement, `None` when it is degenerate.
pub(super) fn inverted(matrix:Affine)->Option<Affine>{
    let [a,b,c,d,e,f]=matrix.as_coeffs();let determinant=a*d-b*c;
    (determinant.is_finite()&&determinant.abs()>=1e-12).then(||Affine::new([d/determinant,-b/determinant,-c/determinant,a/determinant,(c*f-d*e)/determinant,(b*e-a*f)/determinant]))
}

/// 📍️ `world` in the image pixels of the selected layer's target, locked layers included: sampling reads them.
pub(super) fn local_point(host:&RasterHost,world:Point)->Option<(String,[f64;2])>{
    let id=host.selected_ids.first()?;
    let (matrix,_)=target(host,&host.document.layers,id,Affine::IDENTITY,true)?;
    let local=inverted(matrix)?*world;
    (local.x.is_finite()&&local.y.is_finite()).then(||(id.clone(),[local.x,local.y]))
}

/// ✉️ The bytes a retouch path may take as text pages ([`encode_path`](semio_framework_pixels_adjust::encode_path)) beside
/// the other arguments of its one action, which holds 16 KiB of strings.
pub(super) use semio_framework_surface_paint_model::RETOUCH_PATH_BYTES;

/// 🧱️ The farthest from the image's origin a retouch point lies, in pixels.
const RETOUCH_COORDINATE_REACH:f64=32_767.0;

/// 📏️ Where the straight retouch line from `from` towards `to` ends for a brush of `size` pixels: `to`, or the farthest point
/// one edit still carries — inside the retouch coordinates and within [`MAXIMUM_DABS`](semio_framework_pixels_adjust::MAXIMUM_DABS)
/// stamps at the kernel's spacing.
pub(super) fn straight_retouch_end(from:[f64;2],to:[f64;2],size:f64)->[f64;2]{
    let spacing=(size*16.0).round().clamp(16.0,16_384.0).div_euclid(8.0).max(16.0)/16.0;
    let delta=[to[0]-from[0],to[1]-from[1]];
    let length=delta[0].hypot(delta[1]);
    let mut share=(spacing*(semio_framework_pixels_adjust::MAXIMUM_DABS-1) as f64/length).min(1.0);
    for axis in 0..2{
        if delta[axis].abs()>0.0{share=share.min(((RETOUCH_COORDINATE_REACH.copysign(delta[axis])-from[axis])/delta[axis]).max(0.0));}
    }
    [from[0]+delta[0]*share,from[1]+delta[1]*share]
}

impl PaintGesture {
    pub fn begin(host:&RasterHost,point:Point,tool:&'static str)->Option<Self>{
        let id=host.selected_ids.first()?;
        let (matrix,extent)=target(host,&host.document.layers,id,Affine::IDENTITY,false)?;
        let inverse=inverted(matrix)?;
        let mut gesture=Self{command:PaintEditCommand{layer_id:id.clone(),target:host.paint_target,tool,points:Vec::new(),pressures:Vec::new(),params:host.edit_params(tool),phase:None,reason:None,press:next_press()},world:matrix,inverse,extent,points:Vec::with_capacity(STROKE_POINT_CAP),pressures:Vec::with_capacity(STROKE_POINT_CAP),sent:0,live:None,settled:0,full:false,spacing:(f64::from(host.brush_size)/8.0).max(1.0),retouch:None};gesture.push(point,host.pointer_pressure);gesture.live=host.live_stroke(tool,id,extent);if let (Some(live),Some(&first))=(gesture.live.as_mut(),gesture.points.first()){live.extend(first);}Some(gesture)
    }

    /// 🔒️ The edit a press on a locked layer dispatches so that the editor says why nothing is painted.
    pub fn locked_edit(host:&RasterHost,point:Point,tool:&'static str)->Option<PaintEditCommand>{
        let id=host.selected_ids.first()?;
        if target(host,&host.document.layers,id,Affine::IDENTITY,false).is_some(){return None;}
        let (_,local)=local_point(host,point)?;
        let points=if tool=="gradient"{vec![local,local]}else{vec![local]};
        Some(PaintEditCommand{layer_id:id.clone(),target:host.paint_target,tool,pressures:vec![255;points.len()],points,params:host.edit_params(tool),phase:None,reason:None,press:next_press()})
    }

    /// 🪣️ One bucket or magic eraser click on the selected layer's target: the clicked point in its image's pixels, or nothing when the
    /// layer cannot be filled or the point is off its pixel grid.
    pub fn click(host:&RasterHost,point:Point,tool:&'static str)->Option<PaintEditCommand>{
        let Some(mut gesture)=Self::begin(host,point,"brush") else {return Self::locked_edit(host,point,tool)};
        let [x,y]=*gesture.points.first()?;
        if !(x>=0.0&&y>=0.0&&x<f64::from(gesture.extent.0)&&y<f64::from(gesture.extent.1)){return None;}
        gesture.command.tool=tool;
        gesture.command.points=std::mem::take(&mut gesture.points);
        gesture.command.pressures=std::mem::take(&mut gesture.pressures);
        Some(gesture.command)
    }

    /// 🎯️ Whether the gesture still holds: the same layer selected, its same target paintable at the same pixel grid.
    pub fn matches(&self,host:&RasterHost)->bool{
        host.selected_ids.first()==Some(&self.command.layer_id)&&host.paint_target==self.command.target&&target(host,&host.document.layers,&self.command.layer_id,Affine::IDENTITY,false).is_some_and(|(world,extent)|world.as_coeffs()==self.world.as_coeffs()&&extent==self.extent)
    }

    /// ⌨️ A keyboard edit on the selected layer's target: `points` already in the target image's pixels, whole and un-streamed like a pointer click.
    pub fn keyboard_edit(host:&RasterHost,tool:&'static str,points:Vec<[f64;2]>)->Option<PaintEditCommand>{
        let id=host.selected_ids.first()?;
        target(host,&host.document.layers,id,Affine::IDENTITY,false)?;
        Some(PaintEditCommand{layer_id:id.clone(),target:host.paint_target,tool,pressures:vec![255;points.len()],points,params:host.edit_params(tool),phase:None,reason:None,press:next_press()})
    }

    /// ✂️ The stream tick a stroke at [`STROKE_POINT_CAP`] samples hands out before it restarts its buffer at the last sample, so the gesture stays one history step.
    pub fn rollover(&mut self)->Option<PaintEditCommand>{
        if !self.streams(){return None;}
        let rolled=rollover_stroke(&self.points,self.sent,STROKE_POINT_CAP)?;
        let batch=self.pressures[self.sent.min(self.pressures.len())..].to_vec();
        self.pressures.drain(..self.pressures.len().saturating_sub(1));
        self.points=rolled.points;self.sent=rolled.sent;
        Some(PaintEditCommand{points:rolled.batch,pressures:batch,phase:Some("stream"),..self.command.clone()})
    }

    /// 👣️ Starts the preview of a retouch stroke, once its parameters are settled.
    pub(super) fn preview_retouch(&mut self,host:&RasterHost,tool:&'static str){
        self.retouch=retouch_preview::RetouchPreview::begin(host,&self.command.layer_id,tool,self.command.params);
        if let (Some(preview),Some(&first))=(self.retouch.as_mut(),self.points.first()){preview.extend(first);}
    }

    pub fn push(&mut self,world:Point,pressure:u8){
        let local=self.inverse*world;
        let retouch=matches!(self.command.params,EditParams::Retouch{..});
        if !local.x.is_finite()||!local.y.is_finite()||local.x.abs()>1_000_000.0||local.y.abs()>1_000_000.0||self.full||!retouch&&self.points.len()>=STROKE_POINT_CAP{return;}
        let grid=if retouch{16.0}else{1000.0};
        let point=[(local.x*grid).round()/grid,(local.y*grid).round()/grid];
        if matches!(self.command.params,EditParams::Gradient{..}){self.points.truncate(1);self.pressures.truncate(1);}
        if self.points.last()==Some(&point){return;}
        self.points.push(point);
        if !retouch{self.pressures.push(pressure);}
        if retouch&&!self.make_room(){self.points.pop();self.full=true;return;}
        if let Some(live)=self.live.as_mut(){live.extend(point);}
        if let Some(preview)=self.retouch.as_mut(){preview.extend(point);}
    }

    /// 🪢️ Once a retouch path gets close to a limit of its edit, drops samples from the part not yet simplified, so that no
    /// sample is more than a quarter pixel off; `false` when the newest sample no longer fits even then.
    fn make_room(&mut self)->bool{
        if compaction::fits(&self.points,self.spacing,0.875){return true;}
        if self.points.len()>=self.settled+64{
            let tail=compaction::simplified(&self.points[self.settled.saturating_sub(1)..]);
            self.points.truncate(self.settled.saturating_sub(1));
            self.points.extend(tail);
            self.settled=self.points.len();
            if let Some(preview)=self.retouch.as_mut(){preview.replay(&self.points);}
        }
        compaction::fits(&self.points,self.spacing,1.0)
    }

    /// 🌊️ The next stream tick once [`RASTER_STROKE_STREAM_BATCH`] new samples gathered: those samples under the press id.
    pub fn stream(&mut self)->Option<PaintEditCommand>{
        if !self.streams()||self.points.len()-self.sent<RASTER_STROKE_STREAM_BATCH{return None;}
        let points=self.points[self.sent..].to_vec();
        let pressures=self.pressures[self.sent..].to_vec();
        self.sent=self.points.len();
        Some(PaintEditCommand{points,pressures,phase:Some("stream"),..self.command.clone()})
    }

    /// 🏁️ The release: the whole stroke at once when nothing streamed, else the commit of the samples not yet streamed.
    pub fn finish(&mut self)->Option<PaintEditCommand>{
        if self.sent>0{
            return Some(PaintEditCommand{points:self.points[self.sent..].to_vec(),pressures:self.pressures[self.sent..].to_vec(),phase:Some("commit"),..self.command.clone()});
        }
        if self.points.len()<if matches!(self.command.params,EditParams::Gradient{..}){2}else{1}{return None;}
        Some(PaintEditCommand{points:self.points.clone(),pressures:self.pressures.clone(),..self.command.clone()})
    }

    /// 🧯️ A dropped gesture: the abort of its press when it already streamed (the editor holds an open stroke), else nothing.
    pub fn abandon(&self)->Option<PaintEditCommand>{
        (self.sent>0).then(||PaintEditCommand{points:Vec::new(),pressures:Vec::new(),phase:Some("abort"),reason:Some("captureLost"),..self.command.clone()})
    }

    /// 🌊️ Whether the stroke streams its samples while it is drawn: brush, pencil and eraser do, a retouch stroke and a gradient
    /// are one dispatch on release.
    fn streams(&self)->bool{self.command.params==EditParams::None}

    pub fn close_step(&mut self)->bool{
        if self.points.pop().is_some()||self.pressures.pop().is_some(){return false;}
        if self.live.as_mut().is_some_and(|live|!live.close_step()){return false;}
        self.live=None;
        self.retouch=None;
        self.command.close_step()
    }
}
