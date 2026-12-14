//! 🧮 Original workbook diff admission and physical worksheet candidate custody.
use semio_framework_replication_retained::{RetainedDiffPreflightAdvance,retained::{Done,Flight,Reply}};
use semio_framework_value::{native_decoding::OriginalConstructionPostProof,OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedCloneGrant,RetainedCloneStep,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{StoreWorkbookSource,WorkbookPartStorage,WorkbookSourceStep};
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{
    candidate_frontier::WorksheetCandidateFrontier,
    commit_sources::WorksheetCommitSources,
    sparse_diff_frontier::SparseDiffSourceFrontier,
    sparse_diff_source::SparseDiffSource,
    sparse_swap::WorksheetChildrenStorage,
    workbook_root_authority::{WorkbookPhysicalDiff,WorkbookPhysicalProof},
};
use semio_s_artifact_stdio_xml::schema::diff::XmlDiff;
use std::mem::size_of;

#[path = "post-path-proof.rs"]
pub mod post_path_proof;
#[path = "post-equality.rs"]
pub mod post_equality;
#[path = "post-equality-drive.rs"]
pub mod post_equality_drive;
#[path = "post-gate.rs"]
pub mod post_gate;
#[path = "post-preflight.rs"]
mod post_preflight;
pub use post_preflight::WorkbookPostControl;
#[path = "post-close.rs"]
mod post_close;
pub use post_close::WorkbookPostCloseQuote;
#[path = "candidate-preflight.rs"]
mod candidate_preflight;
#[path = "candidate-close.rs"]
mod candidate_close;
#[path = "preflight.rs"]
mod preflight;
pub use candidate_preflight::{CandidatePreflightStage,WorkbookCandidateDrive,WorkbookCandidateView};
pub use candidate_close::WorkbookNativeCloseQuote;

/// 📦 Resident paid backing for one workbook physical owner.
pub type WorkbookPhysicalBacking=semio_framework_value_native_cursor_backing::NativeProjectionBacking<WorkbookPhysicalCommit>;

/// 🌱 Returns vacant resident backing without allocating or issuing authority.
pub fn workbook_physical_backing()->WorkbookPhysicalBacking {
    WorkbookPhysicalBacking::new_resident(WorkbookPhysicalCommit::seed_template())
}

/// 🚦 Selects the next owner in the original workbook preflight.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookCommitStage { Diff,WorkbookBirth,Workbook,ProofBirth,Proof,CommitSources,Candidate }

/// ♻ Orders cancellation before original source retirement.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookCloseStage { Pending, MetadataFailure, Metadata, Candidate, SourcesBegin, SourcesRetirement, SourcesFinish, PostGate, Proof, Workbook, Document, Witness, Complete }

/// 🧳 Keeps every authenticated preflight and candidate owner in one retirement tree.
#[derive(Default)]
pub struct WorkbookPhysicalCommit {
    source:SparseDiffSourceFrontier,
    workbook:Option<StoreWorkbookSource>,
    workbook_ready:bool,
    proof:Option<WorkbookPhysicalProof>,
    proof_ready:bool,
    sources:Option<WorksheetCommitSources>,
    source_stage:u8,
    closing:bool,
    sources_closing:bool,
    candidate:WorksheetCandidateFrontier,
    post_gate:post_gate::WorkbookPostGate,
    post_flight:Flight,
}

impl WorkbookPhysicalCommit {
    /// 🌱 Describes the vacant owner as independently funded native metadata fields.
    pub fn seed_template()->semio_framework_value_native_storage::NativeSeedTemplate<Self>{
        let parts=10+WorksheetCandidateFrontier::seed_template().part_count()+post_gate::WorkbookPostGate::seed_template().part_count();
        unsafe{semio_framework_value_native_storage::NativeSeedTemplate::fields("xlsx.workbook-commit",parts,Self::seed_size,Self::seed_write)}
    }

    unsafe fn seed_size(target:*mut std::mem::MaybeUninit<Self>,part:usize)->Option<usize>{
        fn size<T>(_:*mut T)->usize{size_of::<T>()}
        let target=target.cast::<Self>();
        unsafe{match part{
            0=>Some(size(std::ptr::addr_of_mut!((*target).source))),
            1=>Some(size(std::ptr::addr_of_mut!((*target).workbook))),
            2=>Some(size(std::ptr::addr_of_mut!((*target).workbook_ready))),
            3=>Some(size(std::ptr::addr_of_mut!((*target).proof))),
            4=>Some(size(std::ptr::addr_of_mut!((*target).proof_ready))),
            5=>Some(size(std::ptr::addr_of_mut!((*target).sources))),
            6=>Some(size(std::ptr::addr_of_mut!((*target).source_stage))),
            7=>Some(size(std::ptr::addr_of_mut!((*target).closing))),
            8=>Some(size(std::ptr::addr_of_mut!((*target).sources_closing))),
            9=>Some(size(std::ptr::addr_of_mut!((*target).post_flight))),
            n if n<10+WorksheetCandidateFrontier::seed_template().part_count()=>WorksheetCandidateFrontier::seed_template().part_size(std::ptr::addr_of_mut!((*target).candidate).cast(),n-10),
            n=>post_gate::WorkbookPostGate::seed_template().part_size(std::ptr::addr_of_mut!((*target).post_gate).cast(),n-10-WorksheetCandidateFrontier::seed_template().part_count()),
        }}
    }

    unsafe fn seed_write(target:*mut std::mem::MaybeUninit<Self>,part:usize)->bool{
        let target=target.cast::<Self>();
        unsafe{match part{
            0=>std::ptr::addr_of_mut!((*target).source).write(Default::default()),
            1=>std::ptr::addr_of_mut!((*target).workbook).write(None),
            2=>std::ptr::addr_of_mut!((*target).workbook_ready).write(false),
            3=>std::ptr::addr_of_mut!((*target).proof).write(None),
            4=>std::ptr::addr_of_mut!((*target).proof_ready).write(false),
            5=>std::ptr::addr_of_mut!((*target).sources).write(None),
            6=>std::ptr::addr_of_mut!((*target).source_stage).write(0),
            7=>std::ptr::addr_of_mut!((*target).closing).write(false),
            8=>std::ptr::addr_of_mut!((*target).sources_closing).write(false),
            9=>std::ptr::addr_of_mut!((*target).post_flight).write(Default::default()),
            n if n<10+WorksheetCandidateFrontier::seed_template().part_count()=>return WorksheetCandidateFrontier::seed_template().write_part(std::ptr::addr_of_mut!((*target).candidate).cast(),n-10),
            n=>return post_gate::WorkbookPostGate::seed_template().write_part(std::ptr::addr_of_mut!((*target).post_gate).cast(),n-10-WorksheetCandidateFrontier::seed_template().part_count()),
        }}true
    }

    /// ✅ Reports complete source-free retirement without reading the original snapshot.
    pub fn terminal_is_empty(&self)->bool {
        self.source.terminal_is_empty()&&self.workbook.is_none()&&self.proof.is_none()&&self.sources.is_none()&&self.candidate.terminal_is_empty()&&self.post_gate.terminal_is_empty()&&self.post_flight.idle()
    }

    /// 🚦 Reports the next action without reading the original sources.
    pub fn stage(&self)->WorkbookCommitStage {
        if self.source.flight.idle()&&self.source.document.terminal_is_empty(){return WorkbookCommitStage::Diff}
        if !self.source.flight.idle(){return WorkbookCommitStage::Diff}
        if self.workbook.is_none(){return WorkbookCommitStage::WorkbookBirth}
        if !self.workbook_ready{return WorkbookCommitStage::Workbook}
        if self.proof.is_none(){return WorkbookCommitStage::ProofBirth}
        if !self.proof_ready{return WorkbookCommitStage::Proof}
        if self.source_stage<3{return WorkbookCommitStage::CommitSources}
        WorkbookCommitStage::Candidate
    }

    /// 📏 Quotes the selected original document admission.
    pub fn source_quote<D:SparseDiffSource<Document=XmlDiff>>(&self,diff:RetainedCloneRef<'_,D>)->Result<(RetirementDemand,u64),ValueError>{
        if self.stage()!=WorkbookCommitStage::Diff{return Err(changed())}
        Ok((self.source.demand(diff)?,self.source.work_demand(diff)?))
    }

    /// 📥 Drives the real original document alias with exact native reply recovery.
    pub fn source_into<'r,D:SparseDiffSource<Document=XmlDiff>>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
        if self.stage()!=WorkbookCommitStage::Diff||self.closing&&!recover{return Err(changed())}
        self.source.preflight_into(diff,body,maximum,effect,reply,recover)
    }

    fn document(&self)->Result<RetainedCloneRef<'_,XmlDiff>,ValueError>{
        if !self.source.flight.idle(){return Err(changed())}self.source.document.borrow()
    }

    /// 📏 Quotes the next bounded workbook, semantic proof or alias admission.
    pub fn quote<S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing{return Err(changed())}
        match self.stage(){
            WorkbookCommitStage::WorkbookBirth=>Ok((StoreWorkbookSource::birth_demand(),1)),
            WorkbookCommitStage::Workbook=>{let (mut demand,work)=self.workbook.as_ref().ok_or_else(changed)?.quote(snapshot,maximum)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?;Ok((demand,work.checked_add(1).ok_or_else(changed)?))},
            WorkbookCommitStage::ProofBirth|WorkbookCommitStage::Proof=>{
                let (mut demand,work)=StoreWorkbookSource::projection_quote::<S>()?;
                let child=if self.stage()==WorkbookCommitStage::ProofBirth{WorkbookPhysicalProof::birth_demand()}else{WorkbookPhysicalProof::advance_demand()};
                demand=combine(demand,child)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?;
                Ok((demand,work.checked_add(3).ok_or_else(changed)?))
            },
            WorkbookCommitStage::CommitSources=>{
                let document=self.document()?;let proof=self.proof.as_ref().ok_or_else(changed)?;
                let workbook=self.workbook.as_ref().ok_or_else(changed)?;
                let (mut demand,mut work)=StoreWorkbookSource::projection_quote::<S>()?;
                let (binding,binding_work)=proof.bind_demand()?;demand=combine(demand,binding)?;work=work.checked_add(binding_work).ok_or_else(changed)?;
                let (child,units)=workbook.with_quote_part(snapshot,|part|proof.with_quote_bound(snapshot,diff,document,&part,|bound|{
                    if self.source_stage==0 {Ok((WorksheetCommitSources::birth_demand(),2))}
                    else {let owner=self.sources.as_ref().ok_or_else(changed)?;Ok((owner.demand(bound)?.ok_or_else(changed)?,owner.work_demand(bound)?))}
                }))?;
                demand=combine(demand,child)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<u8>()).ok_or_else(changed)?;
                Ok((demand,work.checked_add(units).and_then(|n|n.checked_add(1)).ok_or_else(changed)?))
            },
            _=>Err(changed()),
        }
    }

    /// ⏭ Executes one paid, source-bound preflight transition.
    pub fn advance<S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&mut self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            let (demand,work)=self.quote(snapshot,diff,maximum)?;
            if work==0||!funded(effect,demand,work)?{return Ok(None)}
            match self.stage(){
                WorkbookCommitStage::WorkbookBirth=>StoreWorkbookSource::receive(snapshot,&mut self.workbook,effect).result,
                WorkbookCommitStage::Workbook=>{
                    let (step,mut progress)=self.workbook.as_mut().ok_or_else(changed)?.advance(snapshot,maximum,effect).result?;
                    if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{return Err(changed().with_retained_progress(progress))}
                    self.workbook_ready=step==WorkbookSourceStep::Ready;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(||changed().with_retained_progress(progress))?;
                    Ok(Some(progress))
                },
                WorkbookCommitStage::ProofBirth|WorkbookCommitStage::Proof=>{
                    let document=self.source.document.borrow()?;let workbook=self.workbook.as_ref().ok_or_else(changed)?;
                    let (part,projection)=workbook.project(snapshot,effect).result?.ok_or_else(changed)?;
                    let child=if self.proof.is_none(){WorkbookPhysicalProof::receive(snapshot,diff,document,&part,&mut self.proof,effect).result}else{self.proof.as_mut().ok_or_else(changed)?.advance(snapshot,diff,document,&part,effect).result}
                        .map_err(|error|{let progress=error.retained_progress().saturating_add(projection);error.with_retained_progress(progress)})?.ok_or_else(||changed().with_retained_progress(projection))?;
                    let mut progress=projection.checked_add(child)?;
                    let ready=self.proof.as_ref().ok_or_else(changed)?.ready_for(snapshot,diff,document,&part,effect).map_err(|error|error.with_retained_progress(progress))?.is_some();
                    if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{return Err(changed().with_retained_progress(progress))}
                    self.proof_ready=ready;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(||changed().with_retained_progress(progress))?;
                    Ok(Some(progress))
                },
                WorkbookCommitStage::CommitSources=>{
                    let document=self.source.document.borrow()?;let workbook=self.workbook.as_ref().ok_or_else(changed)?;let proof=self.proof.as_ref().ok_or_else(changed)?;
                    let (part,projection)=workbook.project(snapshot,effect).result?.ok_or_else(changed)?;
                    let bound=proof.bind(snapshot,diff,document,&part,effect).result.map_err(|error|{let progress=error.retained_progress().saturating_add(projection);error.with_retained_progress(progress)})?.ok_or_else(||changed().with_retained_progress(projection))?;
                    let progress=projection.checked_add(bound.progress)?;
                    let turn=if self.source_stage==0{WorksheetCommitSources::receive(&bound,&mut self.sources,effect)}else{self.sources.as_mut().ok_or_else(changed)?.admit(&bound,effect)};
                    let child=turn.result.map_err(|error|{let total=error.retained_progress().saturating_add(progress);error.with_retained_progress(total)})?.ok_or_else(||changed().with_retained_progress(progress))?;
                    let mut total=progress.checked_add(child)?;
                    if !effect.performed(1).map_err(|error|error.with_retained_progress(total))?{return Err(changed().with_retained_progress(total))}
                    self.source_stage+=1;total.copied_bytes=total.copied_bytes.checked_add(size_of::<u8>()).ok_or_else(||changed().with_retained_progress(total))?;
                    Ok(Some(total))
                },
                _=>Err(changed()),
            }
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// ✅ Reports a fully prepared original candidate before the independent Post gate.
    pub fn candidate_is_ready(&self)->bool { self.source_stage==3&&self.candidate.indexed_preparation_ready() }

    /// 👁 Lends the selected original/Post equality gate for preflight quotes.
    pub fn post_gate(&self)->&post_gate::WorkbookPostGate{&self.post_gate}
    /// 🧵 Lends the selected original/Post equality gate for preflight and retirement.
    pub fn post_gate_mut(&mut self)->&mut post_gate::WorkbookPostGate{&mut self.post_gate}
    /// 👁 Lends the selected workbook source for Post gate projections.
    pub fn workbook_source(&self)->Option<&StoreWorkbookSource>{self.workbook.as_ref()}
    /// 🧵 Lends disjoint Post gate and workbook source for native reply turns.
    pub fn post_gate_parts(&mut self)->Option<(&StoreWorkbookSource,&mut post_gate::WorkbookPostGate)>{
        Some((self.workbook.as_ref()?,&mut self.post_gate))
    }

    /// 📦 Lends the admitted original aliases and physical candidate as one matched pair.
    pub fn candidate_parts(&mut self)->Option<(&WorksheetCommitSources,&mut WorksheetCandidateFrontier)>{
        if self.stage()!=WorkbookCommitStage::Candidate{return None}Some((self.sources.as_ref()?,&mut self.candidate))
    }

    fn post_admitted(&self)->bool{self.post_flight.idle()&&self.post_gate.admitted()}

    /// 📏 Quotes indexed work and the physical exchange under the authenticated diff.
    pub fn commit_quote<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||self.source_stage!=3||!self.post_admitted()||!self.proof.as_ref().is_some_and(|proof|proof.matches_diff_for_quote(diff)){return Err(changed())}
        self.candidate.physical_commit_quote(self.sources.as_ref().ok_or_else(changed)?,body,maximum)
    }

    /// 🪪 Exposes native original birth and close-loan requirements for the selected child.
    pub fn commit_control(&self)->Result<(bool,bool),ValueError>{if !self.post_admitted(){return Err(changed())}self.candidate.physical_commit_control()}

    /// 👶 Advances the exact resident native original controller.
    pub fn commit_original_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !self.post_admitted(){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0})}
        self.candidate.physical_commit_original_birth(original,grant)
    }

    /// ⏭ Drives or recovers the actual indexed owner and tracked physical exchange.
    pub fn commit_into<'r,S:WorksheetChildrenStorage,D>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut S,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool,loan:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        if self.closing||self.source_stage!=3||!self.post_admitted()||!self.proof.as_ref().is_some_and(|proof|proof.matches_diff(diff,effect)){return Err(changed())}
        self.candidate.advance_physical_commit_into(self.sources.as_ref().ok_or_else(changed)?,original,post,body,maximum,effect,reply,recover,loan)
    }

    /// 📬 Quotes the exact original Post acknowledgement before the exchange.
    pub fn commit_post_quote(&self)->Option<(RetirementDemand,u64)>{self.candidate.commit_post_demand()}

    /// ⏳ Reports whether the physical exchange still owns an original Post receipt.
    pub fn post_pending(&self)->bool { self.candidate.commit_post_pending() }

    /// ✅ Settles or recovers the exact physical exchange receipt.
    pub fn acknowledge_post<S:WorksheetChildrenStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:&mut S,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,recover:bool)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let Some(sources)=self.sources.as_ref() else{return RetainedWorkOutcome{result:Err(changed()),work:0}};
        self.candidate.acknowledge_commit_post(sources,original,post,proof,effect,recover)
    }

    /// ✅ Reports only an applied candidate with its accepted original Post.
    pub fn accepted(&self)->bool { self.candidate.swap_is_accepted() }

    /// 📏 Quotes sealing this owner before closing any resident child.
    pub fn begin_close_demand()->RetirementDemand { RetirementDemand { copy_bytes:size_of::<bool>(),depth:1,..Default::default() } }

    /// 🛑 Seals admission while preserving pending native replies and physical Post custody.
    pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            if self.closing{return Ok(None)}
            if let Some(witness)=self.source.witness.as_ref(){if !witness.matches_issuer(effect)?{return Err(changed())}}
            let demand=Self::begin_close_demand();if !funded(effect,demand,1)?||!effect.performed(1)?{return Ok(None)}
            self.closing=true;Ok(Some(mark(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 🚦 Selects only the first child that may safely retire.
    pub fn close_stage(&self)->Option<WorkbookCloseStage> {
        if !self.closing{return None}
        Some(if !self.source.flight.idle()||!self.post_flight.idle(){WorkbookCloseStage::Pending}
        else if !self.candidate.terminal_is_empty(){WorkbookCloseStage::Candidate}
        else if !self.post_gate.terminal_is_empty(){WorkbookCloseStage::PostGate}
        else if self.sources.is_some()&&!self.sources_closing{WorkbookCloseStage::SourcesBegin}
        else if self.sources.as_ref().is_some_and(|source|!source.terminal_is_empty()){WorkbookCloseStage::SourcesRetirement}
        else if self.sources.is_some(){WorkbookCloseStage::SourcesFinish}
        else if self.proof.is_some(){WorkbookCloseStage::Proof}
        else if self.workbook.is_some(){WorkbookCloseStage::Workbook}
        else if !self.source.document.terminal_is_empty(){WorkbookCloseStage::Document}
        else if self.source.witness.is_some(){WorkbookCloseStage::Witness}
        else{WorkbookCloseStage::Complete})
    }

    /// 📏 Quotes one local close stage; native children retain their own quotes.
    pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError> {
        match self.close_stage().ok_or_else(changed)? {
            WorkbookCloseStage::SourcesBegin=>{let mut d=WorksheetCommitSources::begin_close_demand();d.copy_bytes=d.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?;Ok((d,3))}
            WorkbookCloseStage::SourcesFinish=>Ok((RetirementDemand{copy_bytes:size_of::<Option<WorksheetCommitSources>>()+size_of::<u8>(),depth:1,..Default::default()},1)),
            WorkbookCloseStage::Proof=>{let mut d=WorkbookPhysicalProof::close_demand();d.copy_bytes=d.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?;Ok((d,2))}
            WorkbookCloseStage::Workbook=>{let mut d=self.workbook.as_ref().ok_or_else(changed)?.retire_demand();d.copy_bytes=d.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?;Ok((d,2))}
            WorkbookCloseStage::Witness=>Ok((semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_diff_source::SparseDiffModification::birth_demand(),2)),
            _=>Err(changed()),
        }
    }

    /// ♻ Retires one funded local child without losing native aliases or a pending Post.
    pub fn close_local(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            let (demand,work)=self.close_quote()?;if !funded(effect,demand,work)?{return Ok(None)}
            let stage=self.close_stage().ok_or_else(changed)?;
            let mut progress=match stage{
                WorkbookCloseStage::SourcesBegin=>{let p=self.sources.as_mut().ok_or_else(changed)?.begin_close(effect).result?.ok_or_else(changed)?;self.sources_closing=true;p},
                WorkbookCloseStage::SourcesFinish=>{
                    let owner=self.sources.as_mut().ok_or_else(changed)?;owner.retirement(effect)?;
                    if !owner.terminal_is_empty(){return Err(changed())}
                    if !effect.performed(1)?{return Ok(None)}self.sources=None;self.source_stage=0;mark(demand)
                },
                WorkbookCloseStage::Proof=>{let p=WorkbookPhysicalProof::close(&mut self.proof,effect).result?.ok_or_else(changed)?;self.proof_ready=false;p},
                WorkbookCloseStage::Workbook=>{let p=StoreWorkbookSource::retire(&mut self.workbook,effect).result?.ok_or_else(changed)?;self.workbook_ready=false;p},
                WorkbookCloseStage::Witness=>semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_diff_source::SparseDiffModification::retire(&mut self.source.witness,effect).result?.ok_or_else(changed)?,
                _=>return Err(changed()),
            };
            if matches!(stage,WorkbookCloseStage::SourcesBegin|WorkbookCloseStage::Proof|WorkbookCloseStage::Workbook) {
                if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{return Err(changed().with_retained_progress(progress))}
                progress.copied_bytes=demand.copy_bytes;
            }
            Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// ♻ Lends the candidate and exact source aliases for tracked Post recovery and retirement.
    pub fn candidate_for_close(&mut self)->Option<(&WorksheetCommitSources,&mut WorksheetCandidateFrontier)>{
        if self.close_stage()!=Some(WorkbookCloseStage::Candidate){return None}Some((self.sources.as_ref()?,&mut self.candidate))
    }

    /// ♻ Lends the exact alias owner only at its ordered native-retirement stage.
    pub fn sources_for_close(&mut self)->Option<&mut WorksheetCommitSources>{
        if self.close_stage()!=Some(WorkbookCloseStage::SourcesRetirement){return None}self.sources.as_mut()
    }

    /// ♻ Lends the original document frontier only after dependent owners retire.
    pub fn document_for_close(&mut self)->Option<&mut SparseDiffSourceFrontier>{
        if self.close_stage()!=Some(WorkbookCloseStage::Document){return None}Some(&mut self.source)
    }
}

fn mark(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn combine(mut a:RetirementDemand,b:RetirementDemand)->Result<RetirementDemand,ValueError>{
    a.copy_bytes=a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(changed)?;
    a.capacity_bytes=a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(changed)?;
    a.release_bytes=a.release_bytes.checked_add(b.release_bytes).ok_or_else(changed)?;
    a.depth=a.depth.max(b.depth);Ok(a)
}
fn funded(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn changed()->ValueError{ValueError::invariant("workbook physical commit state changed")}

#[cfg(test)]
mod size_law{
    use super::*;
    /// 📏️ A native move quotes `2*size+1`, so the owner must stay within half of the 4096 byte caller body.
    #[test]
    fn the_workbook_physical_commit_move_quote_stays_within_the_caller_body(){
        let owner=WorkbookPhysicalCommit::default();
        let fields=[("source",std::mem::size_of_val(&owner.source)),("workbook",std::mem::size_of_val(&owner.workbook)),("proof",std::mem::size_of_val(&owner.proof)),("sources",std::mem::size_of_val(&owner.sources)),("candidate",std::mem::size_of_val(&owner.candidate)),("post_gate",std::mem::size_of_val(&owner.post_gate)),("post_flight",std::mem::size_of_val(&owner.post_flight))];
        eprintln!("workbook physical commit {} bytes: {fields:?}",size_of::<WorkbookPhysicalCommit>());
        let quote=2*size_of::<WorkbookPhysicalCommit>()+1;
        assert!(quote<=4096,"the move quote {quote} exceeds the 4096 byte body; field sizes {fields:?}");
        std::mem::forget(owner);
    }
}
