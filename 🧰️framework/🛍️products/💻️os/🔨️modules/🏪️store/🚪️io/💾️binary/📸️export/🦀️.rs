//! 📤️ Native snapshot export borrows authentic fields and retains only canonical codec state and final output pages.
use semio_framework_dsl_record::{BorrowedRecordSpec,native_encoding::FieldProjectionSource};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,close_original_effect_step};
use semio_framework_value::{RetirementDemand,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementPollExit,ValueError,ValueRefusalKind};
use semio_framework_value_persistent::list::{PagedListReleaseFailure,PagedListReleaseOutcome,PagedListReservationFailure,PagedListReservationOutcome};
use semio_framework_value_persistent::list::PagedList;
use semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
use super::ArtifactStoreSnapshot;
use pack::record::BorrowedPackDocumentCursor;
use std::mem::size_of;
type Pages=PagedList<u8,{isize::MAX as usize}>;
type Bytes=semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;
const HEADER:usize=64;
/// 📦️ Final-output bytes one codec action may stage before they are donated to the final pages.
const STAGE:usize=4096;
/// ⏱️ Codec events one owner action may batch; each is still one funded work unit, so the turn's own fuel bounds it too.
const EVENTS:usize=256;
/// 🧾️ Copy bytes one batched codec action may account on top of its first event's quote.
const BATCH_COPY:usize=65536;

/// 🧾️ Owns the exact canonical Pack bytes and digest from the same completed export.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalSnapshotPackOutput {
    bytes: Bytes,
    digest: [u8; 32],
}

impl OriginalSnapshotPackOutput {
    pub fn bytes(&self) -> &Bytes { &self.bytes }
    pub fn digest(&self) -> [u8; 32] { self.digest }
}

/// 🌰️ Owns the canonical Pack and the exact typed source used to encode it in the original job.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalEncodedArtifactGenesis<P: semio_framework_value::retirement::RetireOwned + Sync> {
    genesis: AdmittedArtifactGenesis<P>,
    source: OriginalSourceBinding,
}

impl<P: semio_framework_value::retirement::RetireOwned + Sync> OriginalEncodedArtifactGenesis<P> {
    pub fn genesis(&self) -> &AdmittedArtifactGenesis<P> { &self.genesis }
    pub fn matches_source(&self, cx: &StepContext<'_>) -> bool { self.source.matches(cx) }
    pub fn into_admitted(self) -> AdmittedArtifactGenesis<P> { self.genesis }
}
/// 🫳️ The concrete snapshot owner declares original borrowed fields, metadata and its static envelope identity together.
pub struct OriginalSnapshotPackView<'a>{pub source:&'a dyn FieldProjectionSource,pub spec:BorrowedRecordSpec,pub envelope:&'static str}
/// 🧳️ One initiating caller owns bounded canonical encoding, partial final bytes and cancellation through full closure.
pub struct OriginalSnapshotPackExport{binding:Option<OriginalSourceBinding>,decoder:(semio_framework_value::retained_clone::NativeAllocationIdentity,u64),epoch:u64,identity:usize,envelope:&'static str,cursor:BorrowedPackDocumentCursor,pages:Pages,digest:semio_framework_hash::Hasher,genesis_digest:Option<[u8;32]>,scratch:[u8;STAGE],pending:usize,offset:usize,prefix:usize,complete:bool,closing:bool}
fn invalid(text:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,text)}
fn page(error:semio_framework_value_persistent::list::PagedListError)->ValueError{invalid(error.reason)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes,..Default::default()}}
fn work(cx:&mut StepContext<'_>,d:RetirementDemand,extra_copy:usize,run:impl FnOnce(&StepContext<'_>,RetainedCloneGrant,&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>)->Result<bool,OriginalTurnFailure>{
 if cx.should_yield(){return Ok(false)}
 if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),d){return Ok(false)}
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes.saturating_add(extra_copy).min(cx.retained_grant().maximum_copy_bytes),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
 let Some((result,performed))=cx.with_original_effect(grant,|turn,effect|{let result=run(turn,grant,effect);match result{Ok(progress) if effect.performed_work()==0&&progress!=RetainedCloneProgress::default()=>match effect.performed(1){Ok(true)=>Ok(progress),Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot Pack export step exceeds its work ceiling")),Err(error)=>Err(error)},other=>other}})? else{return Ok(false)};
 let progress=match &result{Ok(progress)=>*progress,Err(error)=>error.retained_progress()};
 if performed==0&&matches!(&result,Ok(progress) if *progress==RetainedCloneProgress::default()){return Ok(false)}
 cx.consume_fuel(u64::try_from(performed.max(1)).unwrap_or(u64::MAX));cx.consume_retained(progress)?;result?;Ok(true)
}
impl OriginalSnapshotPackExport{
 pub fn capture_demands()->RetirementDemand{RetirementDemand{capacity_bytes:size_of::<Self>(),..fixed(size_of::<Self>()+size_of::<Option<Box<Self>>>())}}
 pub fn boxed_release_demands()->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),..fixed(size_of::<Option<Box<Self>>>())}}
 /// 🎟️ Captures the actual source address and external frontier without constructing a replacement snapshot.
 pub fn admit(view:OriginalSnapshotPackView<'_>,epoch:u64,maximum_pack_bytes:usize,cx:&mut StepContext<'_>,output:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{if output.is_some(){return Err(invalid("snapshot Pack export destination is occupied").into())}let prefix=semio_os_semio::declared_envelope_prefix_len(view.envelope,semio_os_semio::Component::Pack,1)?;let maximum=maximum_pack_bytes.checked_sub(prefix).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot Pack envelope exceeds the admitted output extent"))?;let decoder=cx.native_receiving_identity().ok_or_else(||invalid("snapshot Pack export requires its original decoder"))?;let binding=OriginalSourceBinding::borrow(cx);let d=Self::capture_demands();let mut made=None;let done=work(cx,d,0,|_,_,_|{made=Some(Box::new(Self{binding:Some(binding),decoder,epoch,identity:view.source.projection_identity(),envelope:view.envelope,cursor:BorrowedPackDocumentCursor::with_maximum_file_len(maximum),pages:Pages::empty(),digest:semio_framework_hash::Hasher::new(),genesis_digest:None,scratch:[0;STAGE],pending:0,offset:0,prefix:0,complete:false,closing:false}));Ok(progress(d))})?;if let Some(value)=made{*output=Some(value);}Ok(done)}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if self.binding.is_none_or(|binding|!binding.matches(cx))||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid("snapshot Pack export changed its original caller or decoder"))}Ok(())}
 pub fn ready(&self)->bool{self.binding.is_some()&&self.complete&&self.cursor.terminal_is_empty()&&self.offset==self.pending&&!self.closing}
 pub fn terminal_is_empty(&self)->bool{self.binding.is_none()&&self.cursor.terminal_is_empty()&&self.pages.terminal_is_empty()}
 /// 📏️ Quotes the next real allocation, bounded codec work, final byte donation or native close event.
 pub fn advance_demands(&self)->Result<RetirementDemand,ValueError>{if self.offset<self.pending{if !self.pages.has_reserved_slot(){return Ok(RetirementDemand{copy_bytes:self.pages.next_reserve_copy_byte_demand().map_err(page)?+HEADER,capacity_bytes:self.pages.next_allocation_bytes().map_err(page)?,depth:self.pages.next_reserve_depth_demand().map_err(page)?.max(1),release_bytes:0})}return Ok(fixed(HEADER+2*(self.pending-self.offset).min(STAGE).min(self.pages.capacity()-self.pages.len())))}let prefix=semio_os_semio::declared_envelope_prefix_len(self.envelope,semio_os_semio::Component::Pack,1)?;if self.prefix<prefix{return Ok(fixed(HEADER+(prefix-self.prefix).min(64)))}if self.complete{if self.cursor.terminal_is_empty(){return Ok(fixed(HEADER))}let d=self.cursor.retirement_demands()?;return Ok(RetirementDemand{copy_bytes:d.copy_bytes+HEADER,..d})}Ok(RetirementDemand{copy_bytes:self.cursor.next_copy_byte_demand()?+HEADER,capacity_bytes:self.cursor.next_capacity_byte_demand()?,depth:self.cursor.next_depth_demand()?,release_bytes:0})}
 /// 🪙️ Quotes the next document event against the currently borrowed source.
 pub fn advance_work_demand(&self,source:&dyn FieldProjectionSource)->Result<u64,ValueError>{
  if self.offset<self.pending||self.complete||self.prefix<semio_os_semio::declared_envelope_prefix_len(self.envelope,semio_os_semio::Component::Pack,1)?{Ok(1)}else{self.cursor.next_work_demand_with_source(source)}
 }
 /// ✍️ Reborrows only the unchanged original snapshot and emits canonical Pack bytes into paid final pages.
 pub fn advance(&mut self,view:OriginalSnapshotPackView<'_>,epoch:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if epoch!=self.epoch||view.source.projection_identity()!=self.identity||view.envelope!=self.envelope{return Err(invalid("snapshot Pack export changed its original frontier or fields").into())}if self.closing{return Err(invalid("closing snapshot Pack export cannot resume").into())}if self.ready(){return Ok(true)}if cx.is_cancelled(){return Ok(false)}let quoted_work=self.advance_work_demand(view.source)?;if cx.fuel_remaining()<quoted_work{return Ok(false)}let d=self.advance_demands()?;let batch=if self.offset<self.pending||self.complete||self.prefix<semio_os_semio::declared_envelope_prefix_len(self.envelope,semio_os_semio::Component::Pack,1)?{0}else{BATCH_COPY};work(cx,d,batch,|turn,grant,effect|{if effect.remaining_work_units()?<quoted_work{return Ok(Default::default())}if self.offset<self.pending{if !self.pages.has_reserved_slot(){let mut p=match self.pages.reserve_one_funded(&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-HEADER,..grant})).result{Ok(PagedListReservationOutcome::Ready(p))=>p,Ok(PagedListReservationOutcome::Denied)=>return Ok(Default::default()),Err(PagedListReservationFailure::Work(error))=>return Err(error),Err(PagedListReservationFailure::Allocation{error,..})=>return Err(page(error.refusal()).with_retained_progress(RetainedCloneProgress{retained_capacity_bytes:error.allocated_bytes,..Default::default()}))};p.copied_bytes+=HEADER;return Ok(p)}let count=(self.pending-self.offset).min(STAGE).min(self.pages.capacity()-self.pages.len()).min((grant.maximum_copy_bytes-HEADER)/2);let bytes=&self.scratch[self.offset..self.offset+count];if self.pages.extend_reserved_from_slice(bytes)!=count{return Err(invalid("snapshot Pack final page lost its reservation"))}self.digest.update(bytes);self.offset+=count;return Ok(progress(fixed(2*count+HEADER)))}let prefix=semio_os_semio::declared_envelope_prefix_len(self.envelope,semio_os_semio::Component::Pack,1)?;if self.prefix<prefix{let count=(prefix-self.prefix).min(64);for index in 0..count{self.scratch[index]=semio_os_semio::declared_binary_prefix_byte(self.envelope,semio_os_semio::Component::Pack,1,self.prefix+index)?.ok_or_else(||invalid("snapshot Pack envelope prefix disappeared"))?;}self.prefix+=count;self.pending=count;self.offset=0;return Ok(progress(d))}let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-HEADER,..grant};let step=if self.complete{self.cursor.close(&mut effect.nested(child))}else{self.cursor.advance_batch(view.source,view.spec,&mut self.scratch,&mut effect.nested(child),EVENTS,||turn.should_yield())};match step{Ok(step)=>{if !self.complete{self.pending=step.written_bytes;self.offset=0;self.complete=step.complete;}let mut p=step.progress;p.copied_items=1;p.copied_bytes+=HEADER;Ok(p)},Err(failure)=>{self.closing=true;let p=failure.reason.retained_progress();Err(failure.reason.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:p.copied_bytes+HEADER,..p}))}}})?;Ok(self.ready())}
 pub fn take_demands()->RetirementDemand{fixed(size_of::<Option<OriginalSnapshotPackOutput>>()+size_of::<semio_framework_hash::Hasher>()+HEADER)}
 /// 🫴️ Transfers the unique final byte owner only after every codec locator and compressor closes.
 pub fn take(&mut self,cx:&mut StepContext<'_>,output:&mut Option<OriginalSnapshotPackOutput>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.ready()||output.is_some(){return Err(invalid("snapshot Pack export is not ready for its unique destination").into())}let d=Self::take_demands();work(cx,d,0,|_,_,_|{*output=Some(OriginalSnapshotPackOutput{bytes:Bytes::from_retained_bytes(std::mem::replace(&mut self.pages,Pages::empty())),digest:*self.digest.finalize().as_bytes()});self.binding=None;Ok(progress(d))})}
 /// 📏️ Quotes the original typed owner and Pack pages moving together into their two final shared owners.
 pub fn take_genesis_demands<P>() -> Result<RetirementDemand, ValueError> {
    Self::genesis_transfer_demands::<P, AdmittedArtifactGenesis<P>>()
 }
 /// 📐️ Quotes either digest settlement or the original typed Pack transfer on its next turn.
 pub fn take_encoded_genesis_demands<P: semio_framework_value::retirement::RetireOwned + Sync>(&self) -> Result<RetirementDemand, ValueError> {
    if self.genesis_digest.is_none() { return Ok(Self::genesis_digest_demands()); }
    Self::genesis_transfer_demands::<P, OriginalEncodedArtifactGenesis<P>>()
 }

 fn genesis_digest_demands() -> RetirementDemand {
    fixed(size_of::<semio_framework_hash::Hasher>() + size_of::<Option<[u8; 32]>>() + HEADER)
 }

 fn genesis_transfer_demands<P, O>() -> Result<RetirementDemand, ValueError> {
    let birth = AdmittedArtifactGenesis::<P>::verified_pack_birth_demand()?;
    let copy_bytes = Self::take_demands().copy_bytes - size_of::<semio_framework_hash::Hasher>()
        + 2 * size_of::<Option<P>>() + size_of::<Option<O>>();
    Ok(RetirementDemand { copy_bytes, capacity_bytes: birth.capacity_bytes, depth: birth.depth, ..Default::default() })
 }
 /// 🌱️ Seals the digest before moving the original snapshot and Pack pages under a separate funded grant.
 pub fn take_genesis<P: ArtifactStoreSnapshot>(
    &mut self, snapshot: &mut Option<P>, epoch: u64,
    output: &mut Option<AdmittedArtifactGenesis<P>>, cx: &mut StepContext<'_>,
 ) -> Result<bool, OriginalTurnFailure> {
    self.transfer_genesis(snapshot, epoch, output, cx, |genesis, _| genesis)
 }

 /// 🍃️ Preserves the original Source binding with the verified export for a locally generated member.
 pub fn take_encoded_genesis<P: ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Sync>(
    &mut self, snapshot: &mut Option<P>, epoch: u64,
    output: &mut Option<OriginalEncodedArtifactGenesis<P>>, cx: &mut StepContext<'_>,
 ) -> Result<bool, OriginalTurnFailure> {
    self.transfer_genesis(snapshot, epoch, output, cx, |genesis, source| OriginalEncodedArtifactGenesis { genesis, source })
 }

 fn transfer_genesis<P: ArtifactStoreSnapshot, O>(
    &mut self, snapshot: &mut Option<P>, epoch: u64, output: &mut Option<O>, cx: &mut StepContext<'_>,
    carry: impl FnOnce(AdmittedArtifactGenesis<P>, OriginalSourceBinding) -> O,
 ) -> Result<bool, OriginalTurnFailure> {
    self.validate(cx)?;
    if !self.ready() || output.is_some() {
        return Err(invalid("snapshot Pack genesis is not ready for its unique destination").into());
    }
    let view = snapshot.as_ref().and_then(ArtifactStoreSnapshot::native_pack_source)
        .ok_or_else(|| invalid("snapshot Pack genesis lost its original authored snapshot"))?;
    if epoch != self.epoch || view.source.projection_identity() != self.identity || view.envelope != self.envelope {
        return Err(invalid("snapshot Pack genesis changed its original frontier or fields").into());
    }
    if cx.is_cancelled() { return Ok(false); }
    let Some(digest) = self.genesis_digest else {
        let demand = Self::genesis_digest_demands();
        work(cx, demand, 0, |_, _, effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
            self.genesis_digest = Some(*self.digest.finalize().as_bytes());
            Ok(progress(demand))
        })?;
        return Ok(false);
    };
    let demand = Self::genesis_transfer_demands::<P, O>()?;
    work(cx, demand, 0, |_, grant, effect| {
        if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
        let value = snapshot.take().expect("validated original snapshot remains present");
        let bytes = Bytes::from_retained_bytes(std::mem::replace(&mut self.pages, Pages::empty()));
        match AdmittedArtifactGenesis::admit_verified_paged_pack(value, bytes, digest, grant) {
            Ok((genesis, mut receipt)) => {
                receipt.copied_bytes = demand.copy_bytes;
                *output = Some(carry(genesis, self.binding.take().expect("validated original Source remains present")));
                Ok(receipt)
            }
            Err((error, value, bytes)) => {
                *snapshot = Some(value);
                self.pages = bytes.into_retained_bytes();
                Err(error)
            }
        }
    })?;
    Ok(output.is_some())
 }
 pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(fixed(1))}if !self.cursor.terminal_is_empty(){let d=self.cursor.retirement_demands()?;return Ok(RetirementDemand{copy_bytes:d.copy_bytes+HEADER,..d})}if !self.pages.is_empty(){return Ok(RetirementDemand{depth:self.pages.next_pop_depth_demand().map_err(page)?.max(1),..fixed(HEADER+self.pages.len().min(STAGE))})}if !self.pages.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:self.pages.next_release_copy_byte_demand().map_err(page)?,release_bytes:self.pages.next_release_allocation_bytes().map_err(page)?,depth:self.pages.next_release_depth_demand().map_err(page)?.max(1),..fixed(HEADER)})}Ok(fixed(HEADER))}
 /// ♻️ Closes the actual compressor, field locators and partial final pages through the initiating caller.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.terminal_is_empty(){return Ok(true)}self.validate(cx)?;let d=self.close_demands()?;close_original_effect_step(cx,d,|effect|{let grant=effect.grant();let result=(||->Result<RetainedCloneStep,RetirementPollExit>{if !self.closing{self.closing=true;return Ok(RetainedCloneStep::Progress(progress(d)))}if !self.cursor.terminal_is_empty(){let step=self.cursor.close(&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-HEADER,..grant})).map_err(|failure|failure.reason)?;let mut p=step.progress;p.copied_items=1;p.copied_bytes+=HEADER;return Ok(RetainedCloneStep::Progress(p))}if !self.pages.is_empty(){let count=self.pages.len().min(STAGE).min(grant.maximum_copy_bytes-HEADER);for _ in 0..count{self.pages.pop();}return Ok(RetainedCloneStep::Progress(progress(fixed(count+HEADER))))}if !self.pages.terminal_is_empty(){return match self.pages.release_empty_page(effect).result{Ok(PagedListReleaseOutcome::Ready(step))=>Ok(RetainedCloneStep::Progress(RetainedCloneProgress{released_bytes:step.released_allocation_bytes,..progress(fixed(HEADER))})),Ok(PagedListReleaseOutcome::Denied)=>Ok(RetainedCloneStep::Progress(Default::default())),Err(PagedListReleaseFailure::Work(error))=>Err(error.into()),Err(PagedListReleaseFailure::Release(error))=>Err(page(error).into())}}self.binding=None;Ok(RetainedCloneStep::Complete(progress(d)))})();RetirementPollExit::settle(effect,result)})?;Ok(self.terminal_is_empty())}
}
impl Drop for OriginalSnapshotPackExport{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original snapshot Pack export requires complete physical closure")}}
