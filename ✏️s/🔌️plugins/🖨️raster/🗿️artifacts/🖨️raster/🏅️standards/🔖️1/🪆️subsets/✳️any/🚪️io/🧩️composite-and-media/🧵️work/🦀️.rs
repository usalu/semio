//! 🧩️ One original composite source funds preparation, pixel work, raw handoff and private retirement.
use super::*;
use semio_framework_pixels::compositing::layers::{RasterStackResult,RasterStackRetirement};
use semio_framework_value::{ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll,retained_clone::RetainedCloneClose};
use std::mem::ManuallyDrop;

/// ⏱️ Most compositing units one turn requests; the turn grant and fuel bound it further.
const COMPOSITE_TURN_UNITS:usize=1<<14;

/// 🧩️ Job, private retirement and output are separate roots, so each close admission fits one bounded copy grant.
pub struct RasterCompositeWork{document:usize,preparing:ManuallyDrop<Option<RasterStackPreparationWork>>,job:ManuallyDrop<Option<RasterStackJob>>,retired:ManuallyDrop<Option<RasterStackRetirement>>,output:ManuallyDrop<Option<RasterStackResult>>,phase:u8,retirement:RetainedCloneClose,banded:bool,grid:Option<[f64;2]>,parent:[f64;6],frame:Option<([f64;2],[u32;2])>,closing:bool,failed:bool,styles:BTreeMap<String,semio_s_artifact_raster_raster_model::LayerStyle>,styling:ManuallyDrop<Option<StyledStackJob>>}
fn refusal(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn progress_only(poll: OriginalRetirementPoll) -> RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure> {
    match poll {
        RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work },
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(Default::default())),work },
    }
}
impl RasterCompositeWork{
    pub fn new(document:&RasterSnapshot)->Result<Self,ValueError>{Ok(Self::from_layers(document,&document.layers,false)?.framed(&document.canvas))}
    /// 🖼️ Composites the canvas rectangle instead of the union of layer bounds; see [`RasterStackJob::frame`].
    pub fn framed(mut self,canvas:&semio_s_artifact_raster_raster_model::RasterCanvas)->Self{self.frame=Some(([canvas.x,canvas.y],[canvas.width,canvas.height]));self}
    pub fn from_layers(document:&RasterSnapshot,layers:&[RasterLayerNode],editable:bool)->Result<Self,ValueError>{let preparing=if editable{RasterStackPreparationWork::for_edit(document,layers)}else{RasterStackPreparationWork::from_layers(document,layers)}?;Ok(Self{document:document as*const _ as usize,preparing:ManuallyDrop::new(Some(preparing)),job:ManuallyDrop::new(None),retired:ManuallyDrop::new(None),output:ManuallyDrop::new(None),phase:0,retirement:Default::default(),banded:false,grid:None,parent:[1.0,0.0,0.0,1.0,0.0,0.0],frame:None,closing:false,failed:false,styles:layer_styles(layers),styling:ManuallyDrop::new(None)})}
    /// ✂️ Composites `layers` without the named subtrees, locks already judged by the caller.
    pub fn without(document:&RasterSnapshot,layers:&[RasterLayerNode],skip:&[String])->Result<Self,ValueError>{let mut work=Self::from_layers(document,layers,false)?;if let Some(preparing)=work.preparing.as_mut(){preparing.skip(skip);}Ok(work)}
    /// 🎞️ Composites one tile row at a time: the owner stays on the job, publishing [`RasterCompositeWork::band`] until it is closed, and never yields a whole result.
    pub fn banded(mut self)->Self{self.banded=true;self}
    /// 🧭️ Composites under the placement of the groups holding the layers; see [`RasterStackJob::under`].
    pub fn under(mut self,parent:[f64;6])->Self{self.parent=parent;self}
    /// 📐️ Samples on the pixel grid through `corner`; see [`RasterStackJob::anchor`].
    pub fn anchored(mut self,corner:Option<[f64;2]>)->Self{self.grid=corner;self}
    fn job(&self)->Option<&RasterStackJob>{self.job.as_ref().filter(|_|!self.closing&&!self.failed&&self.phase==3)}
    /// 🎞️ Canvas width and height, first row of the finished band and its packed RGBA rows.
    pub fn band(&self)->Option<(u32,u32,u32,&[u8])>{self.job()?.band()}
    /// 🎞️ Releases the finished band so compositing continues.
    pub fn next_band(&mut self){if let Some(job)=self.job.as_mut(){job.next_band();}}
    /// 🫥️ Whether the planned stack holds no visible pixel layer; false until planning finished.
    pub fn is_empty_stack(&self)->bool{self.job().is_some_and(RasterStackJob::is_empty_stack)}
    pub fn output_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==6&&self.output.is_some()}
    /// 🖼️ Borrows the completed RGBA frame while this work retains its original output owner.
    pub fn framed_pixels(&self) -> Option<(u32, u32, &[u8])> {
        if !self.output_ready() { return None; }
        let image = &self.output.as_ref()?.image;
        Some((image.width, image.height, &image.pixels))
    }
    pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failed||!(1..=32768).contains(&body){return Err(refusal("raster.composite-work-inactive"))}match self.phase{0=>if self.preparing.as_ref().unwrap().output_ready(){Ok(RetirementDemand{depth:1,..Default::default()})}else{self.preparing.as_ref().unwrap().demands(body)},2=>self.preparing.as_ref().unwrap().close_demands(body),3=>Ok(self.job.as_ref().unwrap().next_work_demand()),5=>self.retired.as_ref().unwrap().owner.selected_demand(body),_=>Ok(RetirementDemand{depth:1,..Default::default()})}}
    pub fn advance(&mut self,document:&RasterSnapshot,body:usize,effect:&mut RetainedAllocationEffect<'_>)
        -> RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>
    {
        let idle = || RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(Default::default())),work:0 };
        let fail = |error:ValueError| RetainedWorkOutcome { result:Err(error.into()),work:0 };
        let grant = effect.grant();
        let demand = match self.demands(body) { Ok(demand)=>demand,Err(error)=>return fail(error) };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand) { return idle(); }
        if self.document != document as *const _ as usize {
            self.failed = true;
            return fail(refusal("raster.composite-source-revision-changed"));
        }
        let turn = match self.phase {
            0 if !self.preparing.as_ref().unwrap().output_ready() => {
                let turn = self.preparing.as_mut().unwrap().advance(document,body,effect);
                RetainedWorkOutcome { result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into), work:turn.work }
            }
            2 if !self.preparing.as_ref().unwrap().terminal_is_empty() => {
                progress_only(self.preparing.as_mut().unwrap().close_step(body,effect))
            }
            3 => {
                let turn = advance_stack_turn(self.job.as_mut().unwrap(),COMPOSITE_TURN_UNITS,effect);
                let banded = self.banded;
                RetainedWorkOutcome { result:turn.result.map(|(state,progress)|{
                    if state.done && !banded { self.phase=4; }
                    RetainedCloneStep::Progress(progress)
                }).map_err(Into::into),work:turn.work }
            }
            5 if !self.retired.as_ref().unwrap().terminal_is_empty() => {
                progress_only(self.retired.as_mut().unwrap().close_step(body,effect))
            }
            8 => {
                let remaining=match effect.remaining_work_units(){Ok(remaining)=>remaining,Err(error)=>return fail(error)};
                let budget=usize::try_from(remaining).unwrap_or(usize::MAX).min(COMPOSITE_TURN_UNITS);
                if budget==0 { return idle(); }
                match effect.performed(budget as u64){Ok(true)=>{},Ok(false)=>return fail(refusal("raster.composite-work-grant")),Err(error)=>return fail(error)}
                let Some(styling)=self.styling.as_mut() else { return fail(refusal("raster.composite-work-phase")) };
                let styled=styling.advance(budget).and_then(|progress|if progress.done{styling.take_input().map(Some)}else{Ok(None)});
                match styled {
                    Ok(None)=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:budget as u128},
                    Ok(Some(input))=>{self.start(input);self.phase=3;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:budget as u128}}
                    Err(_)=>RetainedWorkOutcome{result:Err(refusal("raster.style.render-failed").into()),work:budget as u128},
                }
            }
            6 => RetainedWorkOutcome { result:Ok(RetainedCloneStep::Complete(Default::default())),work:0 },
            phase => {
                match effect.remaining_work_units() {
                    Ok(0) => return idle(),
                    Ok(_) => {}
                    Err(error) => return fail(error),
                }
                match effect.performed(1) {
                    Ok(true) => {}
                    Ok(false) => return fail(refusal("raster.composite-work-grant")),
                    Err(error) => return fail(error),
                }
                let header = RetainedCloneProgress { copied_items:1,..Default::default() };
                let result = match phase {
                    0 => { self.phase=1; Ok(RetainedCloneStep::Progress(header)) }
                    1 => {
                        let turn = self.preparing.as_mut().unwrap().take_input(grant);
                        turn.result.map(|output| {
                            if let Some((input,progress))=output {
                                if self.styles.is_empty() { self.start(input); } else {
                                    let anchor=self.frame.map(|(origin,_)|origin).or(self.grid);
                                    *self.styling=Some(StyledStackJob::new(input,std::mem::take(&mut self.styles),anchor));
                                }
                                self.preparing.as_mut().unwrap().cancel();
                                self.phase=2;
                                RetainedCloneStep::Progress(progress)
                            } else { RetainedCloneStep::Progress(Default::default()) }
                        })
                    }
                    2 => { self.preparing.take(); self.phase=if self.styling.is_some(){8}else{3}; Ok(RetainedCloneStep::Progress(header)) }
                    4 => {
                        let (retired,output)=self.job.take().unwrap().into_retirement();
                        *self.retired=Some(retired);
                        *self.output=output;
                        if self.output.is_some() { self.phase=5; Ok(RetainedCloneStep::Progress(header)) }
                        else { Err(refusal("raster.composite-output-unavailable")) }
                    }
                    5 => { self.retired.take(); self.phase=6; Ok(RetainedCloneStep::Complete(header)) }
                    _ => Err(refusal("raster.composite-work-phase")),
                };
                RetainedWorkOutcome { result:result.map_err(Into::into),work:1 }
            }
        };
        if turn.result.is_err() { self.failed=true; }
        turn
    }
    /// 🚦️ Starts compositing the prepared, already styled stack.
    fn start(&mut self,input:RasterStackInput){
        let mut job=RasterStackJob::new(input);
        job.under(self.parent);
        if self.banded { job.banded(); }
        if let Some(grid)=self.grid { job.anchor(grid); }
        if let Some((origin,size))=self.frame { job.frame(origin,size); }
        *self.job=Some(job);
    }
    pub fn take_result(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(RasterStackResult,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Err(refusal("raster.composite-output-unavailable")),work:0}}if grant.maximum_items==0||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}let result=self.output.take().unwrap();self.phase=7;RetainedWorkOutcome{result:Ok(Some((result,RetainedCloneProgress{copied_items:1,..Default::default()}))),work:1}}
    pub fn cancel(&mut self){self.closing=true;self.styles.clear();if let Some(preparing)=self.preparing.as_mut(){preparing.cancel();}}
    pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(preparing)=self.preparing.as_ref(){return preparing.close_demands(body)}
        if !self.retirement.is_empty()||self.job.is_some(){return self.retirement.next_owner_demands::<RasterStackJob>(self.job.is_some(),&None,body)}
        if self.styling.is_some(){return self.retirement.next_owner_demands::<StyledStackJob>(true,&None,body)}
        if let Some(retired)=self.retired.as_ref(){return if retired.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{retired.owner.selected_demand(body)}}
        self.retirement.next_owner_demands::<RasterStackResult>(self.output.is_some(),&None,body)
    }
    pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
        let complete = |step| RetainedWorkPoll::Complete(RetainedWorkOutcome { result:step,work:0 });
        if !self.closing { return complete(Err(refusal("raster.composite-close-intent").into())); }
        if let Some(preparing) = self.preparing.as_mut() {
            if !preparing.terminal_is_empty() { return preparing.close_step(body,effect); }
        } else {
            if !self.retirement.is_empty() { return self.retirement.step_granted(body,effect); }
            if self.job.is_none() && self.styling.is_none() {
                if let Some(retired) = self.retired.as_mut() {
                    if !retired.terminal_is_empty() { return retired.close_step(body,effect); }
                }
            }
        }
        if self.preparing.is_some() || (self.job.is_none() && self.styling.is_none() && self.retired.is_some()) {
            return match effect.performed(1) {
                Ok(true) => {
                    if self.preparing.take().is_none() { self.retired.take(); }
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:1,..Default::default() })),work:1 })
                }
                Ok(false) => complete(Ok(RetainedCloneStep::Progress(Default::default()))),
                Err(error) => complete(Err(error.into())),
            };
        }
        let turn=if self.job.is_some(){self.retirement.begin_granted(&mut self.job,effect)}else if self.styling.is_some(){self.retirement.begin_granted(&mut self.styling,effect)}else{self.retirement.begin_granted(&mut self.output,effect)};
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            work:turn.work,
        })
    }
    pub fn terminal_is_empty(&self)->bool{self.preparing.is_none()&&self.job.is_none()&&self.styling.is_none()&&self.retired.is_none()&&self.output.is_none()&&self.retirement.is_empty()}
}
impl Drop for RasterCompositeWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"composite work retains original private roots until funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.preparing);ManuallyDrop::drop(&mut self.job);ManuallyDrop::drop(&mut self.styling);ManuallyDrop::drop(&mut self.retired);ManuallyDrop::drop(&mut self.output)}}}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
