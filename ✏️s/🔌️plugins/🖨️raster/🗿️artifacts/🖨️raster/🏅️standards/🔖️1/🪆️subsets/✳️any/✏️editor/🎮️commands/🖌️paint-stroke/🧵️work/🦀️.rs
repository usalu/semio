//! 🧵️ A stroke owns typed samples, semantic preview and exact Window publication through original bounded turns.
use super::*;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll};
use semio_framework_value::{RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_job::{StepContext,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionFailure,admit_original_construction_settled,original_construction_settled_quote,OriginalTurnFailure,InteractiveJobCloseStep,receive_original_retained_work};
use semio_s_artifact_raster_raster_host::{RasterOneItemApply,RasterPreviewSeed};
use semio_s_artifact_raster_raster_host_pixel_pipeline::RasterPixelSourceWork;
use semio_framework_value::retirement::{allocation_return::shared_allocation_work_demand,arc_custody::{ArcLease,admit_shared_allocation,shared_allocation_value_demand}};
use std::mem::ManuallyDrop;
use super::transient::{RasterStrokePage,RASTER_STROKE_PAGE_POINTS};

#[path="📍️samples/🦀️.rs"]mod samples;
use samples::StrokeColumns;

#[derive(semio_framework_value::RetireOwned)]
struct StrokeGarbage{construction_failure:Option<OriginalConstructionFailure>,request:Option<PaintStroke>,samples:Vec<RasterStrokePoint>,operation:Option<RasterMutation>,actor:Option<protocol::ActorId>,transaction:Option<protocol::TransactionRef>,tool:Option<String>,preview_candidate:Option<RasterSnapshot>,preview_inverse:Option<Vec<RasterMutation>>,preview:Option<ArcLease<RasterSnapshot>>,window:Option<transient::RasterCompositeWindowTransientMutation>,addressed:Option<semio_plugin::WindowTransientMutation>,rows:Vec<RasterMutation>,windows:Vec<semio_plugin::WindowTransientMutation>,tail:Vec<RasterStrokePoint>,part_points:Vec<RasterStrokePoint>,spent:Vec<RasterStrokePoint>,page:Option<ArcLease<Vec<RasterStrokePoint>>>,pages:Vec<RasterStrokePage>}

#[derive(Default)]
pub struct PaintStrokeWork{
    construction:OriginalConstructionAdmission,request:Option<PaintStroke>,columns:StrokeColumns,operation:ManuallyDrop<Option<RasterMutation>>,source:Option<RasterPixelSourceWork>,preview_apply:Option<RasterOneItemApply>,preview_candidate:ManuallyDrop<Option<RasterSnapshot>>,preview_inverse:ManuallyDrop<Option<Vec<RasterMutation>>>,preview:ManuallyDrop<Option<ArcLease<RasterSnapshot>>>,preview_revision:[u8;32],actor:Option<protocol::ActorId>,transaction:Option<protocol::TransactionRef>,tool:Option<String>,clock:Option<protocol::HybridLogicalTimestamp>,window:ManuallyDrop<Option<transient::RasterCompositeWindowTransientMutation>>,addressed:ManuallyDrop<Option<semio_plugin::WindowTransientMutation>>,rows:Vec<RasterMutation>,windows:Vec<semio_plugin::WindowTransientMutation>,phase:Option<GesturePhase>,stage:u8,old_cursor:usize,append_cursor:usize,full:bool,fresh_from:usize,refused:bool,tail_cursor:usize,tail:Vec<RasterStrokePoint>,part:usize,part_points:Vec<RasterStrokePoint>,spent:Vec<RasterStrokePoint>,page:ManuallyDrop<Option<ArcLease<Vec<RasterStrokePoint>>>>,pages:Vec<RasterStrokePage>,continuing:bool,preserve:bool,keep_open:bool,has_doc:bool,want_window:bool,refresh:bool,snapshot_binding:usize,config_binding:usize,window_binding:usize,closing:bool,garbage:ManuallyDrop<Option<StrokeGarbage>>,retirement:ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn preview_publication_demand()->Result<OriginalConstructionDemand,ValueError>{
    let demand=shared_allocation_value_demand::<RasterSnapshot>()?;
    Ok(OriginalConstructionDemand{items:1,copy_bytes:demand.copy_bytes,capacity_bytes:demand.capacity_bytes,release_bytes:0,depth:demand.depth})
}
fn page_publication_demand()->Result<OriginalConstructionDemand,ValueError>{
    let demand=shared_allocation_value_demand::<Vec<RasterStrokePoint>>()?;
    Ok(OriginalConstructionDemand{items:1,copy_bytes:demand.copy_bytes,capacity_bytes:demand.capacity_bytes,release_bytes:0,depth:demand.depth})
}
fn point_bytes(count:usize,depth:usize)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Vec<RasterStrokePoint>>(),capacity_bytes:count*size_of::<RasterStrokePoint>(),depth,..Default::default()}}
fn fixed(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn posted(cx:&mut StepContext<'_>,progress:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{receive_original_retained_work(cx,RetainedWorkOutcome::<RetainedCloneStep>{result:Ok(RetainedCloneStep::Progress(progress)),work:1})?;Ok(())}

impl PaintStrokeWork{
    fn captured<'a,A:RasterWorkApp>(input:&'a ArtifactCommandInputs<'_,A>)->Option<&'a semio_plugin::WindowTransientSnapshot>{input.context.and_then(|context|context.window_transient.as_ref()).filter(|snapshot|snapshot.window_kind_id()==<transient::RasterCompositeWindowTransientOwner as semio_plugin::WindowTransientOwner>::WINDOW_KIND_ID)}
    fn current<'a,A:RasterWorkApp>(input:&'a ArtifactCommandInputs<'_,A>)->Option<&'a RasterCompositeWindowTransient>{Self::captured(input).and_then(|snapshot|snapshot.get::<transient::RasterCompositeWindowTransientOwner>())}
    fn request(&self)->Result<&PaintStroke,ValueError>{self.request.as_ref().ok_or_else(||invalid("original paint command is absent"))}
    fn leaf(&self)->Result<&PaintStrokeLeaf,ValueError>{match self.operation.as_ref(){Some(RasterMutation::PaintStroke(leaf))=>Ok(leaf),_=>Err(invalid("typed paint stroke is absent"))}}
    fn leaf_mut(&mut self)->Result<&mut PaintStrokeLeaf,ValueError>{match self.operation.as_mut(){Some(RasterMutation::PaintStroke(leaf))=>Ok(leaf),_=>Err(invalid("typed paint stroke is absent"))}}
    fn bind<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>)->Result<(),ValueError>{let snapshot=input.snapshot as*const RasterSnapshot as usize;let config=input.config as*const RasterConfig as usize;let window=Self::current(input).map_or(1,|window|window as*const _ as usize);if self.snapshot_binding!=0&&(self.snapshot_binding!=snapshot||self.config_binding!=config||self.window_binding!=window){return Err(invalid("paint stroke original sources changed"));}if self.snapshot_binding==0{self.snapshot_binding=snapshot;self.config_binding=config;self.window_binding=window;}Ok(())}
    fn dispatch<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>)->Result<(),ValueError>{
        let payload=self.request.as_ref().ok_or_else(||invalid("original paint command is absent"))?;let refresh=payload.phase.as_deref()==Some("refresh");let phase=if refresh{GesturePhase::Stream}else{GesturePhase::parse(payload.phase.as_deref(),payload.reason.as_deref()).ok_or_else(||invalid("raster.stroke.phase-invalid"))?};
        let window=Self::current(input);let open=window.and_then(|window|window.stroke.as_deref());let gesture=payload.press.as_deref().filter(|gesture|!gesture.is_empty());
        if let Some(state)=open{if state.gesture.len()>4096||state.authoring_seed.len()>4096||state.transaction.id.len()>64||state.transaction.tool!=RASTER_PAINT_TOOL_ID||state.states.len()>2||state.states.iter().any(|state|state.len()>64)||state.stroke.layer_id.len()>4096||(!state.refused&&state.stroke.points.is_empty()&&state.pages.is_empty())||state.stroke.points.len()>RASTER_STROKE_MAXIMUM_POINTS||state.pages.len()>RASTER_STROKE_MAXIMUM_LEAF_POINTS/RASTER_STROKE_PAGE_POINTS||state.stroke.brush.color.len()!=4{return Err(invalid("retained stroke metadata exceeds its typed bounds"));}}
        if !refresh&&matches!(phase,GesturePhase::Stream|GesturePhase::Commit)&&gesture.is_none(){return Err(invalid("raster.stroke.gesture-required"));}
        if refresh&&open.is_none(){self.stage=20;return Ok(());}
        if !matches!(phase,GesturePhase::Once)&&Self::captured(input).is_none(){if matches!(phase,GesturePhase::Abort(_)){self.stage=20;return Ok(());}return Err(invalid("raster.stroke.window-required"));}
        if !refresh&&gesture.is_some()&&window.and_then(|window|window.closed.as_deref())==gesture{self.stage=20;return Ok(());}
        self.phase=Some(phase);self.refresh=refresh;self.continuing=open.is_some_and(|state|refresh||phase!=GesturePhase::Once&&Some(state.gesture.as_str())==gesture);self.preserve=matches!(phase,GesturePhase::Abort(_))&&open.is_some_and(|state|gesture.is_some_and(|gesture|gesture!=state.gesture));
        self.keep_open=matches!(phase,GesturePhase::Stream)||self.preserve;self.want_window=Self::captured(input).is_some()&&(phase!=GesturePhase::Once||open.is_some()||gesture.is_some());
        if open.is_some_and(|state|state.refused)&&self.continuing&&!matches!(phase,GesturePhase::Abort(_)){if refresh{self.stage=20;return Ok(());}return Err(invalid("raster.paint.stroke-too-long"));}
        if matches!(phase,GesturePhase::Abort(_))&&!self.preserve{self.keep_open=false;self.stage=14;return Ok(());}
        if self.preserve{self.continuing=true;self.stage=5;return Ok(());}
        if !self.continuing&&self.columns.points.is_empty(){if phase==GesturePhase::Once{return Err(invalid("raster.paint.points-invalid"));}self.keep_open=false;self.stage=if open.is_some()||phase==GesturePhase::Commit{14}else{20};return Ok(());}
        self.stage=4;Ok(())
    }
    fn metadata<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>)->Result<RetainedCloneProgress,ValueError>{
        let payload=self.request()?;let old=Self::current(input).and_then(|window|window.stroke.as_deref());
        let leaf=if self.continuing{let old=&old.ok_or_else(||invalid("open stroke source disappeared"))?.stroke;PaintStrokeLeaf{layer_id:old.layer_id.clone(),target:old.target.clone(),tool:old.tool.clone(),brush:old.brush.clone(),points:Vec::new(),selection:old.selection.clone(),split:None}}else{
            if !matches!(payload.tool.as_str(),"brush"|"eraser"|"pencil"){return Err(invalid("raster.paint.tool-invalid"));}let config=input.config;let color=if config.paint_target=="mask"{let grey=f64::from(config.mask_value.min(255))/255.0;vec![grey,grey,grey,1.0]}else{hex_color(&config.brush_color).ok_or_else(||invalid("raster.brush.color-invalid"))?};let unit=|value:f64|if value.is_finite(){value.clamp(0.0,1.0)}else{1.0};let clip=selection(config,&payload.layer_id).map_err(|_|invalid("raster paint selection is invalid"))?;
            PaintStrokeLeaf{layer_id:payload.layer_id.clone(),target:config.paint_target.clone(),tool:leaf_tool(&payload.tool),brush:RasterBrush{size:config.brush_size.clamp(0.1,4096.0),hardness:stroke_hardness(&payload.tool,config),opacity:unit(config.brush_opacity),color,pressure_size:config.paint_tools.pressure_size,pressure_opacity:config.paint_tools.pressure_opacity},points:Vec::new(),selection:clip,split:None}
        };
        let capacity=leaf.layer_id.capacity()+leaf.target.capacity()+leaf.tool.capacity()+leaf.brush.color.capacity()*size_of::<f64>();let copied=size_of::<PaintStrokeLeaf>()+leaf.layer_id.len()+leaf.target.len()+leaf.tool.len()+leaf.brush.color.len()*size_of::<f64>();*self.operation=Some(RasterMutation::PaintStroke(leaf));
        if !self.continuing{let points=self.columns.take_points();self.leaf_mut()?.points=points;self.stage=if self.keep_open{23}else{9};}else if self.preserve{self.stage=23;}else{
            let old=old.ok_or_else(||invalid("open stroke source disappeared"))?;let mut last=old.last_point();let mut count=old.point_count();
            for point in &self.columns.points{if last!=Some(*point){count+=1;last=Some(*point);}}
            let previewed=old.preview.as_ref().is_some_and(|preview|preview.base_revision==self.preview_revision);
            self.full=!(self.keep_open&&previewed&&!self.refresh);
            if count>RASTER_STROKE_MAXIMUM_LEAF_POINTS{if !self.keep_open{return Err(invalid("raster.paint.stroke-too-long"));}self.refused=true;self.stage=9;}else{self.stage=6;}
        }
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:capacity,..Default::default()})
    }
    fn reserved_points<A:RasterWorkApp>(&self,input:&ArtifactCommandInputs<'_,A>)->Result<usize,ValueError>{
        let old=Self::current(input).and_then(|window|window.stroke.as_deref()).ok_or_else(||invalid("open stroke source disappeared"))?;
        Ok(self.columns.points.len()+if self.full{old.point_count()}else{1})
    }
    fn copy_old<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>,maximum:usize,grant:RetainedCloneGrant,stop:&mut dyn FnMut()->bool)->RetainedWorkOutcome{
        let mut p=RetainedCloneProgress::default();let mut work=0;let result=(||{let old=Self::current(input).and_then(|window|window.stroke.as_deref()).ok_or_else(||invalid("open stroke source disappeared"))?;let full=self.full;let end=if full{old.point_count()}else{1};let last=old.last_point();let limit=maximum.min(grant.maximum_copy_bytes/size_of::<RasterStrokePoint>());let mut start=0;
            let only=last.as_ref().map(std::slice::from_ref).filter(|_|!full);
            let runs=old.pages.iter().map(RasterStrokePage::samples).chain(std::iter::once(old.stroke.points.as_slice())).take(if full{usize::MAX}else{0});
            for run in only.into_iter().chain(runs){let next=start+run.len();while self.old_cursor<next&&work<limit as u128&&stop(){let point=run[self.old_cursor-start];self.old_cursor+=1;work+=1;p.copied_items=1;p.copied_bytes+=size_of::<RasterStrokePoint>();if !point.x.is_finite()||!point.y.is_finite(){return Err(invalid("retained stroke has nonfinite points").with_retained_progress(p));}self.leaf_mut()?.points.push(point);}if self.old_cursor<next{break;}start=next;}if self.old_cursor==end{self.fresh_from=end;self.stage=8;}Ok(RetainedCloneStep::Progress(p))})();RetainedWorkOutcome{result,work}
    }
    fn append(&mut self,maximum:usize,grant:RetainedCloneGrant,stop:&mut dyn FnMut()->bool)->RetainedWorkOutcome{
        let mut p=RetainedCloneProgress::default();let mut work=0;let result=(||{let limit=maximum.min(grant.maximum_copy_bytes/size_of::<RasterStrokePoint>());while self.append_cursor<self.columns.points.len()&&work<limit as u128&&stop(){let point=self.columns.points[self.append_cursor];self.append_cursor+=1;work+=1;p.copied_items=1;p.copied_bytes+=size_of::<RasterStrokePoint>();let points=&mut self.leaf_mut()?.points;if points.last()!=Some(&point){points.push(point);}}if self.append_cursor==self.columns.points.len(){self.stage=if self.keep_open{23}else{9};}Ok(RetainedCloneStep::Progress(p))})();RetainedWorkOutcome{result,work}
    }
    fn tail_points<A:RasterWorkApp>(&self,input:&ArtifactCommandInputs<'_,A>)->Result<usize,ValueError>{
        let old=if self.continuing{Self::current(input).and_then(|window|window.stroke.as_deref()).map_or(0,|state|state.stroke.points.len())}else{0};
        Ok(old+if self.preserve{0}else{self.leaf()?.points.len()-self.fresh_from})
    }
    fn copy_tail<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>,maximum:usize,grant:RetainedCloneGrant,stop:&mut dyn FnMut()->bool)->RetainedWorkOutcome{
        let mut p=RetainedCloneProgress::default();let mut work=0;let result=(||{
            let old:&[RasterStrokePoint]=if self.continuing{&Self::current(input).and_then(|window|window.stroke.as_deref()).ok_or_else(||invalid("open stroke source disappeared"))?.stroke.points}else{&[]};
            let total=self.tail_points(input)?;let limit=maximum.min(grant.maximum_copy_bytes/size_of::<RasterStrokePoint>());
            while self.tail_cursor<total&&work<limit as u128&&stop(){let point=match old.get(self.tail_cursor){Some(point)=>*point,None=>self.leaf()?.points[self.fresh_from+self.tail_cursor-old.len()]};self.tail_cursor+=1;work+=1;p.copied_items=1;p.copied_bytes+=size_of::<RasterStrokePoint>();self.tail.push(point);}
            if self.tail_cursor==total{self.stage=if total>=RASTER_STROKE_PAGE_POINTS{25}else{26};}
            Ok(RetainedCloneStep::Progress(p))})();RetainedWorkOutcome{result,work}
    }
    fn share_pages<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>)->Result<RetainedCloneProgress,ValueError>{
        let old:&[RasterStrokePage]=if self.continuing{&Self::current(input).and_then(|window|window.stroke.as_deref()).ok_or_else(||invalid("open stroke source disappeared"))?.pages}else{&[]};
        self.pages.try_reserve_exact(old.len()+usize::from(self.page.is_some())).map_err(|_|invalid("stroke page reservation failed"))?;
        let capacity=self.pages.capacity()*size_of::<RasterStrokePage>();
        self.pages.extend_from_slice(old);
        if let Some(points)=self.page.take(){self.pages.push(RasterStrokePage{points});}
        self.stage=9;
        Ok(RetainedCloneProgress{retained_capacity_bytes:capacity,..fixed(size_of::<Vec<RasterStrokePage>>())})
    }
    fn preview_seed<A:RasterWorkApp>(&self,input:&ArtifactCommandInputs<'_,A>)->Result<Option<RasterPreviewSeed>,ValueError>{
        if !self.continuing||self.full{return Ok(None);}
        let Some(old)=Self::current(input).and_then(|window|window.stroke.as_deref())else{return Ok(None)};
        let Some(preview)=old.preview.as_ref().filter(|preview|preview.base_revision==self.preview_revision)else{return Ok(None)};
        let Some(snapshot)=preview.snapshot.0.as_ref()else{return Ok(None)};
        Ok(Some(RasterPreviewSeed::from_preview(snapshot,self.leaf()?)))
    }
    fn prepare_window<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>)->Result<RetainedCloneProgress,ValueError>{
        if !self.want_window{self.stage=16;return Ok(fixed(size_of::<u8>()));}
        let payload=self.request.as_ref().ok_or_else(||invalid("original paint command is absent"))?;let prior=Self::current(input);let old=prior.and_then(|window|window.stroke.as_deref());let closed=if self.keep_open{if self.preserve{payload.press.clone()}else{prior.and_then(|window|window.closed.clone())}}else{payload.press.clone().or_else(||if matches!(self.phase,Some(GesturePhase::Abort(_))){old.map(|state|state.gesture.clone())}else{None}).or_else(||prior.and_then(|window|window.closed.clone()))};
        let mut capacity=closed.as_ref().map_or(0,String::capacity);let mut copied=size_of::<RasterCompositeWindowTransient>()+closed.as_ref().map_or(0,String::len);
        let stroke=if self.keep_open{let gesture=if self.continuing{old.ok_or_else(||invalid("open stroke source disappeared"))?.gesture.clone()}else{payload.press.clone().ok_or_else(||invalid("raster.stroke.gesture-required"))?};let states=if self.continuing{old.unwrap().states.clone()}else{vec!["painting".to_string()]};let Some(RasterMutation::PaintStroke(mut stroke))=self.operation.take()else{return Err(invalid("typed open stroke is absent"));};self.spent=std::mem::replace(&mut stroke.points,std::mem::take(&mut self.tail));let pages=std::mem::take(&mut self.pages);let refused=self.refused||self.continuing&&old.is_some_and(|state|state.refused);let authoring_seed=self.actor.take().ok_or_else(||invalid("stroke authoring seed is absent"))?.0;let transaction=self.transaction.take().ok_or_else(||invalid("stroke transaction is absent"))?;let preview=self.preview.take().map(|snapshot|transient::RasterStrokePreview{base_revision:self.preview_revision,snapshot});
            capacity+=size_of::<RasterStrokeToolState>()+gesture.capacity()+states.capacity()*size_of::<String>()+states.iter().map(String::capacity).sum::<usize>();copied+=size_of::<RasterStrokeToolState>()+gesture.len()+states.iter().map(String::len).sum::<usize>();Some(Box::new(RasterStrokeToolState{gesture,states,authoring_seed,transaction,stroke,pages,refused,preview}))
        }else{None};
        *self.window=Some(transient::RasterCompositeWindowTransientMutation::Snapshot{transient:RasterCompositeWindowTransient{stroke,closed}});self.stage=15;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:capacity,..Default::default()})
    }
    /// ✂️ How many parts the commit authors the stroke in; one is the stroke itself.
    fn parts(&self)->usize{if !self.has_doc||self.transaction.is_none(){return 1;}self.leaf().map_or(1,|leaf|stroke_parts(leaf.points.len()).len())}
    fn publication_rows(&self)->usize{if !self.has_doc{return 0;}let parts=self.parts();parts+usize::from(parts>1)}
    fn part_range(&self)->Result<std::ops::Range<usize>,ValueError>{stroke_parts(self.leaf()?.points.len()).nth(self.part).ok_or_else(||invalid("stroke part is absent"))}
    fn edit_id(&self)->Result<&str,ValueError>{self.transaction.as_ref().map(|transaction|transaction.id.as_str()).ok_or_else(||invalid("stroke transaction is absent"))}
    /// 🧾️ The bytes one part owns besides its points.
    fn part_metadata(&self)->Result<usize,ValueError>{let leaf=self.leaf()?;Ok(leaf.layer_id.len()+leaf.target.len()+leaf.tool.len()+leaf.brush.color.len()*size_of::<f64>()+stroke_original_key(self.edit_id()?).len())}
    fn copy_part(&mut self,maximum:usize,grant:RetainedCloneGrant,stop:&mut dyn FnMut()->bool)->RetainedWorkOutcome{
        let mut p=RetainedCloneProgress::default();let mut work=0;let result=(||{
            let range=self.part_range()?;let limit=maximum.min(grant.maximum_copy_bytes/size_of::<RasterStrokePoint>());
            while self.part_points.len()<range.len()&&work<limit as u128&&stop(){let point=self.leaf()?.points[range.start+self.part_points.len()];work+=1;p.copied_items=1;p.copied_bytes+=size_of::<RasterStrokePoint>();self.part_points.push(point);}
            if self.part_points.len()==range.len(){self.stage=29;}
            Ok(RetainedCloneStep::Progress(p))})();RetainedWorkOutcome{result,work}
    }
    fn begin_closing(&mut self){if self.closing{return;}self.closing=true;*self.garbage=Some(StrokeGarbage{construction_failure:None,request:self.request.take(),samples:self.columns.take_points(),operation:self.operation.take(),actor:self.actor.take(),transaction:self.transaction.take(),tool:self.tool.take(),preview_candidate:self.preview_candidate.take(),preview_inverse:self.preview_inverse.take(),preview:self.preview.take(),window:self.window.take(),addressed:self.addressed.take(),rows:std::mem::take(&mut self.rows),windows:std::mem::take(&mut self.windows),tail:std::mem::take(&mut self.tail),part_points:std::mem::take(&mut self.part_points),spent:std::mem::take(&mut self.spent),page:self.page.take(),pages:std::mem::take(&mut self.pages)});}
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.construction.failure_untaken(){let demand=self.construction.take_failure_demand();return Ok(RetirementDemand{copy_bytes:demand.copy_bytes,depth:demand.depth,..Default::default()})}if let Some(source)=self.source.as_ref(){return if source.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<RasterPixelSourceWork>>(),depth:1,..Default::default()})}else{source.close_demands(body)};}if let Some(preview)=self.preview_apply.as_ref(){return if preview.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<RasterOneItemApply>(),depth:1,..Default::default()})}else{preview.close_demands(body)};}if let Some(owner)=self.retirement.as_ref(){return store::os_store::snapshot_read::artifact_retirement_box_demands(owner,body);}if self.garbage.is_some(){return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.garbage);}Ok(self.construction.close_demand())}
    fn close_one(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let grant=effect.grant();self.begin_closing();if let Some(owner)=self.source.as_mut(){if !owner.terminal_is_empty(){let turn=owner.close_step(effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}let bytes=size_of::<Option<RasterPixelSourceWork>>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}self.source=None;return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));}if let Some(preview)=self.preview_apply.as_mut(){if preview.terminal_is_empty(){if !retained_clone_grant_admits(grant,RetirementDemand{copy_bytes:size_of::<RasterOneItemApply>(),depth:1,..Default::default()}){return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(Default::default())));}self.preview_apply=None;return semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Progress(fixed(size_of::<RasterOneItemApply>()))));}let turn=(||->Result<_,ValueError>{
        let work=preview.close_work_demand(body)?;
        if effect.remaining_work_units()?<work{return Ok(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
        Ok(preview.close_step(&mut effect.reborrow(grant,work)?))
    })();
    return RetainedWorkPoll::Complete(match turn{Ok(turn)=>RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work},Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0}});}if self.retirement.is_some(){store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement,body,effect)}else{let turn=store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.garbage,&mut self.retirement,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}}
    fn owned_is_empty(&self)->bool{self.closing&&self.source.is_none()&&self.preview_apply.is_none()&&self.garbage.is_none()&&self.retirement.is_none()}
    fn empty(&self)->bool{self.owned_is_empty()&&self.construction.terminal_is_empty()}
}

impl<A:RasterWorkApp> ArtifactCommandWork<A> for PaintStrokeWork{
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self)->&'static str{"paintStroke"}
    fn receive_original_command(&mut self,command:&mut RasterCommand,_cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.request.is_none(){let RasterCommand::PaintStroke(payload)=command else{return Err(invalid("original paint route differs").into());};self.request=Some(std::mem::take(payload));}Ok(true)}
    fn extent(&self,command:&RasterCommand,_snapshot:&RasterSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{matches!(command,RasterCommand::PaintStroke(_)).then_some(1)}
    fn work_demands(&self,input:&ArtifactCommandInputs<'_,A>,body:usize)->Result<RetirementDemand,ValueError>{
        if self.stage==1{return StrokeColumns::reserve_demands(self.request()?.xs.len());}
        if self.stage==4{if let Some(source)=self.source.as_ref(){return source.geometry_demands(body);}let payload=self.request()?;let old=Self::current(input).and_then(|window|window.stroke.as_deref());let(layer,target)=if self.continuing{let old=&old.ok_or_else(||invalid("open stroke source disappeared"))?.stroke;(old.layer_id.as_str(),old.target.as_str())}else{(payload.layer_id.as_str(),input.config.paint_target.as_str())};return RasterPixelSourceWork::begin_demands(input.snapshot,layer,target);}
        if self.stage==6{return Ok(point_bytes(self.reserved_points(input)?,1));}
        if self.stage==23{return Ok(point_bytes(self.tail_points(input)?,1));}
        if self.stage==25{let (d,_)=original_construction_settled_quote::<ArcLease<Vec<RasterStrokePoint>>>(page_publication_demand()?,shared_allocation_work_demand())?;return Ok(RetirementDemand{copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth});}
        if self.stage==26{let pages=if self.continuing{Self::current(input).and_then(|window|window.stroke.as_deref()).map_or(0,|state|state.pages.len())}else{0};return Ok(RetirementDemand{copy_bytes:size_of::<Vec<RasterStrokePage>>(),capacity_bytes:(pages+usize::from(self.page.is_some()))*size_of::<RasterStrokePage>(),depth:1,..Default::default()});}
        if self.stage==9{let metadata=size_of::<protocol::TransactionRef>()+size_of::<protocol::HybridLogicalTimestamp>()+size_of::<ArcLease<RasterSnapshot>>();if self.continuing{let old=Self::current(input).and_then(|window|window.stroke.as_deref()).ok_or_else(||invalid("open stroke source disappeared"))?;return Ok(RetirementDemand{copy_bytes:metadata+old.transaction.id.len()+old.transaction.tool.len(),capacity_bytes:old.transaction.id.len()+old.transaction.tool.len(),depth:1,..Default::default()});}let mut demand=protocol::ActorId::seed_demands(input.operation.authoring_seed.as_str())?;demand.copy_bytes+=metadata+RASTER_PAINT_TOOL_ID.len();demand.capacity_bytes+=RASTER_PAINT_TOOL_ID.len();return Ok(demand);}
        if self.stage==10{return protocol::TransactionRef::original_mint_demands(self.actor.as_ref().ok_or_else(||invalid("stroke author is absent"))?,self.clock.as_ref().ok_or_else(||invalid("stroke clock is absent"))?,self.tool.as_deref().ok_or_else(||invalid("stroke tool is absent"))?);}
        if self.stage==12{return self.preview_apply.as_ref().ok_or_else(||invalid("stroke preview apply is absent"))?.advance_demands(input.snapshot,self.operation.as_ref().ok_or_else(||invalid("stroke preview operation is absent"))?,body);}
        if self.stage==13{let (d,_)=original_construction_settled_quote::<ArcLease<RasterSnapshot>>(preview_publication_demand()?,shared_allocation_work_demand())?;return Ok(RetirementDemand{copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth});}
        if self.stage==15{return Self::captured(input).ok_or_else(||invalid("raster.stroke.window-required"))?.original_mutation_demands::<transient::RasterCompositeWindowTransientOwner>();}
        if self.stage==27{return Ok(point_bytes(self.part_range()?.len(),1));}
        if self.stage==29{let metadata=self.part_metadata()?;return Ok(RetirementDemand{copy_bytes:size_of::<RasterMutation>()+metadata,capacity_bytes:metadata,depth:4,..Default::default()});}
        if self.stage==30{let key=stroke_original_key(self.edit_id()?).len();return Ok(RetirementDemand{copy_bytes:size_of::<RasterMutation>()+key,capacity_bytes:key,depth:1,..Default::default()});}
        let capacity=match self.stage{5|14=>32768,16 if self.has_doc=>self.publication_rows()*size_of::<RasterMutation>(),17 if self.addressed.is_some()=>size_of::<semio_plugin::WindowTransientMutation>(),_=>0};Ok(RetirementDemand{copy_bytes:body.min(32768),capacity_bytes:capacity,depth:4,..Default::default()})
    }
    fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,OriginalTurnFailure>{
        if cx.is_cancelled(){return Err(invalid("raster stroke was cancelled").into());}if cx.should_yield(){return Ok(ArtifactCommandWorkStep::Pending{stage:"stroke-grant",preview:b""});}self.bind(input)?;let grant=cx.retained_grant();let demand=<Self as ArtifactCommandWork<A>>::work_demands(self,input,grant.maximum_copy_bytes)?;if !retained_clone_grant_admits(grant,demand){return Ok(ArtifactCommandWorkStep::Pending{stage:"stroke-grant",preview:b""});}let maximum=cx.fuel_remaining().min(1024)as usize;
        match self.stage{
            0=>{let payload=self.request()?;if payload.xs.len()!=payload.ys.len()||payload.xs.len()>RASTER_STROKE_MAXIMUM_POINTS||payload.layer_id.len()>4096||payload.tool.len()>16||payload.press.as_ref().is_some_and(|value|value.len()>4096)||input.operation.authoring_seed.len()>4096{return Err(invalid("raster.paint.points-invalid").into());}self.preview_revision=input.operation.canonical_base_revision;self.stage=1;posted(cx,fixed(size_of::<(usize,usize,usize,[u8;32],u8)>()))?;},
            1=>{let count=self.request()?.xs.len();let step=receive_original_retained_work(cx,self.columns.reserve(count,grant))?;if matches!(step,RetainedCloneStep::Complete(_)){self.stage=2;}},
            2=>{let payload=self.request.as_ref().ok_or_else(||invalid("original paint command is absent"))?;let turn=self.columns.advance(&payload.xs,&payload.ys,payload.ps.as_deref(),maximum,grant,&mut||!cx.should_yield()&&!cx.is_cancelled());let result=turn.result.map(|(done,p)|if done{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)});if matches!(receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?,RetainedCloneStep::Complete(_)){self.stage=3;}},
            3=>{self.dispatch(input)?;posted(cx,fixed(size_of::<u8>()))?;},
            4=>{if self.source.is_none(){let payload=self.request()?;let old=Self::current(input).and_then(|window|window.stroke.as_deref());let(layer,target)=if self.continuing{let leaf=&old.ok_or_else(||invalid("open stroke source disappeared"))?.stroke;(leaf.layer_id.as_str(),leaf.target.as_str())}else{(payload.layer_id.as_str(),input.config.paint_target.as_str())};if let Some((source,p))=RasterPixelSourceWork::begin(input.snapshot,layer,target,grant)?{self.source=Some(source);posted(cx,p)?;}}else{let source=self.source.as_mut().unwrap();let step=source.advance_geometry(input.snapshot,grant)?;let done=matches!(step,RetainedCloneStep::Complete(_));posted(cx,step.progress())?;if done{let descriptor=source.descriptor()?;if descriptor.protected||!descriptor.visible{return Err(invalid("raster paint target is hidden or locked").into());}if let Some(selection)=input.config.pixel_selection.as_ref().filter(|selection|selection.layer_id==descriptor.layer_id&&selection.target==descriptor.target){if (selection.width,selection.height)!=(descriptor.width,descriptor.height){return Err(invalid("raster paint selection extent changed").into());}}self.stage=5;}}},
            5=>{let p=self.metadata(input)?;posted(cx,p)?;},
            6=>{let count=self.reserved_points(input)?;self.leaf_mut()?.points.try_reserve_exact(count).map_err(|_|invalid("stroke output point reservation failed"))?;let capacity=self.leaf()?.points.capacity()*size_of::<RasterStrokePoint>();self.stage=7;posted(cx,RetainedCloneProgress{retained_capacity_bytes:capacity,..fixed(size_of::<Vec<RasterStrokePoint>>())})?;},
            7=>{let turn=self.copy_old(input,maximum,grant,&mut||!cx.should_yield()&&!cx.is_cancelled());receive_original_retained_work(cx,turn)?;},
            8=>{let turn=self.append(maximum,grant,&mut||!cx.should_yield()&&!cx.is_cancelled());receive_original_retained_work(cx,turn)?;},
            9=>{if cx.fuel_remaining()<2{return Ok(ArtifactCommandWorkStep::Pending{stage:"stroke-author",preview:b""});}let mint_clock=if self.continuing{None}else{Some(cx.now_us().ok_or_else(||invalid("original stroke clock is unavailable"))?)};let old=Self::current(input).and_then(|window|window.stroke.as_deref());let turn=if self.continuing{
                    let old=old.ok_or_else(||invalid("open stroke source disappeared"))?;
                    let Some((turn,performed))=cx.with_original_source_effect(grant,|_,effect|old.authoring_seed.admit_clone(effect))?else{return Ok(ArtifactCommandWorkStep::Pending{stage:"stroke-author",preview:b""})};
                    RetainedWorkOutcome{work:performed,result:turn.result.map(|(seed,progress)|Some((protocol::ActorId(seed),progress)))}
                }else{
                    protocol::ActorId::admit_seed(input.operation.authoring_seed.as_str(),grant)
                };
                cx.consume_work(turn.work);
                let Some((actor,mut progress))=turn.result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))? else{return Ok(ArtifactCommandWorkStep::Pending{stage:"stroke-author",preview:b""});};self.actor=Some(actor);if self.continuing{let old=old.unwrap();self.transaction=Some(old.transaction.clone());progress.retained_capacity_bytes+=old.transaction.id.len()+old.transaction.tool.len();progress.copied_bytes+=size_of::<protocol::TransactionRef>()+old.transaction.id.len()+old.transaction.tool.len();if self.preserve{if let Some(preview)=old.preview.as_ref(){*self.preview=Some(preview.snapshot.clone());self.preview_revision=preview.base_revision;progress.copied_bytes+=size_of::<ArcLease<RasterSnapshot>>();}}self.stage=11;}else{let now=mint_clock.expect("original clock was checked before metadata construction");self.clock=Some(protocol::HybridLogicalTimestamp{actor:0,physical_ms:now/1000,logical:0});self.tool=Some(RASTER_PAINT_TOOL_ID.to_string());progress.retained_capacity_bytes+=RASTER_PAINT_TOOL_ID.len();progress.copied_bytes+=size_of::<protocol::HybridLogicalTimestamp>()+RASTER_PAINT_TOOL_ID.len();self.stage=10;}self.has_doc=matches!(self.phase,Some(GesturePhase::Once|GesturePhase::Commit));progress.copied_items=1;posted(cx,progress)?;},
            10=>{let tool=self.tool.take().ok_or_else(||invalid("stroke tool is absent"))?;match protocol::TransactionRef::mint_original(self.actor.as_ref().unwrap(),self.clock.as_ref().unwrap(),tool,grant){Ok((transaction,p))=>{self.transaction=Some(transaction);self.stage=11;posted(cx,p)?;},Err((error,tool))=>{self.tool=Some(tool);receive_original_retained_work(cx,RetainedWorkOutcome::<RetainedCloneStep>{result:Err(error),work:1})?;}}},
            11=>{if self.keep_open&&!self.preserve&&!self.refused{let seed=self.preview_seed(input)?;self.preview_apply=Some(RasterOneItemApply::for_preview_seeded(seed));self.stage=12;posted(cx,fixed(size_of::<RasterOneItemApply>()))?;}else{self.stage=14;posted(cx,fixed(size_of::<u8>()))?;}},
            12=>{let apply=self.preview_apply.as_mut().ok_or_else(||invalid("stroke preview apply is absent"))?;
              let mutation=self.operation.as_ref().ok_or_else(||invalid("stroke preview operation is absent"))?;
              if let Some((turn,performed))=cx.with_original_source_effect(grant,|same,effect|{let mut child=effect.reborrow(grant,maximum as u64)?;Ok::<_,ValueError>(apply.advance_controlled(input.snapshot,mutation,semio_framework_job::OperationId(input.operation.operation_id),semio_framework_job::Generation(input.operation.generation),&mut child,||same.should_yield()||same.is_cancelled()))})?{
               cx.consume_work(performed);
               let turn=turn?;
               let (ready,progress)=turn.result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;
               cx.consume_retained(progress)?;
               if let Some(ready)=ready{*self.preview_candidate=Some(ready.snapshot);*self.preview_inverse=ready.inverse;self.stage=13;}
              }if self.preview_inverse.is_some(){return Err(invalid("visual stroke preview unexpectedly retained a history inverse").into());}},
            13=>{
                let demand=preview_publication_demand()?;
                let candidate=&mut self.preview_candidate;
                if admit_original_construction_settled(cx,&mut self.construction,&mut self.preview,demand,shared_allocation_work_demand(),|scope,actual|{
                    let Some(snapshot)=candidate.take()else{return RetainedWorkOutcome{result:Err(invalid("stroke preview candidate is absent")),work:0}};
                    let turn=admit_shared_allocation(snapshot,scope.retained_grant(),actual);
                    let result=match turn.result{
                        Ok((snapshot,mut progress))=>{progress.copied_bytes=demand.copy_bytes;Ok((ArcLease::new(snapshot),progress))},
                        Err((error,snapshot))=>{**candidate=Some(snapshot);Err(error)},
                    };
                    RetainedWorkOutcome{result,work:turn.work}
                })?{self.stage=14;}
            },
            14=>{let p=self.prepare_window(input)?;posted(cx,p)?;},
            23=>{let count=self.tail_points(input)?;self.tail.try_reserve_exact(count).map_err(|_|invalid("stroke sample reservation failed"))?;self.stage=24;posted(cx,RetainedCloneProgress{retained_capacity_bytes:self.tail.capacity()*size_of::<RasterStrokePoint>(),..fixed(size_of::<Vec<RasterStrokePoint>>())})?;},
            24=>{let turn=self.copy_tail(input,maximum,grant,&mut||!cx.should_yield()&&!cx.is_cancelled());receive_original_retained_work(cx,turn)?;},
            25=>{
                let demand=page_publication_demand()?;
                let tail=&mut self.tail;
                if admit_original_construction_settled(cx,&mut self.construction,&mut self.page,demand,shared_allocation_work_demand(),|scope,actual|{
                    let points=std::mem::take(&mut *tail);
                    let turn=admit_shared_allocation(points,scope.retained_grant(),actual);
                    let result=match turn.result{
                        Ok((points,mut progress))=>{progress.copied_bytes=demand.copy_bytes;Ok((ArcLease::new(points),progress))},
                        Err((error,points))=>{*tail=points;Err(error)},
                    };
                    RetainedWorkOutcome{result,work:turn.work}
                })?{self.stage=26;}
            },
            26=>{let p=self.share_pages(input)?;posted(cx,p)?;},
            15=>{let snapshot=Self::captured(input).ok_or_else(||invalid("raster.stroke.window-required"))?;if snapshot.admit_original_mutation::<transient::RasterCompositeWindowTransientOwner>(&mut self.window,&mut self.addressed,cx,&mut self.construction)?{self.stage=16;}},
            16=>{if self.has_doc{self.rows.try_reserve_exact(self.publication_rows()).map_err(|_|invalid("stroke publication reservation failed"))?;}self.stage=17;posted(cx,RetainedCloneProgress{retained_capacity_bytes:self.rows.capacity()*size_of::<RasterMutation>(),..fixed(size_of::<Vec<RasterMutation>>())})?;},
            17=>{if self.addressed.is_some(){self.windows.try_reserve_exact(1).map_err(|_|invalid("stroke Window publication reservation failed"))?;}self.stage=if self.parts()>1{27}else{18};posted(cx,RetainedCloneProgress{retained_capacity_bytes:self.windows.capacity()*size_of::<semio_plugin::WindowTransientMutation>(),..fixed(size_of::<Vec<semio_plugin::WindowTransientMutation>>())})?;},
            27=>{let count=self.part_range()?.len();self.part_points.try_reserve_exact(count).map_err(|_|invalid("stroke part reservation failed"))?;self.stage=28;posted(cx,RetainedCloneProgress{retained_capacity_bytes:self.part_points.capacity()*size_of::<RasterStrokePoint>(),..fixed(size_of::<Vec<RasterStrokePoint>>())})?;},
            28=>{let turn=self.copy_part(maximum,grant,&mut||!cx.should_yield()&&!cx.is_cancelled());receive_original_retained_work(cx,turn)?;},
            29=>{let metadata=self.part_metadata()?;let points=std::mem::take(&mut self.part_points);let part=stroke_part(self.leaf()?,points,self.part,self.edit_id()?);self.rows.push(part);self.part+=1;self.stage=if self.part<self.parts(){27}else{30};posted(cx,RetainedCloneProgress{retained_capacity_bytes:metadata,..fixed(size_of::<RasterMutation>()+metadata)})?;},
            30=>{let key=stroke_original_key(self.edit_id()?).len();let end=stroke_end(self.edit_id()?);self.rows.push(end);self.stage=18;posted(cx,RetainedCloneProgress{retained_capacity_bytes:key,..fixed(size_of::<RasterMutation>()+key)})?;},
            18=>{if self.has_doc&&self.rows.is_empty(){self.rows.push(self.operation.take().ok_or_else(||invalid("stroke publication is absent"))?);}if let Some(window)=self.addressed.take(){self.windows.push(window);}posted(cx,fixed(size_of::<Emit<RasterMutation,RasterConfigMutation>>()+size_of::<EphemeralEmit<A>>()+self.rows.len()*size_of::<RasterMutation>()+self.windows.len()*size_of::<semio_plugin::WindowTransientMutation>()))?;self.stage=19;let rows=std::mem::take(&mut self.rows);let painted=!rows.is_empty()&&self.request()?.tool!="eraser";let mut emit=if let Some(transaction)=self.transaction.take().filter(|_|self.has_doc){Emit::commit_transaction(transaction,rows)}else{Emit::mutations(rows)};if painted{emit.config_mutations=crate::config::used_color(input.config);}return Ok(ArtifactCommandWorkStep::CompleteWithEphemeral{emit,ephemeral:EphemeralEmit{window_transient:std::mem::take(&mut self.windows),..Default::default()}});},
            20=>{self.stage=19;posted(cx,fixed(size_of::<Emit<RasterMutation,RasterConfigMutation>>()))?;return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));},
            _=>return Err(invalid("stroke work has already completed").into()),
        }
        Ok(ArtifactCommandWorkStep::Progress{stage:match self.stage{1|2=>"stroke-points",4=>"stroke-target",6|7|8|23|24|25|26=>"stroke-extend",11|12|13=>"stroke-preview",14|15=>"stroke-window",27|28|29|30=>"stroke-parts",_=>"stroke-publication"},preview:b""})
    }
    fn begin_close(&mut self){self.begin_closing();}
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        self.begin_closing();
        if self.construction.failure_untaken(){
            let demand=self.construction.take_failure_demand();
            let owner=self.garbage.as_mut().ok_or_else(||invalid("stroke construction failure custody is absent"))?;
            let moved=self.construction.take_failure_into_step(&mut owner.construction_failure,cx)?;
            let progress=if moved{RetainedCloneProgress{copied_items:demand.items,copied_bytes:demand.copy_bytes,..Default::default()}}else{Default::default()};
            return Ok(InteractiveJobCloseStep::Pending{progress})
        }
        let progress=if self.owned_is_empty(){
            self.construction.retire_step(cx)?.progress()
        }else{
            let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_one(body,effect))?.progress()
        };
        Ok(if self.empty(){InteractiveJobCloseStep::Complete{progress}}else{InteractiveJobCloseStep::Pending{progress}})
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.depth)}
    fn terminal_is_empty(&self)->bool{self.empty()}
}

#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod tests;
