//! 🛡 Original/Post workbook selection, equality and ordered native close.
use super::{post_equality::WorkbookPostEquality,post_equality_drive::WorkbookPostCompare,post_path_proof::WorkbookPostPathProof};
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{StoreWorkbookSource,WorkbookPartStorage};
use std::mem::size_of;

/// 🚦 Selects the next genuine original/Post equality action.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookPostGateStage { PathBirth,Path,EqualityBirth,Equality,Result,Seal,Close,Finish,Ready,Pending,ProjectionClose,PathClose,Closed }

/// 🧳 Keeps the independent immutable Post witness and native equality lifecycle.
#[derive(Default)]
pub struct WorkbookPostGate {
    path:Option<WorkbookPostPathProof>,
    comparison:WorkbookPostCompare,
    result:Option<bool>,
    path_done:Option<bool>,
    closing:bool,
}
impl WorkbookPostGate {
    /// 🌱 Describes vacant gate metadata as bounded nested seed parts.
    pub fn seed_template()->semio_framework_value_native_storage::NativeSeedTemplate<Self>{
        let parts=4+WorkbookPostCompare::seed_template().part_count();
        unsafe{semio_framework_value_native_storage::NativeSeedTemplate::fields("xlsx.post-gate",parts,Self::seed_size,Self::seed_write)}
    }
    unsafe fn seed_size(target:*mut std::mem::MaybeUninit<Self>,part:usize)->Option<usize>{
        fn size<T>(_:*mut T)->usize{size_of::<T>()}
        let target=target.cast::<Self>();unsafe{match part{
            0=>Some(size(std::ptr::addr_of_mut!((*target).path))),
            1=>Some(size(std::ptr::addr_of_mut!((*target).result))),
            2=>Some(size(std::ptr::addr_of_mut!((*target).path_done))),
            3=>Some(size(std::ptr::addr_of_mut!((*target).closing))),
            n=>WorkbookPostCompare::seed_template().part_size(std::ptr::addr_of_mut!((*target).comparison).cast(),n-4),
        }}
    }
    unsafe fn seed_write(target:*mut std::mem::MaybeUninit<Self>,part:usize)->bool{
        let target=target.cast::<Self>();unsafe{match part{
            0=>std::ptr::addr_of_mut!((*target).path).write(None),
            1=>std::ptr::addr_of_mut!((*target).result).write(None),
            2=>std::ptr::addr_of_mut!((*target).path_done).write(None),
            3=>std::ptr::addr_of_mut!((*target).closing).write(false),
            n=>return WorkbookPostCompare::seed_template().write_part(std::ptr::addr_of_mut!((*target).comparison).cast(),n-4),
        }}true
    }

    /// 🚦 Reports the selected source-bound comparison stage.
    pub fn stage(&self)->WorkbookPostGateStage {
        if self.closing {
            if self.comparison.pending(){return WorkbookPostGateStage::Pending}
            if self.comparison.projection_close_quote().is_some(){return WorkbookPostGateStage::ProjectionClose}
            if self.comparison.equality().started() {
                if !self.comparison.equality().close_started(){return WorkbookPostGateStage::Seal}
                if !self.comparison.equality().child_is_empty(){return WorkbookPostGateStage::Close}
                return WorkbookPostGateStage::Finish
            }
            return if self.path.is_some(){WorkbookPostGateStage::PathClose}else{WorkbookPostGateStage::Closed}
        }
        if self.path.is_none(){return WorkbookPostGateStage::PathBirth}
        if self.path_done.is_none(){return WorkbookPostGateStage::Path}
        if self.path_done==Some(false){return WorkbookPostGateStage::Ready}
        if self.result.is_none()&&!self.comparison.equality().started(){return WorkbookPostGateStage::EqualityBirth}
        if self.result.is_none()&&!self.comparison.equality().ready(){return WorkbookPostGateStage::Equality}
        if self.result.is_none(){return WorkbookPostGateStage::Result}
        if !self.comparison.equality().started(){return WorkbookPostGateStage::Ready}
        if !self.comparison.equality().close_started(){return WorkbookPostGateStage::Seal}
        if !self.comparison.equality().child_is_empty(){return WorkbookPostGateStage::Close}
        WorkbookPostGateStage::Finish
    }

    /// 🛑 Reports whether source-free cancellation has begun.
    pub fn is_closing(&self)->bool{self.closing}

    /// 📏 Quotes releasing a fully retired equality header without source reads.
    pub fn finish_equality_quote()->RetirementDemand{WorkbookPostEquality::finish_quote()}
    /// ♻ Releases a terminal equality header without borrowing the workbook.
    pub fn finish_equality(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        if self.stage()!=WorkbookPostGateStage::Finish{return RetainedWorkOutcome{result:Err(changed()),work:0}}
        match self.comparison.equality_mut(){Some(owner)=>owner.finish(effect),None=>RetainedWorkOutcome{result:Err(changed()),work:0}}
    }

    /// 📏 Quotes sealing original/Post admission for cancellation.
    pub fn begin_close_quote()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()} }
    /// 🛑 Stops new comparisons while keeping any pending native reply resident.
    pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            if self.closing{return Ok(None)}
            if let Some(path)=self.path.as_ref(){if !effect.work_source_turn().is_some_and(|turn|path.issued_by(turn.issuer())){return Err(changed())}}
            let demand=Self::begin_close_quote();if !funded(effect,demand,1)?||!effect.performed(1)?{return Ok(None)}
            self.closing=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes source-free disposal of a settled comparison projection receipt.
    pub fn projection_close_quote(&self)->Option<(RetirementDemand,u64)>{self.comparison.projection_close_quote()}
    /// ♻ Retires a refused final projection receipt before closing equality.
    pub fn close_projection(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        if self.stage()!=WorkbookPostGateStage::ProjectionClose{return RetainedWorkOutcome{result:Err(changed()),work:0}}
        self.comparison.close_projection(effect)
    }

    /// 📏 Quotes bounded path checking, equality birth, result or final handback.
    pub fn local_quote<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{
        let stage=self.stage();let (mut demand,mut work)=StoreWorkbookSource::projection_quote::<S>()?;
        let(child,units)=match stage {
            WorkbookPostGateStage::PathBirth=>(WorkbookPostPathProof::birth_demand(),2),
            WorkbookPostGateStage::Path=>(WorkbookPostPathProof::advance_demand(),2),
            WorkbookPostGateStage::Result=>(WorkbookPostEquality::result_quote(),1),
            WorkbookPostGateStage::Finish=>(WorkbookPostEquality::finish_quote(),1),
            _=>return Err(changed()),
        };
        demand=combine(demand,child)?;work=work.checked_add(units).ok_or_else(changed)?;
        demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<bool>>()).ok_or_else(changed)?;
        work=work.checked_add(1).ok_or_else(changed)?;
        if maximum==0{return Ok((RetirementDemand::default(),0))}
        let _=(original,post,workbook);Ok((demand,work))
    }

    /// ⏭ Pays one bounded path or result turn against the exact issued Post.
    pub fn local_advance<S:WorkbookPartStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            let(demand,work)=self.local_quote(original,post,workbook,maximum)?;
            if work==0||!funded(effect,demand,work)?{return Ok(None)}
            let(part,projection)=workbook.project(original,effect).result?.ok_or_else(changed)?;
            if !effect.performed(1).map_err(|error|error.with_retained_progress(projection))?{return Err(changed().with_retained_progress(projection))}
            if let Some(path)=self.path.as_ref(){path.result(original,post,&part,effect).map_err(|error|error.with_retained_progress(projection))?;}
            let turn=match self.stage(){
                WorkbookPostGateStage::PathBirth=>WorkbookPostPathProof::receive(original,post,&part,&mut self.path,effect).result,
                WorkbookPostGateStage::Path=>self.path.as_mut().ok_or_else(changed)?.advance(original,post,&part,effect).result,
                WorkbookPostGateStage::Result=>self.comparison.equality().result(effect).result.map(|value|value.map(|(equal,progress)|{self.result=Some(equal);progress})),
                WorkbookPostGateStage::Finish=>self.comparison.equality_mut().ok_or_else(changed)?.finish(effect).result,
                _=>return Err(changed().with_retained_progress(projection)),
            };
            let child=turn.map_err(|error|{let total=error.retained_progress().saturating_add(projection);error.with_retained_progress(total)})?.ok_or_else(||changed().with_retained_progress(projection))?;
            let mut progress=projection.checked_add(child)?;
            if self.stage()==WorkbookPostGateStage::Path {
                self.path_done=self.path.as_ref().ok_or_else(changed)?.result(original,post,&part,effect)?;
                if self.path_done==Some(false){self.result=Some(false)}
            }
            progress.copied_bytes=progress.copied_bytes.checked_add(2*size_of::<Option<bool>>()).ok_or_else(||changed().with_retained_progress(progress))?;
            Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes native original projections plus actual equality owner birth.
    pub fn equality_birth_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{
        let (a,aw)=StoreWorkbookSource::projection_quote::<S>()?;let (b,bw)=WorkbookPostPathProof::roots_quote::<S>()?;
        let(c,cw)=WorkbookPostEquality::birth_quote()?;
        Ok((combine(combine(a,b)?,c)?,aw.checked_add(bw).and_then(|n|n.checked_add(cw)).ok_or_else(changed)?))
    }

    /// 📥 Admits the native equality owner for the exact original/Post XML roots.
    pub fn begin_equality<S:WorkbookPartStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            if self.stage()!=WorkbookPostGateStage::EqualityBirth||self.comparison.equality().started(){return Err(changed())}
            let(demand,work)=Self::equality_birth_quote::<S>()?;if !funded(effect,demand,work)?{return Ok(None)}
            let(part,first)=workbook.project(original,effect).result?.ok_or_else(changed)?;
            let path=self.path.as_ref().ok_or_else(changed)?;
            if path.result(original,post,&part,effect)?!=Some(true){return Err(changed().with_retained_progress(first))}
            let(left,right,second)=path.project_roots(original,post,&part,effect).result.map_err(|error|{let progress=error.retained_progress().saturating_add(first);error.with_retained_progress(progress)})?.ok_or_else(||changed().with_retained_progress(first))?;
            let progress=first.checked_add(second)?;
            let child=self.comparison.equality_mut().ok_or_else(changed)?.receive(path,original,post,&part,left,right,effect).result.map_err(|error|{let total=error.retained_progress().saturating_add(progress);error.with_retained_progress(total)})?.ok_or_else(||changed().with_retained_progress(progress))?;
            Ok(Some(progress.checked_add(child)?))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes the pending native comparison using actual original and Post roots.
    pub fn comparison_quote<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        self.comparison.quote(self.path.as_ref().ok_or_else(changed)?,original,post,workbook,body,maximum)
    }
    /// 📦 Quotes the retained items of the pending native comparison.
    pub fn comparison_item_demand<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64)->Result<usize,ValueError>{
        self.comparison.item_demand(self.path.as_ref().ok_or_else(changed)?,original,post,workbook,body,maximum)
    }
    /// ⏭ Drives or exactly recovers the resident native equality action.
    pub fn comparison_into<'r,S:WorkbookPartStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        self.comparison.advance_into(self.path.as_ref().ok_or_else(changed)?,original,post,workbook,body,maximum,effect,reply,recover)
    }

    /// 📏 Quotes native equality seal or close.
    pub fn equality_close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        match self.stage(){WorkbookPostGateStage::Seal=>self.comparison.equality().begin_close_quote(),WorkbookPostGateStage::Close=>self.comparison.equality().close_quote(body),_=>Err(changed())}
    }
    /// 🎛 Selects the exact native original controller during equality retirement.
    pub fn equality_close_control(&self)->(bool,bool){self.comparison.equality().close_control()}
    /// 👶 Advances the exact native original equality close birth.
    pub fn equality_close_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{
        self.comparison.equality_mut()?.close_original_birth(original,grant)
    }
    /// ♻ Seals or closes one real equality child while preserving its reply.
    pub fn equality_close_into<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        let stage=self.stage();let equality=self.comparison.equality_mut().ok_or_else(changed)?;
        match stage{WorkbookPostGateStage::Seal if !recover=>equality.begin_close_into(effect,reply.progress()),WorkbookPostGateStage::Close=>equality.close_into(original,body,effect,reply.progress(),recover),_=>Err(changed())}
    }

    /// ✅ Reports a matched Post whose native equality has fully retired.
    pub(crate) fn admitted(&self)->bool{self.result==Some(true)&&self.stage()==WorkbookPostGateStage::Ready}

    /// ✅ Returns the comparison result only after native equality has retired.
    pub fn ready<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{
        let start=effect.performed_work();let result=(||{
            if self.stage()!=WorkbookPostGateStage::Ready{return Err(changed())}
            let (demand,work)=StoreWorkbookSource::projection_quote::<S>()?;if !funded(effect,demand,work)?{return Ok(None)}
            let(part,progress)=workbook.project(original,effect).result?.ok_or_else(changed)?;
            let path=self.path.as_ref().ok_or_else(changed)?;
            if path.result(original,post,&part,effect)?.is_none(){return Err(changed().with_retained_progress(progress))}
            Ok(Some((self.result.ok_or_else(changed)?,progress)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }
    /// 📏 Quotes release of the completed fixed Post witness.
    pub fn finish_quote()->RetirementDemand{
        let mut demand=WorkbookPostPathProof::close_demand();
        demand.copy_bytes=demand.copy_bytes.saturating_add(2*size_of::<Option<bool>>()+size_of::<bool>());demand
    }
    /// ♻ Releases the fixed witness only after native comparison custody is empty.
    pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            if !self.comparison.terminal_is_empty(){return Err(changed())}
            if self.path.is_none(){return Ok(None)}
            let demand=Self::finish_quote();if !funded(effect,demand,2)?{return Ok(None)}
            if !effect.performed(1)?{return Ok(None)}
            let mut progress=WorkbookPostPathProof::close(&mut self.path,effect).result?.ok_or_else(changed)?;
            self.result=None;self.path_done=None;self.closing=false;progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// ✅ Reports complete source-free ownership.
    pub fn terminal_is_empty(&self)->bool{self.path.is_none()&&self.comparison.terminal_is_empty()&&self.result.is_none()&&self.path_done.is_none()}
}
fn combine(mut a:RetirementDemand,b:RetirementDemand)->Result<RetirementDemand,ValueError>{
    a.copy_bytes=a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(changed)?;
    a.capacity_bytes=a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(changed)?;
    a.release_bytes=a.release_bytes.checked_add(b.release_bytes).ok_or_else(changed)?;
    a.depth=a.depth.max(b.depth);Ok(a)
}
fn funded(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn changed()->ValueError{ValueError::invariant("workbook Post gate changed its original source or selected action")}
