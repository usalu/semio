//! 📋️ Paid, source-bound admission of an editable PSD document.
use semio_s_artifact_stdio_psd::{PsdError,PsdOwnedAdmission};
use semio_s_artifact_stdio_psd_document_plan::{PsdDocumentPlan,PsdDocumentPlanJob};
use semio_s_artifact_stdio_psd_document_pixels::{PsdLayerKind,PsdRgb8DocumentCursor,PsdSemanticCursor,PsdSemanticLayer,PsdValidatedPlan};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

const PAGE:usize=128;
/// ⚙️ Resource ceilings for editable admission and later plane materialization.
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub struct RasterPsdEditableLimits { pub metadata_bytes:usize,pub decoded_bytes:usize,pub depth:usize,pub name_units:usize }
/// 🚫️ Refusal retains all original source and private partial work in the admission owner.
#[derive(Debug)]
pub enum RasterPsdEditableError { Codec(PsdError),Authority(ValueError),Stopped }
impl From<PsdError> for RasterPsdEditableError { fn from(value:PsdError)->Self { Self::Codec(value) } }
/// 🖼️ A validated, source-bound pixel cursor and its original ordered semantic events.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdEditableDocument { pub cursor:PsdRgb8DocumentCursor, events:Vec<Vec<PsdSemanticLayer>>, count:usize, assets:usize }
impl RasterPsdEditableDocument {
    /// 🔢️ Reports the number of source records.
    pub fn len(&self)->usize { self.count }
    /// 🧮️ Counts distinct pixel and mask assets from the validated layer records before decoding.
    pub fn required_asset_count(&self) -> usize { self.assets }
    /// 🔎️ Borrows the semantic proof at its original record ordinal.
    pub fn event(&self,index:usize)->Option<&PsdSemanticLayer> { if index>=self.count {None}else{self.events.get(index/PAGE)?.get(index%PAGE)} }
    /// 🧩️ Borrows a proof and the matching cursor together.
    pub fn event_and_cursor(&mut self,index:usize)->Option<(&PsdSemanticLayer,&mut PsdRgb8DocumentCursor)> { if index>=self.count {return None}let event=self.events.get(index/PAGE)?.get(index%PAGE)?;Some((event,&mut self.cursor)) }
    /// 📎️ Borrows the exact input retained by the decoder.
    pub fn source_bytes(&self)->&[u8] { self.cursor.source_bytes() }
}
/// 📊️ Reports admission without publishing any private event.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RasterPsdEditableProgress { pub phase:u8,pub records:usize,pub done:bool }
/// 🧵️ Holds one admitted source and its private planning and validation work.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdEditableAdmission {
    planner:Option<PsdDocumentPlanJob>,plan:Option<PsdDocumentPlan>,semantic:Option<PsdSemanticCursor>,validated:Option<PsdValidatedPlan>,cursor:Option<PsdRgb8DocumentCursor>,
    events:Vec<Vec<PsdSemanticLayer>>,count:usize,records:usize,assets:usize,event_capacity:usize,limits:RasterPsdEditableLimits,phase:u8,stopped:bool,faulted:bool,
}
impl RasterPsdEditableAdmission {
    /// 📏️ Quotes fixed construction movement before transferring the original source.
    pub fn construction_copy_bytes()->usize { size_of::<Self>()+size_of::<PsdOwnedAdmission>() }
    /// 📦️ Receives the exact source already framed by RasterPsdSourceWork.
    pub fn new(source:PsdOwnedAdmission,records:usize,limits:RasterPsdEditableLimits)->Result<Self,(PsdError,PsdOwnedAdmission)> {
        let planner=PsdDocumentPlanJob::new(source,limits.metadata_bytes)?;Ok(Self {planner:Some(planner),plan:None,semantic:None,validated:None,cursor:None,events:Vec::new(),count:0,records,assets:0,event_capacity:0,limits,phase:0,stopped:false,faulted:false})
    }
    /// 📎️ Borrows the original bytes at every private stage.
    pub fn source_bytes(&self)->&[u8] { if let Some(v)=&self.cursor {v.source_bytes()}else if let Some(v)=&self.validated {v.source_bytes()}else if let Some(v)=&self.semantic {let s=v.source_bytes();if !s.is_empty(){s}else if let Some(v)=&self.plan{v.source_bytes()}else{self.planner.as_ref().map_or(&[],PsdDocumentPlanJob::source_bytes)}}else if let Some(v)=&self.plan {v.source_bytes()}else{self.planner.as_ref().map_or(&[],PsdDocumentPlanJob::source_bytes)} }
    /// 📊️ Reports the private stage and number of retained event proofs.
    pub fn progress(&self)->RasterPsdEditableProgress { RasterPsdEditableProgress {phase:self.phase,records:self.count,done:self.phase==5&&!self.stopped&&!self.faulted} }
    fn page_count(&self)->usize { self.records.saturating_add(PAGE-1)/PAGE }
    fn event_page_needed(&self)->bool { self.count<PAGE.saturating_mul(self.page_count()) && (self.events.is_empty() || self.events.last().is_some_and(|p|p.len()==PAGE)) }
    /// ⛽️ Quotes the next action including retained event page allocation.
    pub fn next_demand(&self)->RetirementDemand {
        if self.stopped||self.faulted||self.phase>=5 {return Default::default()}
        match self.phase {
            0 if !self.planner.as_ref().unwrap().progress().done=>{let mut d=self.planner.as_ref().unwrap().next_demand();d.depth=d.depth.saturating_add(1);d},
            0=>RetirementDemand {copy_bytes:size_of::<PsdDocumentPlan>(),depth:2,..Default::default()},
            1=>RetirementDemand {copy_bytes:size_of::<PsdDocumentPlan>()+size_of::<PsdSemanticCursor>(),depth:2,..Default::default()},
            2 if self.semantic.as_ref().unwrap().progress().ready && self.events.capacity()==0=>RetirementDemand {copy_bytes:size_of::<Vec<Vec<PsdSemanticLayer>>>(),capacity_bytes:self.page_count().saturating_mul(size_of::<Vec<PsdSemanticLayer>>()),depth:2,..Default::default()},
            2 if self.semantic.as_ref().unwrap().progress().ready && self.event_page_needed()=>RetirementDemand {copy_bytes:size_of::<Vec<PsdSemanticLayer>>(),capacity_bytes:PAGE.saturating_mul(size_of::<PsdSemanticLayer>()),depth:2,..Default::default()},
            2 if self.semantic.as_ref().unwrap().progress().ready=>RetirementDemand {copy_bytes:size_of::<PsdSemanticLayer>()*2,depth:2,..Default::default()},
            2 if self.semantic.as_ref().unwrap().progress().done=>RetirementDemand {copy_bytes:size_of::<PsdValidatedPlan>(),depth:2,..Default::default()},
            2=>{let mut d=self.semantic.as_ref().unwrap().next_demand();d.depth=d.depth.saturating_add(1);d},
            3=>RetirementDemand {copy_bytes:size_of::<PsdValidatedPlan>()+PsdRgb8DocumentCursor::construction_copy_bytes(),depth:2,..Default::default()},
            _=>Default::default()
        }
    }
    /// ⚙️ Quotes the minimum work required for the next turn.
    pub fn next_work_units(&self)->u64 { if self.stopped||self.faulted||self.phase>=5 {0}else if self.phase==0&&!self.planner.as_ref().unwrap().progress().done {self.planner.as_ref().unwrap().next_work_units()}else if self.phase==2 && self.semantic.as_ref().unwrap().progress().ready && self.events.capacity()!=0 && !self.event_page_needed() {2}else{1} }
    /// ▶️ Advances one paid planner, validator, allocation, or ownership transfer turn.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,RasterPsdEditableError> {
        if self.stopped||self.faulted {return Err(RasterPsdEditableError::Stopped)}if self.phase>=5 {return Ok(Default::default())}let d=self.next_demand();let g=effect.grant();let remaining=effect.remaining_work_units().map_err(RasterPsdEditableError::Authority)?;if g.maximum_items==0||remaining<self.next_work_units()||!retained_clone_grant_admits(g,d)||(d.capacity_bytes!=0&&effect.actual().is_some()) {return Ok(Default::default())}
        if self.phase==0&&!self.planner.as_ref().unwrap().progress().done {return self.planner.as_mut().unwrap().advance(effect).map(|(_,r)|r).map_err(|e|{self.faulted=true;e.into()})}
        if self.phase==0 {if let Some((v,r))=self.planner.as_mut().unwrap().take_result(effect)? {if v.layer_count()!=self.records {self.plan=Some(v);self.faulted=true;return Err(PsdError::Malformed("PSD record count changed").into())}self.plan=Some(v);self.phase=1;return Ok(r)}return Ok(Default::default())}
        if self.phase==2 {let progress=self.semantic.as_ref().unwrap().progress();if !progress.ready&&!progress.done {return self.semantic.as_mut().unwrap().advance(effect).map(|(_,r)|r).map_err(|e|{self.faulted=true;e.into()})}if progress.done {if self.count!=self.records {self.faulted=true;return Err(PsdError::Malformed("PSD semantic record count").into())}if let Some((v,r))=self.semantic.as_mut().unwrap().take_validated(effect)? {self.validated=Some(v);self.phase=3;return Ok(r)}return Ok(Default::default())}}
        if self.phase==2 && self.semantic.as_ref().unwrap().progress().ready && self.events.capacity()!=0 && !self.event_page_needed() {
            if g.maximum_items<2 {return Ok(Default::default())}
            if let Some((event,mut receipt))=self.semantic.as_mut().unwrap().take_layer(effect)? {if event.index()!=self.count {self.events.last_mut().unwrap().push(event);self.faulted=true;return Err(PsdError::Malformed("semantic event ordinal").into())}if event.kind()==PsdLayerKind::Pixel { self.assets+=1+usize::from(event.mask().is_some()); }self.events.last_mut().unwrap().push(event);self.count+=1;if !effect.performed(1).map_err(RasterPsdEditableError::Authority)? {self.faulted=true;return Err(PsdError::Malformed("semantic event work receipt").into())}receipt.copied_items+=1;receipt.copied_bytes+=size_of::<PsdSemanticLayer>();return Ok(receipt)}return Ok(Default::default())
        }
        if !effect.performed(1).map_err(RasterPsdEditableError::Authority)? {return Ok(Default::default())}
        let mut r=RetainedCloneProgress {copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
        match self.phase {
            1=>{let plan=self.plan.take().unwrap();match PsdSemanticCursor::new(plan,self.limits.depth,self.limits.name_units) {Ok(v)=>{self.semantic=Some(v);self.phase=2},Err((e,v))=>{self.plan=Some(v);self.faulted=true;return Err(e.into())}}},
            2 if self.events.capacity()==0=>{if d.capacity_bytes>self.limits.metadata_bytes {self.faulted=true;return Err(PsdError::Limit {what:"semantic event capacity",requested:d.capacity_bytes as u64,limit:self.limits.metadata_bytes as u64}.into())}self.events.try_reserve_exact(self.page_count()).map_err(|_|RasterPsdEditableError::Codec(PsdError::Malformed("semantic event allocation")))?;r.retained_capacity_bytes=self.events.capacity()*size_of::<Vec<PsdSemanticLayer>>();*effect.actual()=Some(r.retained_capacity_bytes);self.event_capacity=r.retained_capacity_bytes;},
            2 if self.event_page_needed()=>{let total=self.event_capacity.checked_add(d.capacity_bytes).ok_or(PsdError::Malformed("semantic event extent"))?;if total>self.limits.metadata_bytes {self.faulted=true;return Err(PsdError::Limit {what:"semantic event capacity",requested:total as u64,limit:self.limits.metadata_bytes as u64}.into())}let mut page=Vec::new();page.try_reserve_exact(PAGE).map_err(|_|RasterPsdEditableError::Codec(PsdError::Malformed("semantic event page allocation")))?;r.retained_capacity_bytes=page.capacity()*size_of::<PsdSemanticLayer>();*effect.actual()=Some(r.retained_capacity_bytes);self.event_capacity+=r.retained_capacity_bytes;self.events.push(page);},
            2=>{self.faulted=true;return Err(PsdError::Malformed("semantic event transfer phase").into())},
            3=>{let v=self.validated.take().unwrap();match PsdRgb8DocumentCursor::new_validated(v,self.limits.decoded_bytes) {Ok(cursor)=>{self.cursor=Some(cursor);self.phase=5},Err((e,v))=>{self.validated=Some(v);self.faulted=true;return Err(e.into())}}},_=>return Err(PsdError::Malformed("editable admission phase").into())
        }
        if r.retained_capacity_bytes>g.maximum_capacity_bytes||self.event_capacity>self.limits.metadata_bytes {self.faulted=true;return Err(PsdError::Limit {what:"semantic event capacity",requested:self.event_capacity as u64,limit:self.limits.metadata_bytes as u64}.into())}Ok(r)
    }
    /// 🛑️ Cancels without publishing partial semantic events.
    pub fn cancel(&mut self) {self.stopped=true;if let Some(v)=&mut self.planner {v.cancel()}if let Some(v)=&mut self.semantic {v.cancel()}}
    /// 📤️ Moves the complete source-bound decoder and events under a movement grant.
    pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(RasterPsdEditableDocument,RetainedCloneProgress)>,RasterPsdEditableError> {
        if self.stopped||self.faulted||self.phase!=5 {return Err(RasterPsdEditableError::Stopped)}let n=size_of::<RasterPsdEditableDocument>();let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<n||g.maximum_depth<1||effect.remaining_work_units().map_err(RasterPsdEditableError::Authority)?==0 {return Ok(None)}if !effect.performed(1).map_err(RasterPsdEditableError::Authority)? {return Ok(None)}let out=RasterPsdEditableDocument {cursor:self.cursor.take().unwrap(),events:std::mem::take(&mut self.events),count:self.count,assets:self.assets};self.phase=6;Ok(Some((out,RetainedCloneProgress {copied_items:1,copied_bytes:n,..Default::default()})))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
