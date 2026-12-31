//! 🌳️ Retained, source-relative PSD primary layer and channel planning.
use semio_s_artifact_stdio_psd::{PsdError, PsdHeader, PsdOwnedAdmission, PsdSourceLayerRecord, PsdSourceSpan, PsdVersion};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

const PAGE_SIZE: usize = 128;
fn page_count(items: usize) -> usize { items / PAGE_SIZE + if items % PAGE_SIZE == 0 { 0 } else { 1 } }

/// 🧱️ One original layer record and its range in the channel plan.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdPlannedLayer { pub record: PsdSourceLayerRecord, pub channels_start: usize, pub channels_end: usize }
/// 📎️ One encoded channel and its exact original source span.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdPlannedChannel { pub id: i16, pub span: PsdSourceSpan }
/// 📊️ Bounded document planning progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdDocumentPlanProgress { pub phase: u8, pub layers: usize, pub channels: usize, pub done: bool }
/// 📦️ A complete source-owned primary layer-info channel plan.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdDocumentPlan { source: PsdOwnedAdmission, layers: Vec<Vec<PsdPlannedLayer>>, channels: Vec<Vec<PsdPlannedChannel>>, layer_count: usize, channel_count: usize, channel_start: usize, channel_end: usize }
impl PsdDocumentPlan {
    /// 🗃️ Borrows the original bytes shared by every planned span.
    pub fn source_bytes(&self) -> &[u8] { self.source.bytes() }
    /// 🛡️ Checks the supported document-level metadata scope.
    pub fn validate_editable_scope(&self) -> Result<(),PsdError> { self.source.validate_editable_scope() }
    /// 🪪️ Returns the validated original image header.
    pub fn header(&self) -> PsdHeader { self.source.header() }
    /// 📚️ Iterates the validated original layer order.
    pub fn layers(&self) -> impl Iterator<Item=&PsdPlannedLayer> { self.layers.iter().flat_map(|page| page.iter()) }
    /// 🧵️ Iterates the validated original channel order.
    pub fn channels(&self) -> impl Iterator<Item=&PsdPlannedChannel> { self.channels.iter().flat_map(|page| page.iter()) }
    /// 🧮️ Returns the number of planned layers.
    pub fn layer_count(&self) -> usize { self.layer_count }
    /// 📊️ Returns the number of planned channels.
    pub fn channel_count(&self) -> usize { self.channel_count }
    /// 🔢️ Borrows one layer in constant time by source-order index.
    pub fn layer(&self,index:usize) -> Option<&PsdPlannedLayer> { self.layers.get(index/PAGE_SIZE)?.get(index%PAGE_SIZE) }
    /// 🎚️ Borrows one channel in constant time by source-order index.
    pub fn channel(&self,index:usize) -> Option<&PsdPlannedChannel> { self.channels.get(index/PAGE_SIZE)?.get(index%PAGE_SIZE) }
    /// 📐️ Reports the full original encoded channel extent.
    pub fn channel_extent(&self) -> (usize,usize) { (self.channel_start,self.channel_end) }
}
/// 🌳️ One original source, its ordered primary records and their channel extents.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdDocumentPlanJob {
    source: Option<PsdOwnedAdmission>, layers: Vec<Vec<PsdPlannedLayer>>, channels: Vec<Vec<PsdPlannedChannel>>,
    count: usize, layer_count: usize, total_channels: usize, channel_count: usize, layer: usize, entry: usize, data_start: usize, data_at: usize, end: usize,
    maximum_metadata_bytes: usize, retained_metadata_bytes: usize, phase: u8, faulted: bool, cancelled: bool, failure: Option<ValueError>,
    last_items: usize, last_copy: usize, last_capacity: usize,
}
impl PsdDocumentPlanJob {
    /// 🎟️ Takes one framed, unconsumed source without allocating.
    pub fn new(source: PsdOwnedAdmission, maximum_metadata_bytes: usize) -> Result<Self, (PsdError, PsdOwnedAdmission)> {
        if !source.editable_layer_source_ready() { return Err((PsdError::Malformed("unready editable layer source"),source)) }
        let Some((at,end,count,read)) = source.layer_record_position() else { return Err((PsdError::Malformed("unframed layer records"),source)) };
        if read != 0 { return Err((PsdError::Malformed("consumed layer records"),source)) }
        let Some(bytes) = count.checked_mul(size_of::<PsdPlannedLayer>()) else { return Err((PsdError::Malformed("layer metadata extent"),source)) };
        if bytes > maximum_metadata_bytes { return Err((PsdError::Limit { what: "layer metadata bytes", requested: bytes as u64, limit: maximum_metadata_bytes as u64 },source)) }
        Ok(Self { source:Some(source), layers:Vec::new(), channels:Vec::new(), count, layer_count:0, total_channels:0, channel_count:0, layer:0, entry:0, data_start:at, data_at:at, end, maximum_metadata_bytes, retained_metadata_bytes:0, phase:0, faulted:false, cancelled:false, failure:None, last_items:0, last_copy:0, last_capacity:0 })
    }
    /// 🧷️ Borrows the one original allocation.
    pub fn source_bytes(&self) -> &[u8] { self.source.as_ref().map_or(&[],PsdOwnedAdmission::bytes) }
    /// 📋️ Iterates the ordered, private records.
    pub fn layers(&self) -> impl Iterator<Item=&PsdPlannedLayer> { self.layers.iter().flat_map(|page| page.iter()) }
    /// 🪢️ Iterates the ordered, private channel extents.
    pub fn channels(&self) -> impl Iterator<Item=&PsdPlannedChannel> { self.channels.iter().flat_map(|page| page.iter()) }
    /// 📏️ Reports the channel-data extent discovered by the record pass.
    pub fn channel_extent(&self) -> (usize,usize) { (self.data_start,self.data_at) }
    /// 🚦️ Reports the current bounded action.
    pub fn progress(&self) -> PsdDocumentPlanProgress { PsdDocumentPlanProgress { phase:self.phase, layers:self.layer_count, channels:self.channel_count, done:self.phase==4 && !self.faulted && !self.cancelled } }
    fn layer_page_needed(&self) -> bool { self.layer_count<self.count && self.layers.len()==self.layer_count/PAGE_SIZE }
    fn channel_page_needed(&self) -> bool { self.channel_count<self.total_channels && self.channels.len()==self.channel_count/PAGE_SIZE }
    fn layer_at(&self,index:usize) -> Option<&PsdPlannedLayer> { self.layers.get(index/PAGE_SIZE)?.get(index%PAGE_SIZE) }
    /// 🧮️ Quotes the work needed for the next indivisible action.
    pub fn next_work_units(&self) -> u64 { if self.faulted || self.cancelled || self.phase>=4 { 0 } else if self.phase==1 && self.layer_count<self.count && !self.layer_page_needed() { 1+59*59 } else { 1 } }
    /// ⛽️ Quotes the next allocation or record/channel action.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.faulted || self.cancelled || self.phase>=4 { return Default::default() }
        let (copy_bytes,capacity_bytes) = match self.phase {
            0 => (size_of::<Vec<Vec<PsdPlannedLayer>>>(),page_count(self.count)*size_of::<Vec<PsdPlannedLayer>>()),
            1 if self.layer_page_needed() => (size_of::<Vec<PsdPlannedLayer>>(),(self.count-self.layer_count).min(PAGE_SIZE)*size_of::<PsdPlannedLayer>()),
            1 => (size_of::<PsdOwnedAdmission>()+size_of::<PsdPlannedLayer>()+16,0),
            2 => (size_of::<Vec<Vec<PsdPlannedChannel>>>(),page_count(self.total_channels)*size_of::<Vec<PsdPlannedChannel>>()),
            3 if self.layer_at(self.layer).is_some_and(|layer| self.entry<layer.channels_end-layer.channels_start) && self.channel_page_needed() => (size_of::<Vec<PsdPlannedChannel>>(),(self.total_channels-self.channel_count).min(PAGE_SIZE)*size_of::<PsdPlannedChannel>()),
            3 => (size_of::<PsdPlannedChannel>()+10,0), _ => (0,0),
        };
        RetirementDemand { copy_bytes,capacity_bytes,depth:2,..Default::default() }
    }
    /// 🧾️ Reports the most recent paid action including failed allocation receipts.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { RetainedCloneProgress { copied_items:self.last_items,copied_bytes:self.last_copy,retained_capacity_bytes:self.last_capacity,..Default::default() } }
    fn settle_allocation(&mut self,effect:&mut RetainedAllocationEffect<'_>,grant:usize,capacity:usize) -> Result<(),PsdError> {
        self.last_capacity=capacity; if capacity!=0 { *effect.actual()=Some(capacity); }
        self.retained_metadata_bytes=self.retained_metadata_bytes.checked_add(capacity).ok_or(PsdError::Malformed("document metadata extent"))?;
        if capacity>grant || self.retained_metadata_bytes>self.maximum_metadata_bytes { return Err(PsdError::Limit { what:"document metadata capacity",requested:self.retained_metadata_bytes as u64,limit:self.maximum_metadata_bytes.min(grant.saturating_add(self.retained_metadata_bytes.saturating_sub(capacity))) as u64 }) }
        Ok(())
    }
    /// ▶️ Performs one paid allocation, record or channel action.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>) -> Result<(PsdDocumentPlanProgress,RetainedCloneProgress),PsdError> { self.advance_while(effect,&mut || true) }
    /// ⏱️ Stops before the next bounded action when the caller checkpoint closes.
    pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<'_>,keep_going:&mut dyn FnMut()->bool) -> Result<(PsdDocumentPlanProgress,RetainedCloneProgress),PsdError> {
        self.last_items=0;self.last_copy=0;self.last_capacity=0;
        if self.cancelled { return Err(PsdError::Cancelled) }
        if self.faulted { return Err(PsdError::Malformed("document plan owner")) }
        if self.phase>=4 || !keep_going() { return Ok((self.progress(),self.last_turn_progress())) }
        let demand=self.next_demand();let grant=effect.grant();let work=self.next_work_units();
        let remaining=match effect.remaining_work_units() { Ok(value)=>value,Err(error)=>{self.failure=Some(error);self.faulted=true;return Err(PsdError::Malformed("document plan work receipt"))} };
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) || remaining<work || (demand.capacity_bytes!=0 && effect.actual().is_some()) { return Ok((self.progress(),self.last_turn_progress())) }
        match effect.performed(work) { Ok(true)=>{},Ok(false)=>return Ok((self.progress(),self.last_turn_progress())),Err(error)=>{self.failure=Some(error);self.faulted=true;return Err(PsdError::Malformed("document plan work receipt"))} }
        self.last_items=1;self.last_copy=demand.copy_bytes;
        let result:Result<(),PsdError>=(|| { match self.phase {
            0 => { let n=page_count(self.count);self.layers.try_reserve_exact(n).map_err(|_|PsdError::Limit { what:"layer page table memory",requested:demand.capacity_bytes as u64,limit:0 })?;let capacity=self.layers.capacity()*size_of::<Vec<PsdPlannedLayer>>();self.settle_allocation(effect,grant.maximum_capacity_bytes,capacity)?;self.phase=1; },
            1 if self.layer_page_needed() => { let n=(self.count-self.layer_count).min(PAGE_SIZE);let mut page=Vec::<PsdPlannedLayer>::new();page.try_reserve_exact(n).map_err(|_|PsdError::Limit { what:"layer page memory",requested:demand.capacity_bytes as u64,limit:0 })?;let capacity=page.capacity()*size_of::<PsdPlannedLayer>();self.layers.push(page);self.settle_allocation(effect,grant.maximum_capacity_bytes,capacity)?; },
            1 => { if self.layer_count==self.count { let (at,end,_,_)=self.source.as_ref().unwrap().layer_record_position().ok_or(PsdError::Malformed("layer cursor"))?;self.data_start=at;self.data_at=at;self.end=end;self.phase=2; } else { let record=self.source.as_mut().unwrap().advance_layer_record(1).map_err(|failure|failure.error)?.record.ok_or(PsdError::Malformed("layer record"))?;let width=if self.source.as_ref().unwrap().header().version==PsdVersion::Psb { 10 } else { 6 };let count=(record.channels.end-record.channels.start)/width;let start=self.total_channels;self.total_channels=self.total_channels.checked_add(count).ok_or(PsdError::Malformed("channel count"))?;self.layers.last_mut().unwrap().push(PsdPlannedLayer { record,channels_start:start,channels_end:self.total_channels });self.layer_count+=1; } },
            2 => { let n=page_count(self.total_channels);self.channels.try_reserve_exact(n).map_err(|_|PsdError::Limit { what:"channel page table memory",requested:demand.capacity_bytes as u64,limit:0 })?;let capacity=self.channels.capacity()*size_of::<Vec<PsdPlannedChannel>>();self.settle_allocation(effect,grant.maximum_capacity_bytes,capacity)?;self.phase=3; },
            3 => {
                if self.layer==self.layer_count { if self.data_at>self.end || self.end-self.data_at>3 || self.source.as_ref().unwrap().bytes()[self.data_at..self.end].iter().any(|byte|*byte!=0) { return Err(PsdError::Malformed("layer channel extent")) } self.phase=4; }
                else { let layer=self.layer_at(self.layer).ok_or(PsdError::Malformed("layer page"))?;let entries=layer.channels_end-layer.channels_start;let table=layer.record.channels;
                    if self.entry==entries { self.layer+=1;self.entry=0; }
                    else if self.channel_page_needed() { let n=(self.total_channels-self.channel_count).min(PAGE_SIZE);let mut page=Vec::<PsdPlannedChannel>::new();page.try_reserve_exact(n).map_err(|_|PsdError::Limit { what:"channel page memory",requested:demand.capacity_bytes as u64,limit:0 })?;let capacity=page.capacity()*size_of::<PsdPlannedChannel>();self.channels.push(page);self.settle_allocation(effect,grant.maximum_capacity_bytes,capacity)?; }
                    else { let width=if self.source.as_ref().unwrap().header().version==PsdVersion::Psb { 10 } else { 6 };let at=table.start+self.entry*width;let row=&self.source.as_ref().unwrap().bytes()[at..at+width];let id=i16::from_be_bytes([row[0],row[1]]);let length=row[2..].iter().fold(0_u64,|n,b|(n<<8)|u64::from(*b));let length=usize::try_from(length).map_err(|_|PsdError::Malformed("layer channel extent"))?;if length<2 { return Err(PsdError::Truncated("layer channel compression")) }let end=self.data_at.checked_add(length).filter(|end|*end<=self.end).ok_or(PsdError::Truncated("layer channel"))?;self.channels.last_mut().unwrap().push(PsdPlannedChannel { id,span:PsdSourceSpan { start:self.data_at,end } });self.data_at=end;self.entry+=1;self.channel_count+=1; } }
            }, _ => return Err(PsdError::Malformed("document plan phase")),
        } Ok(()) })();
        if let Err(error)=result { self.faulted=true;return Err(error) }
        Ok((self.progress(),self.last_turn_progress()))
    }
    /// 📤️ Moves the complete source and plan once under the original movement grant.
    pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>) -> Result<Option<(PsdDocumentPlan,RetainedCloneProgress)>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }
        if !self.progress().done { return Err(PsdError::Malformed("incomplete document plan")) }
        let copy=size_of::<PsdDocumentPlan>();let grant=effect.grant();if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_depth==0 { return Ok(None) }
        let remaining=match effect.remaining_work_units() { Ok(value)=>value,Err(error)=>{self.failure=Some(error);self.faulted=true;return Err(PsdError::Malformed("document plan work receipt"))} };if remaining==0 { return Ok(None) }
        match effect.performed(1) { Ok(true)=>{},Ok(false)=>return Ok(None),Err(error)=>{self.failure=Some(error);self.faulted=true;return Err(PsdError::Malformed("document plan work receipt"))} }
        let plan=PsdDocumentPlan { source:self.source.take().unwrap(),layers:std::mem::take(&mut self.layers),channels:std::mem::take(&mut self.channels),layer_count:self.layer_count,channel_count:self.channel_count,channel_start:self.data_start,channel_end:self.data_at };self.phase=5;self.layer_count=0;self.channel_count=0;
        Ok(Some((plan,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() })))
    }
    /// 🛑️ Cancels the original source and retains the private plan for controlled close.
    pub fn cancel(&mut self) { if let Some(source)=self.source.as_mut() { source.cancel(); }self.cancelled=true; }
}
#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
