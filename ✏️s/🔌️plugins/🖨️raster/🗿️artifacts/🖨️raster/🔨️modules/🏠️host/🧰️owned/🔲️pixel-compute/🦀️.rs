//! 🔲️ Eight semantic pixel routes share source preparation, bounded coverage and pixel jobs, and explicit owner retirement.
use super::*;
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;
use semio_framework_pixels::{RasterImage,editing::{PixelEditJob,PixelFloodSelectionJob,PixelOperation,StrokeSweep}};
use semio_framework_value::retirement::{
    allocation_return::{shared_allocation_bytes,shared_allocation_work_demand},
    arc_custody::{ArcLease,admit_shared_allocation,shared_allocation_value_demand},
};
use semio_s_artifact_raster_raster_mutations_pixels::{apply_filter,fill_region,gradient_fill,paint_stroke,retouch_stroke,transform_image,write_pixel_region};
#[path="🧽️erase-similar/🦀️.rs"]
mod erase_similar_pixels;
use semio_s_artifact_raster_raster_mutations_pixels::kernel_job::{RasterKernelIntent,RasterKernelJob};

#[path="🔒️alpha-lock/🦀️.rs"]
mod alpha_lock;
#[path="🧽️erase-similar/🦀️.rs"]

#[derive(Default,semio_framework_value::RetireOwned)]
struct ComputeOwned {
    before: Option<RasterImage>,
    after: Option<RasterImage>,
    selection: Option<Vec<u8>>,
    retired_selection: Option<Vec<u8>>,
    operation: Option<PixelOperation>,
    edit: Option<PixelEditJob>,
    flood: Option<PixelFloodSelectionJob>,
    flood_source: Option<ArcLease<RasterImage>>,
    seen: Vec<bool>,
    queue: Vec<u32>,
    points: Vec<[f64;2]>,
    segments: Vec<usize>,
    window: Option<RasterImage>,
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Begin,Source,ReserveSelection,Selection,ReservePoints,Points,Operation,ReserveErase,Erase,StartFlood,ReserveFloodQueue,Flood,EndFlood,AdmitEdit,Scratch,Edit,EndEdit,Seed,ScratchStroke,ReserveWindow,FillWindow,Stroke,Merge,EndStroke,ReserveWrite,Write,AdmitKernel,Kernel,AdmitNeighbourhood,Neighbourhood,LockAlpha,Done }

/// 🧮️ The kernel job `operation` runs instead of a pixel-engine edit: an effect filter, a gradient or a retouch stroke.
fn kernel_intent(operation: &RasterMutation) -> Option<RasterKernelIntent> {
    match operation {
        RasterMutation::ApplyFilter(value) => apply_filter::effect(value).map(RasterKernelIntent::Effect),
        RasterMutation::GradientFill(value) => gradient_fill::intent(value),
        RasterMutation::RetouchStroke(value) => retouch_stroke::intent(value),
        _ => None,
    }
}

/// 🧵️ No partially initialized or filtered image is observable before both prepared buffers are complete.
pub struct RasterPixelComputeWork {
    owned: std::mem::ManuallyDrop<Option<ComputeOwned>>,
    retirement: std::mem::ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
    source: Option<RasterPixelSourceWork>,
    phase: Phase,
    clip_span: Option<paint_stroke::RasterSelectionSpan>,
    selected_span: usize,
    cursor: usize,
    run: usize,
    passed: usize,
    flood_complete: bool,
    sweep: Option<StrokeSweep>,
    kernel: Option<RasterKernelJob>,
    neighbourhood: Option<apply_filter::NeighbourhoodJob>,
    visual: Option<RasterPreviewSeed>,
    seeded: bool,
    chunk: usize,
    merged: bool,
    stroke_changed: Option<bool>,
    work_units:usize,
    closing: bool,
}

pub trait Need<T>{fn need(self,message:&'static str)->Result<T,ValueError>;}
impl<T> Need<T> for Option<T>{fn need(self,message:&'static str)->Result<T,ValueError>{self.ok_or_else(||compute_error(message))}}
/// 🧼️ Pixel `index` as a stroke finds it: from `frame` (a mask read as its coverage), or the blank of an imageless target.
fn unpainted(frame:Option<&[u8]>,mask:bool,index:usize)->[u8;4]{
    let Some(frame)=frame else{return if mask{[255;4]}else{[0;4]};};
    let at=index*4;let pixel=[frame[at],frame[at+1],frame[at+2],frame[at+3]];
    if mask{[255,255,255,semio_framework_pixels::compositing::layers::mask_coverage(pixel)]}else{pixel}
}

/// 🌊️ The seed and tolerance of the connected region `operation` floods, `None` when it floods none.
fn flood_seed(operation: &RasterMutation) -> Option<(u32,u32,u32)> {
    match operation {
        RasterMutation::FillRegion(value) => Some((value.seed.x,value.seed.y,value.tolerance)),
        RasterMutation::EraseSimilar(value) if value.contiguous => Some((value.seed.x,value.seed.y,value.tolerance)),
        _ => None,
    }
}

fn compute_error(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue,message) }

pub fn pixel_target(operation: &RasterMutation) -> Option<(&str,&str)> {
    match operation {
        RasterMutation::PaintStroke(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::FillRegion(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::EraseSimilar(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::ApplyFilter(value) => Some((&value.layer_id,"pixels")),
        RasterMutation::TransformImage(value) => Some((&value.layer_id,"pixels")),
        RasterMutation::FillSelection(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::WritePixelRegion(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::GradientFill(value) => Some((&value.layer_id,&value.target)),
        RasterMutation::RetouchStroke(value) => Some((&value.layer_id,"pixels")),
        _ => None,
    }
}

fn selection(operation: &RasterMutation) -> Option<&semio_s_artifact_raster_raster_model::RasterSelectionSpans> {
    match operation {
        RasterMutation::PaintStroke(value) => value.selection.as_ref(),
        RasterMutation::FillRegion(value) => value.selection.as_ref(),
        RasterMutation::EraseSimilar(value) => value.selection.as_ref(),
        RasterMutation::ApplyFilter(value) => value.selection.as_ref(),
        RasterMutation::FillSelection(value) => value.selection.as_ref(),
        RasterMutation::GradientFill(value) => value.selection.as_ref(),
        RasterMutation::RetouchStroke(value) => value.selection.as_ref(),
        _ => None,
    }
}

/// 🧵️ The key of the kept original `operation` measures its paint against: set for a later part of a split stroke.
fn kept_original(operation: &RasterMutation) -> Option<&str> {
    match operation { RasterMutation::PaintStroke(value) => value.split.as_ref().filter(|split| !split.opens).map(|split| split.original.as_str()), _ => None }
}

fn valid_fields(operation: &RasterMutation) -> bool {
    let unit = |value:f64|value.is_finite()&&(0.0..=1.0).contains(&value);
    let color = |value:&[f64]|value.len()==4&&value.iter().copied().all(unit);
    match operation {
        RasterMutation::PaintStroke(value) => paint_stroke::RASTER_PAINT_TARGETS.contains(&value.target.as_str())&&paint_stroke::RASTER_PAINT_TOOLS.contains(&value.tool.as_str())&&!value.points.is_empty()&&value.points.len()<=paint_stroke::RASTER_STROKE_MAXIMUM_LEAF_POINTS&&value.brush.size.is_finite()&&(0.1..=4096.0).contains(&value.brush.size)&&unit(value.brush.hardness)&&unit(value.brush.opacity)&&color(&value.brush.color),
        RasterMutation::FillRegion(value) => paint_stroke::RASTER_PAINT_TARGETS.contains(&value.target.as_str())&&value.tolerance<=255&&color(&value.color),
        RasterMutation::EraseSimilar(value) => semio_s_artifact_raster_raster_mutations_pixels::erase_similar::invariant(value).is_ok(),
        RasterMutation::FillSelection(value) => paint_stroke::RASTER_PAINT_TARGETS.contains(&value.target.as_str())&&color(&value.color),
        RasterMutation::ApplyFilter(value) => apply_filter::invalid_field(value).is_none(),
        RasterMutation::GradientFill(value) => gradient_fill::invariant(value).is_ok(),
        RasterMutation::RetouchStroke(value) => retouch_stroke::invariant(value).is_ok(),
        RasterMutation::TransformImage(value) => transform_image::RASTER_IMAGE_TRANSFORMS.contains(&value.operation.as_str())&&match value.operation.as_str(){"resize"=>(1..=16384).contains(&value.width)&&(1..=16384).contains(&value.height)&&value.x==0&&value.y==0,"crop"=>(1..=16384).contains(&value.width)&&(1..=16384).contains(&value.height)&&!value.bilinear,_=>value.x==0&&value.y==0&&value.width==0&&value.height==0&&!value.bilinear},
        RasterMutation::WritePixelRegion(value) => paint_stroke::RASTER_PAINT_TARGETS.contains(&value.target.as_str())&&value.width>0&&value.height>0&&u64::from(value.width).checked_mul(u64::from(value.height)).and_then(|area|write_pixel_region::covered_pixels(&value.runs,area)).and_then(|count|count.checked_mul(4)).is_some_and(|bytes|bytes==value.samples.len() as u64),
        _ => false,
    }
}

impl RasterPixelComputeWork {
    pub fn new() -> Self { Self { owned:std::mem::ManuallyDrop::new(Some(ComputeOwned::default())),retirement:std::mem::ManuallyDrop::new(None),source:None,phase:Phase::Begin,clip_span:None,selected_span:0,cursor:0,run:0,passed:0,flood_complete:false,sweep:None,kernel:None,neighbourhood:None,visual:None,seeded:false,chunk:0,merged:false,stroke_changed:None,work_units:0,closing:false } }

    pub fn last_work_units(&self)->usize{self.work_units}

    pub fn visual(&mut self,seed:RasterPreviewSeed){self.visual=Some(seed);}

    pub fn stroke_changed(&self)->Option<bool>{self.stroke_changed}

    /// 🔗️ The key of the preview this computation continues.
    pub fn preview_chain(&self)->Option<&str>{self.visual.as_ref().and_then(|seed|seed.chain.as_deref())}

    fn chunk_end(&self,points:usize)->usize{points.min(self.chunk+paint_stroke::RASTER_STROKE_MAXIMUM_POINTS)}

    fn data(&self) -> Result<&ComputeOwned,ValueError> { self.owned.as_ref().need("pixel compute owner is absent") }

    pub fn descriptor(&self)->Result<&RasterPixelSourceDescriptor,ValueError>{self.source.as_ref().need("pixel source owner missing")?.descriptor()}

    pub fn copied_points(&self)->usize {self.owned.as_ref().map_or(0,|data|data.points.len())}

    fn operation_phase(operation:&RasterMutation)->Phase {if matches!(operation,RasterMutation::PaintStroke(_)){Phase::ReservePoints}else{Phase::Operation}}

    fn count(&self) -> Result<usize,ValueError> { let descriptor=self.source.as_ref().need("pixel compute source is absent")?.descriptor()?;Ok(descriptor.width as usize*descriptor.height as usize) }

    fn edit_budget(&self,operation:&RasterMutation,body:usize)->Result<(usize,usize),ValueError> {
        let data=self.data()?;let edit=data.edit.as_ref().need("pixel edit job is absent")?;
        let total=edit.output.width as usize*edit.output.height as usize;
        let budget=edit.recommended_grant().min(total-self.cursor).min(body.min(32768)/4);
        if budget==0{return Ok((0,4));}
        Ok((budget,if matches!(operation,RasterMutation::PaintStroke(_)){body.min(32768).max(size_of::<usize>())}else{budget*4}))
    }

    pub fn demands(&self,snapshot:&RasterSnapshot,operation:&RasterMutation,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError> {
        if self.closing{return Err(compute_error("pixel computation is closing"))}
        let data=self.data()?;let mut demand=semio_framework_value::RetirementDemand{depth:1,..Default::default()};
        match self.phase {
            Phase::Begin=>{let(layer,target)=pixel_target(operation).need("pixel mutation required")?;return RasterPixelSourceWork::begin_demands(snapshot,layer,target)},
            Phase::Source=>return self.source.as_ref().need("pixel source missing")?.demands(body),
            Phase::ReserveSelection=>demand.capacity_bytes=self.count()?,
            Phase::Selection=>{let spans=selection(operation).need("pixel selection disappeared")?;if self.clip_span.is_none()&&self.selected_span<spans.len(){demand=spans.rank_observation_demand(self.selected_span)?;demand.copy_bytes=size_of::<paint_stroke::RasterSelectionSpan>();}else{let remaining=self.count()?-data.selection.as_ref().map_or(0,Vec::len);demand.copy_bytes=if remaining==0{0}else{remaining.min(body.min(32768)).max(1)};}},
            Phase::ReservePoints=>if let RasterMutation::PaintStroke(value)=operation{demand.capacity_bytes=value.points.len().min(paint_stroke::RASTER_STROKE_MAXIMUM_POINTS)*size_of::<[f64;2]>();},
            Phase::Points=>if let RasterMutation::PaintStroke(value)=operation{demand.copy_bytes=(self.chunk_end(value.points.len())-self.chunk-data.points.len()).min(body.min(32768)/size_of::<[f64;2]>()).max(1)*size_of::<[f64;2]>();},
            Phase::Seed=>demand.copy_bytes=((self.count()?-self.cursor)*4).min(body.min(32768)/4*4).max(4),
            Phase::Operation=>if flood_seed(operation).is_some()&&!self.flood_complete{return shared_allocation_value_demand::<RasterImage>();},
            Phase::StartFlood=>demand.capacity_bytes=self.count()?.saturating_mul(2),
            Phase::ReserveFloodQueue=>demand.capacity_bytes=self.count()?.saturating_mul(size_of::<u32>()),
            Phase::Flood=>demand.copy_bytes=if body<26{26}else{((body.min(32768)-5)/21).min(1024)*21+5},
            Phase::EndFlood=>{demand.copy_bytes=size_of::<semio_framework_pixels::editing::PixelFloodStorage>()+size_of::<RasterImage>();demand.release_bytes=shared_allocation_bytes::<RasterImage>();},
            Phase::AdmitEdit=>{let image=data.before.as_ref().need("pixel input missing")?;let editing=data.operation.as_ref().need("pixel operation missing")?;editing.validate(image,data.selection.is_some()).map_err(|_|compute_error("pixel operation is invalid for the image"))?;let(width,height)=editing.extent(image);demand.capacity_bytes=width as usize*height as usize*4;},
            Phase::Scratch=>demand.capacity_bytes=data.edit.as_ref().need("pixel edit missing")?.scratch_reservation_bytes(),
            Phase::Edit=>demand.copy_bytes=self.edit_budget(operation,body)?.1,
            Phase::EndEdit=>demand.copy_bytes=size_of::<semio_framework_pixels::editing::PixelEditStorage>(),
            Phase::ScratchStroke=>{let points=data.operation.as_ref().and_then(PixelOperation::stroke_points).need("stroke missing")?.len();if data.segments.capacity()<points{demand.capacity_bytes=points*size_of::<usize>();}},
            Phase::ReserveWindow=>if data.window.is_none(){demand.capacity_bytes=self.window_bytes(operation)?;},
            Phase::FillWindow=>{let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();let filled=data.window.as_ref().need("stroke window missing")?.pixels.len();demand.copy_bytes=(rect.width as usize*rect.height as usize*4-filled).min(body.min(32768)/4*4).max(4);},
            Phase::Merge=>{let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();demand.copy_bytes=((rect.width as usize*rect.height as usize-self.cursor)*4).min(body.min(32768)/4*4).max(4);},
            Phase::EndStroke=>demand.copy_bytes=size_of::<StrokeSweep>(),
            Phase::Stroke=>demand.copy_bytes=body.min(32768).max(size_of::<usize>()),
            Phase::ReserveWrite=>demand.capacity_bytes=self.count()?*4,
            Phase::ReserveErase=>demand.capacity_bytes=self.count()?*4,
            Phase::Erase=>{let remaining=self.count()?*4-data.after.as_ref().map_or(0,|image|image.pixels.len());demand.copy_bytes=remaining.min(body.min(32768)/4*4).max(4);},
            Phase::Write=>{let remaining=self.count()?*4-data.after.as_ref().map_or(0,|image|image.pixels.len());demand.copy_bytes=if remaining==0{0}else{remaining.min(body.min(32768)/4*4).max(4)};},
            Phase::AdmitKernel=>demand.capacity_bytes=self.count()?.saturating_mul(5),
            Phase::Kernel=>demand.copy_bytes=body.min(32768).max(4),
            Phase::AdmitNeighbourhood=>{let RasterMutation::ApplyFilter(value)=operation else{return Err(compute_error("filter operation missing"))};let image=data.before.as_ref().need("pixel input missing")?;demand.capacity_bytes=apply_filter::NeighbourhoodJob::capacity_bytes(value,image.width,image.height,data.selection.is_some());},
            Phase::Neighbourhood=>demand.copy_bytes=body.min(32768).max(4),
            Phase::LockAlpha=>demand.copy_bytes=((self.count()?-self.cursor)*4).min(body.min(32768)/4*4).max(4),
            Phase::Done=>{},
        }
        Ok(demand)
    }

    pub fn advance(&mut self,snapshot:&RasterSnapshot,operation:&RasterMutation,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError> {
        self.advance_controlled(snapshot,operation,grant,1024,||false)
    }

    pub fn advance_controlled(&mut self,snapshot:&RasterSnapshot,operation:&RasterMutation,grant:RetainedCloneGrant,work_budget:usize,mut should_stop:impl FnMut()->bool)->Result<RetainedCloneStep,ValueError>{
        self.work_units=0;
        let demand=self.demands(snapshot,operation,grant.maximum_copy_bytes)?;
        let alpha_locked=alpha_lock::locked(snapshot,operation);
        if work_budget==0||should_stop()||grant.maximum_items==0||grant.maximum_depth<demand.depth||raster_short(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
        self.work_units=1;
        if self.phase==Phase::Begin{
            if !valid_fields(operation){return Err(compute_error("pixel mutation fields are invalid"))}
            let(layer,target)=pixel_target(operation).need("pixel mutation required")?;
            let Some((mut source,receipt))=RasterPixelSourceWork::begin(snapshot,layer,target,grant)?else{return Ok(RetainedCloneStep::Progress(Default::default()))};
            self.source=Some(source);self.phase=Phase::Source;return Ok(RetainedCloneStep::Progress(receipt))
        }
        if self.phase==Phase::Source{
            let source=self.source.as_mut().need("pixel source owner missing")?;if source.geometry_ready()&&source.descriptor()?.protected{return Err(compute_error("pixel layer is protected"))}if alpha_lock::locked(snapshot,operation)&&alpha_lock::erases(operation){return Err(compute_error("pixel layer transparency is locked"))}let step=source.advance(snapshot,grant)?;
            if matches!(step,RetainedCloneStep::Complete(_)){self.owned.as_mut().unwrap().before=source.take_pixels();self.phase=if let Some(spans)=selection(operation){let descriptor=source.descriptor()?;if spans.maximum_end()>u64::from(descriptor.width)*u64::from(descriptor.height){return Err(compute_error("pixel selection lies outside image"))}if matches!(operation,RasterMutation::PaintStroke(_)){Self::operation_phase(operation)}else{Phase::ReserveSelection}}else{Self::operation_phase(operation)};}
            return Ok(RetainedCloneStep::Progress(step.progress()))
        }
        let count=self.count()?;
        if matches!(self.phase,Phase::Seed|Phase::FillWindow|Phase::Merge){return self.advance_pixels(snapshot,operation,demand,grant,work_budget);}
        if self.phase==Phase::LockAlpha{return self.advance_lock(snapshot,operation,demand,grant,work_budget);}
        let window_bytes=if self.phase==Phase::ReserveWindow{self.window_bytes(operation)?}else{0};
        let edit_budget=if self.phase==Phase::Edit{Some(self.edit_budget(operation,grant.maximum_copy_bytes)?.0)}else{None};
        let data=self.owned.as_mut().need("pixel compute data missing")?;
        let mut receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,released_bytes:demand.release_bytes};
        match self.phase {
            Phase::ReserveSelection=>{let mut coverage=Vec::new();coverage.try_reserve_exact(count).map_err(|_|compute_error("pixel selection reservation failed"))?;receipt.retained_capacity_bytes=coverage.capacity();data.selection=Some(coverage);self.phase=Phase::Selection;}
            Phase::Selection=>{
                let spans=selection(operation).need("pixel selection disappeared")?;let coverage=data.selection.as_mut().need("pixel selection storage missing")?;
                if self.clip_span.is_none()&&self.selected_span<spans.len(){let bound=2+16*demand.depth.saturating_sub(1);if work_budget<bound{self.work_units=0;return Ok(RetainedCloneStep::Progress(Default::default()))}let(span,work)=spans.get_with_work(self.selected_span);self.work_units=work as usize;self.clip_span=Some(*span.need("pixel selection rank is absent")?);}
                else{let cursor=coverage.len();let(value,limit)=match self.clip_span{Some(span)if cursor<span.start as usize=>(0,span.start as usize),Some(span)=>(span.coverage as u8,span.start as usize+span.length as usize),None=>(0,count)};let end=(cursor+demand.copy_bytes.min(work_budget)).min(limit);coverage.resize(end,value);self.work_units=(end-cursor).max(1);receipt.copied_bytes=end-cursor;if end==limit&&self.clip_span.is_some()&&end>=self.clip_span.unwrap().start as usize+self.clip_span.unwrap().length as usize{self.clip_span=None;self.selected_span+=1;}}
                if coverage.len()==count{self.phase=Self::operation_phase(operation);}
            }
            Phase::ReservePoints=>{
                let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke points disappeared"))};
                if kept_original(operation).is_some_and(|key|snapshot.assets.get(key).is_none()){return Err(compute_error("stroke original is missing"))}
                data.points.try_reserve_exact(value.points.len().min(paint_stroke::RASTER_STROKE_MAXIMUM_POINTS)).map_err(|_|compute_error("stroke points reservation failed"))?;
                receipt.retained_capacity_bytes=data.points.capacity()*size_of::<[f64;2]>();
                let fits=self.visual.as_ref().and_then(|seed|seed.image.as_ref()).zip(data.before.as_ref()).is_some_and(|(image,before)|image.width==before.width&&image.height==before.height&&image.frames.first().is_some_and(|frame|frame.rgba8.len()==before.pixels.len()));
                self.phase=if fits{self.cursor=0;Phase::Seed}else{Phase::Points};
            }
            Phase::Points=>{
                let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke points disappeared"))};
                let limit=value.points.len().min(self.chunk+paint_stroke::RASTER_STROKE_MAXIMUM_POINTS);
                let start=self.chunk+data.points.len();
                let end=(start+(demand.copy_bytes/size_of::<[f64;2]>()).min(work_budget)).min(limit);
                receipt.copied_bytes=0;
                self.work_units=0;for point in &value.points[start..end]{self.work_units+=1;receipt.copied_bytes+=size_of::<[f64;2]>();if *point!=paint_stroke::RasterStrokePoint::on_grid(point.x,point.y).with_pressure(point.pressure){return Err(compute_error("stroke point is not finite").with_retained_progress(receipt));}data.points.push([point.x,point.y]);}
                if self.chunk+data.points.len()==limit{self.phase=Phase::Operation;}
            }
            Phase::Operation=>{
                if let RasterMutation::WritePixelRegion(value)=operation{let image=data.before.as_ref().need("write source missing")?;if u64::from(value.x)+u64::from(value.width)>u64::from(image.width)||u64::from(value.y)+u64::from(value.height)>u64::from(image.height){return Err(compute_error("written region lies outside image"))}self.phase=Phase::ReserveWrite;}
                else if matches!(operation,RasterMutation::EraseSimilar(_))&&(self.flood_complete||flood_seed(operation).is_none()) {
                    self.phase=Phase::ReserveErase;
                }
                else if let (true,RasterMutation::FillRegion(value))=(self.flood_complete,operation) {
                    data.operation=Some(fill_region::fill_operation(&value.target,&value.color));
                    self.phase=Phase::AdmitEdit;
                }
                else if let Some((x,y,_))=flood_seed(operation) {
                        let image=data.before.as_ref().need("flood source missing")?;
                        if x>=image.width || y>=image.height {return Err(compute_error("flood seed lies outside image"));}
                        if work_budget<(shared_allocation_work_demand() as usize) {
                            self.work_units=0;
                            return Ok(RetainedCloneStep::Progress(Default::default()));
                        }
                        let mut actual=None;
                        let turn=admit_shared_allocation(data.before.take().unwrap(),grant,&mut actual);
                        self.work_units=turn.work as usize;
                        match turn.result {
                            Ok((owner,progress)) => {
                                receipt.retained_capacity_bytes=progress.retained_capacity_bytes;
                                debug_assert_eq!(actual,Some(receipt.retained_capacity_bytes));
                                data.flood_source=Some(ArcLease::new(owner));
                                self.phase=Phase::StartFlood;
                            }
                            Err((error,source)) => {
                                data.before=Some(source);
                                return Err(error);
                            }
                        }
                }
                else if kernel_intent(operation).is_some(){self.phase=Phase::AdmitKernel;}
                else if matches!(operation,RasterMutation::ApplyFilter(value) if apply_filter::reads_neighbours(value)){self.phase=Phase::AdmitNeighbourhood;}
                else{let editing=match operation{RasterMutation::PaintStroke(value)=>paint_stroke::operation_with_points(value,std::mem::take(&mut data.points),self.chunk),RasterMutation::ApplyFilter(value)=>apply_filter::operation(value).need("filter operation missing")?,RasterMutation::TransformImage(value)=>{let image=data.before.as_ref().need("transform source missing")?;if value.operation=="crop"&&(u64::from(value.x)+u64::from(value.width)>u64::from(image.width)||u64::from(value.y)+u64::from(value.height)>u64::from(image.height)){return Err(compute_error("crop lies outside image"))}transform_image::operation(value)},RasterMutation::FillSelection(value)=>fill_region::fill_operation(&value.target,&value.color),_=>return Err(compute_error("pixel operation missing"))};data.operation=Some(editing);self.phase=if matches!(operation,RasterMutation::PaintStroke(_)){Phase::ScratchStroke}else{Phase::AdmitEdit};}
            }
            Phase::StartFlood=>{
                let (x,y,tolerance)=flood_seed(operation).need("flood operation missing")?;
                let source=data.flood_source.as_ref().and_then(|lease|lease.0.as_ref()).need("flood source missing")?;
                let flood=PixelFloodSelectionJob::new(source.clone(),x,y,tolerance as u8).map_err(|_|compute_error("flood creation failed"))?;
                receipt.retained_capacity_bytes=flood.storage_capacity_bytes();
                data.flood=Some(flood);
                self.phase=Phase::ReserveFloodQueue;
            }
            Phase::ReserveFloodQueue=>{receipt.retained_capacity_bytes=data.flood.as_mut().need("flood owner missing")?.reserve_queue().map_err(|_|compute_error("flood queue reservation failed"))?;self.phase=Phase::Flood;}
            Phase::Flood=>{let budget=((grant.maximum_copy_bytes.min(32768)-5)/21).min(1024).min(work_budget);let flood=data.flood.as_mut().need("flood owner missing")?;let progress=flood.advance_selected(budget,data.selection.as_deref()).map_err(|_|compute_error("flood computation failed"))?;self.work_units=flood.last_work_units().max(1);receipt.copied_bytes=flood.last_write_bytes();if progress.done{self.phase=Phase::EndFlood;}}
            Phase::EndFlood=>{
                let source=data.flood_source.as_ref().and_then(|lease|lease.0.as_ref()).need("flood source missing")?;
                if std::sync::Arc::strong_count(source)!=2 || std::sync::Arc::weak_count(source)!=0{return Err(compute_error("flood source retained another alias"));}
                let storage=data.flood.take().need("flood owner missing")?.into_storage();
                data.seen=storage.seen;
                data.queue=storage.queue;
                data.retired_selection=data.selection.take();
                data.selection=Some(storage.mask);
                drop(storage.source);
                let source=data.flood_source.take().and_then(|lease|lease.0).expect("funded flood source lease");
                match std::sync::Arc::try_unwrap(source) {
                    Ok(source)=>data.before=Some(source),
                    Err(source)=>{
                        data.flood_source=Some(ArcLease::new(source));
                        return Err(compute_error("flood source retained another alias"));
                    }
                }
                self.flood_complete=true;
                self.phase=Phase::Operation;
            }
            Phase::AdmitEdit=>{let edit=PixelEditJob::admit(&mut data.before,&mut data.operation,&mut data.selection).map_err(|_|compute_error("pixel edit admission failed"))?;receipt.retained_capacity_bytes=edit.output.pixels.capacity();data.edit=Some(edit);self.phase=Phase::Scratch;}
            Phase::Scratch=>{receipt.retained_capacity_bytes=data.edit.as_mut().need("pixel edit owner missing")?.reserve_scratch().map_err(|_|compute_error("pixel scratch reservation failed"))?;self.phase=Phase::Edit;self.cursor=0;}
            Phase::Edit=>{let edit=data.edit.as_mut().need("pixel edit owner missing")?;let progress=edit.advance_controlled(edit_budget.unwrap(),demand.copy_bytes,work_budget.min(65536),&mut should_stop).map_err(|_|compute_error("pixel edit failed"))?;self.work_units=edit.last_work_units();receipt.copied_items=usize::from(self.work_units>0);receipt.copied_bytes=edit.last_write_bytes();self.cursor=progress.completed;if progress.done{self.phase=Phase::EndEdit;}}
            Phase::EndEdit=>{let storage=data.edit.take().need("pixel edit owner missing")?.into_storage();data.before=Some(storage.source);data.after=Some(storage.output);data.selection=storage.selection;data.points=storage.points;data.segments=storage.scratch;self.phase=Self::finished_phase(alpha_locked,&mut self.cursor);}
            Phase::ScratchStroke=>{
                let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke missing"))};
                data.segments.clear();let prior=data.segments.capacity();
                let(sweep,capacity)=StrokeSweep::begin(data.before.as_ref().need("pixel input missing")?,data.operation.as_ref().need("pixel operation missing")?,value.brush.size,0,value.selection.is_some(),&mut data.segments).map_err(|_|compute_error("stroke scratch failed"))?;
                receipt.retained_capacity_bytes=if capacity>prior*size_of::<usize>(){capacity}else{0};
                let windowed=self.seeded||kept_original(operation).is_some()||value.points.len()>paint_stroke::RASTER_STROKE_MAXIMUM_POINTS;
                self.phase=match(&sweep,windowed){(Some(_),true)=>Phase::ReserveWindow,(Some(_),false)=>Phase::Stroke,(None,_)=>Phase::EndStroke};self.sweep=sweep;
            }
            Phase::Stroke=>{
                let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke missing"))};
                let sweep=self.sweep.as_mut().need("stroke sweep missing")?;let editing=data.operation.as_ref().need("pixel operation missing")?;
                let windowed=data.window.is_some();
                let image=if windowed{data.window.as_mut()}else{data.before.as_mut()}.need("pixel input missing")?;
                let done=sweep.advance(image,None,editing,&|index|paint_stroke::selection_coverage(value.selection.as_ref(),index),&mut data.segments,work_budget.min(65536),demand.copy_bytes,&mut should_stop);
                self.work_units=sweep.last_work_units();receipt.copied_items=usize::from(self.work_units>0);receipt.copied_bytes=sweep.last_write_bytes();
                if done{if windowed{self.cursor=0;self.phase=Phase::Merge;}else{self.merged|=sweep.changed();self.phase=Phase::EndStroke;}}
            }
            Phase::ReserveWindow=>{
                if data.window.is_none(){let mut pixels=Vec::new();pixels.try_reserve_exact(window_bytes).map_err(|_|compute_error("stroke window reservation failed"))?;receipt.retained_capacity_bytes=pixels.capacity();data.window=Some(RasterImage{width:0,height:0,pixels});}
                let width=data.before.as_ref().need("pixel input missing")?.width;let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();
                let window=data.window.as_mut().need("stroke window missing")?;window.width=rect.width;window.height=rect.height;window.pixels.clear();
                self.sweep=Some(StrokeSweep::windowed(rect,width));self.phase=Phase::FillWindow;
            }
            Phase::EndStroke=>{
                let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke missing"))};
                data.points=data.operation.take().need("pixel operation missing")?.into_stroke_points().need("stroke missing")?;self.sweep=None;
                let end=value.points.len().min(self.chunk+paint_stroke::RASTER_STROKE_MAXIMUM_POINTS);
                if end<value.points.len(){data.points.clear();self.chunk=end-1;self.phase=Phase::Points;}else{data.after=data.before.take();self.stroke_changed=Some(self.seeded||self.merged);self.phase=Self::finished_phase(alpha_locked,&mut self.cursor);}
            }
            Phase::ReserveWrite=>{let image=data.before.as_ref().need("write source missing")?;let mut pixels=Vec::new();pixels.try_reserve_exact(image.pixels.len()).map_err(|_|compute_error("write output reservation failed"))?;receipt.retained_capacity_bytes=pixels.capacity();data.after=Some(RasterImage{width:image.width,height:image.height,pixels});self.phase=Phase::Write;}
            Phase::ReserveErase=>{let image=data.before.as_ref().need("pixel input missing")?;let mut pixels=Vec::new();pixels.try_reserve_exact(image.pixels.len()).map_err(|_|compute_error("erase output reservation failed"))?;receipt.retained_capacity_bytes=pixels.capacity();data.after=Some(RasterImage{width:image.width,height:image.height,pixels});self.phase=Phase::Erase;}
            Phase::Erase=>return self.advance_erase(operation,demand,grant,work_budget),
            Phase::Write=>{let RasterMutation::WritePixelRegion(value)=operation else{return Err(compute_error("write operation disappeared"))};let before=data.before.as_ref().unwrap();let after=data.after.as_mut().unwrap();let end=after.pixels.len()+demand.copy_bytes.min(work_budget.saturating_mul(4));self.work_units=0;receipt.copied_bytes=0;while after.pixels.len()<end{let index=after.pixels.len()/4;let(x,y)=(index%before.width as usize,index/before.width as usize);let written=if x>=value.x as usize&&x<(value.x+value.width)as usize&&y>=value.y as usize&&y<(value.y+value.height)as usize{let local=(y-value.y as usize)*value.width as usize+x-value.x as usize;if value.runs.is_empty(){Some(local)}else{let mut found=None;while let Some((start,length))=write_pixel_region::pixel_runs(&value.runs[self.run*8..]).next(){let(start,length)=(start as usize,length as usize);if local<start+length{if local>=start{found=Some(self.passed+local-start);}break;}self.passed+=length;self.run+=1;}found}}else{None};let bytes=match written{Some(at)=>&value.samples[at*4..at*4+4],None=>&before.pixels[index*4..index*4+4]};after.pixels.extend_from_slice(bytes);self.work_units+=1;receipt.copied_bytes+=4;}if after.pixels.len()==count*4{self.phase=Self::finished_phase(alpha_locked,&mut self.cursor);}}
            Phase::AdmitKernel=>{let intent=kernel_intent(operation).need("kernel operation missing")?;let image=data.before.as_ref().need("pixel input missing")?;let job=RasterKernelJob::new(&intent,image.width,image.height,image.pixels.clone(),data.selection.clone()).map_err(|_|compute_error("pixel kernel admission failed"))?;self.kernel=Some(job);self.phase=Phase::Kernel;}
            Phase::Kernel=>{let budget=(demand.copy_bytes/4).min(work_budget).max(1);let progress=self.kernel.as_mut().need("pixel kernel missing")?.advance(budget).map_err(|_|compute_error("pixel kernel failed"))?;self.work_units=budget;self.cursor=progress.completed;if progress.done{let pixels=self.kernel.take().need("pixel kernel missing")?.into_pixels().map_err(|_|compute_error("pixel kernel is unfinished"))?;let image=data.before.as_ref().need("pixel input missing")?;data.after=Some(RasterImage{width:image.width,height:image.height,pixels});self.phase=Self::finished_phase(alpha_locked,&mut self.cursor);}}
            Phase::AdmitNeighbourhood=>{let RasterMutation::ApplyFilter(value)=operation else{return Err(compute_error("filter operation missing"))};let image=data.before.as_ref().need("pixel input missing")?;let job=apply_filter::NeighbourhoodJob::new(value,image.clone(),data.selection.clone()).map_err(|_|compute_error("neighbourhood filter admission failed"))?;self.neighbourhood=Some(job);self.phase=Phase::Neighbourhood;}
            Phase::Neighbourhood=>{let budget=(demand.copy_bytes/4).min(work_budget).max(1);let progress=self.neighbourhood.as_mut().need("neighbourhood filter missing")?.advance(budget).map_err(|_|compute_error("neighbourhood filter failed"))?;self.work_units=budget;self.cursor=progress.completed;if progress.done{data.after=Some(self.neighbourhood.take().need("neighbourhood filter missing")?.finish().map_err(|_|compute_error("neighbourhood filter is unfinished"))?);self.phase=Self::finished_phase(alpha_locked,&mut self.cursor);}}
            Phase::Done=>return Ok(RetainedCloneStep::Complete(Default::default())),
            Phase::Begin|Phase::Source|Phase::Seed|Phase::FillWindow|Phase::Merge|Phase::LockAlpha=>unreachable!(),
        }
        if !receipt.fits(grant){return Err(compute_error("pixel computation exceeded its granted physical resources").with_retained_progress(receipt))}
        Ok(if self.phase==Phase::Done{RetainedCloneStep::Complete(receipt)}else{RetainedCloneStep::Progress(receipt)})
    }

    /// 🪟️ The scratch a chunk or a continued preview paints apart from the image: the whole image for a stroke of several
    /// chunks, whose rectangles differ, otherwise exactly the one rectangle.
    fn window_bytes(&self,operation:&RasterMutation)->Result<usize,ValueError>{
        let RasterMutation::PaintStroke(value)=operation else{return Err(compute_error("stroke missing"))};
        if value.points.len()>paint_stroke::RASTER_STROKE_MAXIMUM_POINTS{return Ok(self.count()?*4);}
        let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();Ok(rect.width as usize*rect.height as usize*4)
    }

    /// 🎨️ The pixel rows a stroke copies around its sweep: the previous preview onto the image, the unpainted pixels into
    /// the scratch, and the scratch back onto the image keeping the stronger painting of every pixel.
    fn advance_pixels(&mut self,snapshot:&RasterSnapshot,operation:&RasterMutation,demand:semio_framework_value::RetirementDemand,grant:RetainedCloneGrant,work_budget:usize)->Result<RetainedCloneStep,ValueError>{
        if !matches!(operation,RasterMutation::PaintStroke(_)){return Err(compute_error("stroke missing"))}
        let descriptor=self.source.as_ref().need("pixel compute source is absent")?.descriptor()?;
        let(mask,width)=(descriptor.mask,descriptor.width as usize);
        let kept=kept_original(operation);
        let base=kept.or(descriptor.image_key.as_deref()).map(|key|snapshot.assets.get(key).and_then(|child|child.local_owner::<SemioImageSnapshot>()).need("stroke base missing")).transpose()?;
        let base=match base.as_ref(){
            Some(image) if kept.is_some()&&(image.width!=descriptor.width||image.height!=descriptor.height)=>{if image.width!=1||image.height!=1{return Err(compute_error("stroke original has another extent"))}None},
            Some(image)=>Some(image.frames.first().map(|frame|frame.rgba8.as_slice()).need("stroke base missing")?),
            None=>None,
        };
        let budget=(demand.copy_bytes/4).min(work_budget);let start=self.cursor;
        let phase=self.phase;
        let done=match phase{
            Phase::Seed=>{
                let count=self.count()?;let end=(start+budget).min(count);
                let frame=self.visual.as_ref().and_then(|seed|seed.image.as_ref()).and_then(|image|image.frames.first()).map(|frame|frame.rgba8.as_slice()).need("stroke preview seed missing")?;
                let before=self.owned.as_mut().and_then(|data|data.before.as_mut()).need("pixel input missing")?;
                for index in start..end{before.pixels[index*4..index*4+4].copy_from_slice(&unpainted(Some(frame),mask,index));}
                self.cursor=end;if end==count{self.seeded=true;self.phase=Phase::Points;}
                end-start
            }
            Phase::FillWindow=>{
                let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();
                let window=self.owned.as_mut().and_then(|data|data.window.as_mut()).need("stroke window missing")?;
                let count=rect.width as usize*rect.height as usize;let filled=window.pixels.len()/4;let end=(filled+budget).min(count);
                for local in filled..end{let index=(rect.y as usize+local/rect.width as usize)*width+rect.x as usize+local%rect.width as usize;window.pixels.extend_from_slice(&unpainted(base,mask,index));}
                if end==count{self.phase=Phase::Stroke;}
                end-filled
            }
            _=>{
                let rect=self.sweep.as_ref().need("stroke sweep missing")?.rect();
                let data=self.owned.as_mut().need("pixel compute data missing")?;
                let window=data.window.as_ref().need("stroke window missing")?;let before=data.before.as_mut().need("pixel input missing")?;
                let count=rect.width as usize*rect.height as usize;let end=(start+budget).min(count);
                for local in start..end{
                    let index=(rect.y as usize+local/rect.width as usize)*width+rect.x as usize+local%rect.width as usize;
                    self.merged|=paint_stroke::keep_strongest(unpainted(base,mask,index),&mut before.pixels[index*4..index*4+4],&window.pixels[local*4..local*4+4]);
                }
                self.cursor=end;if end==count{self.phase=Phase::EndStroke;}
                end-start
            }
        };
        self.work_units=done.max(1);
        let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:done*4,..Default::default()};
        if !receipt.fits(grant){return Err(compute_error("pixel computation exceeded its granted physical resources").with_retained_progress(receipt))}
        Ok(RetainedCloneStep::Progress(receipt))
    }

    pub fn take(&mut self)->Option<(Option<RasterImage>,RasterImage)>{if self.closing||self.phase!=Phase::Done{return None}let data=self.owned.as_mut()?;let after=data.after.take()?;Some((data.before.take(),after))}

    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(child) = self.source.as_ref() {
            return if child.terminal_is_empty() { Ok(1) } else { child.close_work_demand(body) };
        }
        raster_owned_close_work(self.retirement.as_deref(), !self.terminal_is_empty(), body)
    }

    pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{if let Some(source)=self.source.as_ref(){if source.terminal_is_empty(){return Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()});}return source.close_demands(body)}if let Some(active)=self.retirement.as_ref(){return store::os_store::snapshot_read::artifact_retirement_box_demands(active,body)}if self.owned.is_some(){return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.owned)}Ok(Default::default())}

    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        self.closing = true;
        self.kernel = None;
        self.neighbourhood = None;
        let grant = effect.grant();
        match effect.remaining_work_units() {
            Ok(0) => return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 },
            Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 },
            Ok(_) => {}
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 };
        }
        if let Some(source) = self.source.as_mut() {
            if !source.terminal_is_empty() {
                return source.close_step(effect);
            }
            let boundary = effect.performed_work();
            let result = raster_close_unit(effect).map(|()| {
                self.source.take();
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })
            });
            return RetainedWorkOutcome { result, work: effect.performed_work() - boundary };
        }
        raster_retire_owned(&mut self.owned, &mut self.retirement, effect)
    }
    pub fn terminal_is_empty(&self)->bool{self.closing&&self.source.is_none()&&self.owned.is_none()&&self.retirement.is_none()}
}

impl Drop for RasterPixelComputeWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"pixel computation must hand off or retire every owner before Drop");}}
