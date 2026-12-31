//! 🪟 Advances the declared typed Pack receiver on the original paged archive field.
use super::*;
use store::os_store::serialization::{ArtifactStoreSnapshot, PagedSnapshotReceiver, PagedSnapshotAction};
use semio_framework_value::RetainedWorkPoll;
use protocol::{OriginalWireSourceIdentity, RetainedWireByteSource};
use protocol::channel::archive_ingress::{DocumentArchiveParentPages, FolderDocumentIdentity};

#[path = "📥️whole-pack.rs"]
mod whole_pack;
use whole_pack::WholePackReceiver;

/// 🛑️ Idle turns in a row before a document is refused.
const IDLE_TURNS_MAXIMUM: u32 = 64;

/// 🪫️ No receipt and no Work of the receiver's own, though it could run; invocation fuel is not progress.
fn idle_turn(moved: bool, receiver_work: u128, ready: bool, interrupted: bool) -> bool {
    !moved && receiver_work == 0 && !ready && !interrupted
}

/// 🧾️ The smallest receipt that covers both.
fn covering(returned: RetainedCloneProgress, posted: RetainedCloneProgress) -> RetainedCloneProgress {
    RetainedCloneProgress {
        copied_items: returned.copied_items.max(posted.copied_items),
        copied_bytes: returned.copied_bytes.max(posted.copied_bytes),
        retained_capacity_bytes: returned.retained_capacity_bytes.max(posted.retained_capacity_bytes),
        released_bytes: returned.released_bytes.max(posted.released_bytes),
    }
}

/// 🪟️ A checked view whose identity retains the original allocation and authority.
struct SnapshotSourceRange<'a> { source: &'a dyn RetainedWireByteSource, identity: OriginalWireSourceIdentity, start: usize }

impl<'a> SnapshotSourceRange<'a> {
    fn new(source: &'a dyn RetainedWireByteSource, expected: OriginalWireSourceIdentity, range: (usize, usize)) -> Result<Self, ValueError> {
        let identity = source.original_source_identity();
        if identity != expected || range.0 > range.1 || range.1 > identity.extent {
            return Err(ValueError::invariant("verified snapshot range changed its original source"));
        }
        let range_start = identity.range_start.checked_add(range.0).ok_or_else(|| ValueError::invariant("verified snapshot range offset overflow"))?;
        Ok(Self { source, identity: OriginalWireSourceIdentity { range_start, extent: range.1 - range.0, ..identity }, start: range.0 })
    }
}

impl RetainedWireByteSource for SnapshotSourceRange<'_> {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity { self.identity }
    fn byte_at(&self, index: usize) -> Option<u8> {
        if index >= self.identity.extent { return None; }
        self.source.byte_at(self.start.checked_add(index)?)
    }
    fn contiguous(&self, start: usize, length: usize) -> Option<&[u8]> {
        if start.checked_add(length)? > self.identity.extent { return None; }
        self.source.contiguous(self.start.checked_add(start)?, length)
    }
    fn contiguous_prefix(&self, start: usize, maximum: usize) -> Option<&[u8]> {
        if start >= self.identity.extent { return None; }
        self.source.contiguous_prefix(self.start.checked_add(start)?, maximum.min(self.identity.extent - start))
    }
}

pub struct PagedArchiveParent<P> {
    pub pages: Option<DocumentArchiveParentPages>,
    folder_identity: Option<FolderDocumentIdentity>,
    snapshot_range: Option<(OriginalWireSourceIdentity, (usize, usize))>,
    command_backing: bool,
    receiver: Option<Box<dyn PagedSnapshotReceiver<P>>>,
    pending: Option<(RetainedCloneGrant, usize, u64, RetirementDemand, PagedSnapshotAction, bool)>,
    digest: semio_framework_hash::Hasher,
    hashed: usize,
    idle: u32,
    worked: u128,
    advanced: bool,
}

impl<P> PagedArchiveParent<P> {
    pub fn new(pages: DocumentArchiveParentPages, folder_identity: Option<FolderDocumentIdentity>) -> Self {
        Self { pages: Some(pages), folder_identity, snapshot_range: None, command_backing: false, receiver: None, pending: None, digest: semio_framework_hash::Hasher::new(), hashed: 0, idle: 0, worked: 0, advanced: false }
    }

    /// 🗂️ Command pages use the Pack hydration lane.
    pub fn from_command(pages: DocumentArchiveParentPages) -> Self {
        Self { command_backing: true, ..Self::new(pages, None) }
    }

    /// 📇️ Selects a verified saved-head range after the previous snapshot receiver has closed.
    pub fn select_verified_history_snapshot_demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<(OriginalWireSourceIdentity, (usize, usize))>>() + size_of::<semio_framework_hash::Hasher>() + size_of::<usize>() + size_of::<u32>(), depth: 1, ..Default::default() }
    }

    /// 📇️ Selects a verified saved-head range after the previous snapshot receiver has closed.
    pub fn select_verified_history_snapshot(&mut self, identity: OriginalWireSourceIdentity, range: (usize, usize), cx: &mut semio_framework_job::StepContext<'_>) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> where P: ArtifactStoreSnapshot {
        P::paged_snapshot_birth_demand()?;
        if self.receiver.is_some() || self.pending.is_some() || self.snapshot_range.is_some() {
            return Err(ValueError::invariant("previous archive snapshot receiver is still owned").into());
        }
        let pages = self.pages.as_ref().ok_or_else(|| ValueError::invariant("verified snapshot history pages are absent"))?;
        SnapshotSourceRange::new(&pages.spr, identity, range)?;
        let demand = self.select_verified_history_snapshot_demand();
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(Default::default()); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.snapshot_range = Some((identity, range));
        self.digest = semio_framework_hash::Hasher::new();
        self.hashed = 0;
        self.idle = 0;
        Ok(progress)
    }

    pub fn is_command_backing(&self) -> bool { self.command_backing }
    pub fn folder_document_matches(&self, document: &str) -> bool { self.folder_identity.as_ref().is_some_and(|identity| identity.matches(document)) }
    pub fn history_matches(&self, document: &str, schema: &str, expected_schema: &str) -> bool { schema == expected_schema && (self.is_command_backing() || self.folder_document_matches(document)) }
    pub fn folder_witness_matches(&self, witness: (u64, u64)) -> bool { self.folder_identity.as_ref().is_some_and(|identity| identity.matches_witness(Some(witness))) }

    pub fn spr(&self) -> Option<&dyn protocol::RetainedWireByteSource> {
        self.pages.as_ref().map(|pages| &pages.spr as &dyn protocol::RetainedWireByteSource)
    }

    pub fn receiver_ready(&self) -> bool {
        self.receiver.as_ref().is_some_and(|receiver| receiver.is_ready())
    }

    /// 🧪️ Admitted and unfinished.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub(super) fn receiver_is_active(&self) -> bool {
        self.receiver.as_ref().is_some_and(|receiver| !receiver.is_ready())
    }

    pub fn digest(&self) -> [u8; 32] { *self.digest.finalize().as_bytes() }

    pub fn take_initial(&mut self, initial: &mut Option<P>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        let receiver = self.receiver.as_mut().ok_or_else(|| ValueError::invariant("archive typed Pack receiver absent"))?;
        let progress = receiver.take_into(initial, grant)?;
        self.idle = if initial.is_some() { 0 } else { self.idle + 1 };
        if self.idle < IDLE_TURNS_MAXIMUM {
            return Ok(progress);
        }
        Err(ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, format!("the stored document cannot be reopened: its ready receiver handed nothing over in {IDLE_TURNS_MAXIMUM} turns under a grant of {grant:?}; {}; it was not changed / das gespeicherte Dokument kann nicht wieder geöffnet werden: der fertige Empfänger hat in {IDLE_TURNS_MAXIMUM} Schritten nichts übergeben; es wurde nicht verändert", self.diagnostic())))
    }

    pub fn receiver_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.receiver.as_ref() {
            Some(receiver) if !receiver.terminal_is_empty() => receiver.close_demands(body),
            Some(receiver) => Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<dyn PagedSnapshotReceiver<P>>>>(), release_bytes: size_of_val(receiver.as_ref()), depth: 1, ..Default::default() }),
            None => Ok(Default::default()),
        }
    }

    pub fn close_receiver(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let Some(receiver) = self.receiver.as_mut() else {
            return RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) });
        };
        if receiver.terminal_is_empty() {
            use semio_framework_value::RetirementPollExit as Exit;
            let result = (|| {
                let demand = self.receiver_close_demand(effect.grant().maximum_copy_bytes)?;
                if effect.grant().maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
                    || effect.remaining_work_units()? == 0 || !effect.performed(1)?
                {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                self.receiver.take();
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
                }))
            })();
            return Exit::settle(effect, result);
        }
        receiver.close_step(effect)
    }

    pub fn has_receiver(&self) -> bool { self.receiver.is_some() }
    /// 📈️ Whether the last [`Self::advance`] moved something of the receiver's own.
    pub fn advanced(&self) -> bool { self.advanced }
    /// 🔭️ The live stall report.
    pub fn diagnostic(&self) -> String {
        let pending = self.pending.map(|(issued, body, work, demand, _, confirmed)| (issued, body, work, demand, confirmed));
        format!("parent[command={} hashed={}/{} receiver={} ready={} idle={} pending={pending:?}]", self.command_backing, self.hashed, self.pages.as_ref().map_or(0, |pages| pages.pack.len()), self.receiver.is_some(), self.receiver_ready(), self.idle)
    }
    pub fn pending_demand(&self)->Option<RetirementDemand>{self.pending.map(|(grant,_,_,_,action,confirmed)|if confirmed&&matches!(action,PagedSnapshotAction::Local{..}){RetirementDemand{copy_bytes:std::mem::size_of_val(&self.pending),depth:1,..Default::default()}}else{RetirementDemand{copy_bytes:grant.maximum_copy_bytes,capacity_bytes:grant.maximum_capacity_bytes,release_bytes:grant.maximum_release_bytes,depth:grant.maximum_depth}})}
    pub fn recover_pending(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<RetainedCloneProgress,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{OriginalTurnFailure,OriginalTurnPrimary};
        use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
        let Some((grant,_,work,_,action,confirmed))=self.pending else{return Ok(Default::default())};
        if confirmed&&matches!(action,PagedSnapshotAction::Local{..}){
            let demand=self.pending_demand().expect("held offer has a demand");let offered=cx.retained_grant();
            if cx.retirement_should_yield()||cx.fuel_remaining()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(offered,demand){return Ok(Default::default())}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};cx.consume_retained(progress)?;cx.consume_fuel(1);self.pending=None;return Ok(progress)
        }
        let receiver=self.receiver.as_mut().ok_or_else(||ValueError::invariant("paged archive pending receiver is absent"))?;
        if !receiver.recovery_pending(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"paged archive pending local action requires its original Source").into())}
        let mut scope:Option<semio_framework_job::OriginalNativeDecodeSource>=None;
        if !cx.with_native_retirement_receiving_value(&mut scope,(grant,work),|native,_,_|Ok(receiver.recover_pending(native).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))?{return Ok(Default::default())}
        let scope=scope.ok_or_else(||ValueError::invariant("paged archive recovery lost its Source outcome"))?;
        let progress=scope.retained_output().map_or_else(Default::default,|poll|poll.retained_progress());
        if scope.is_refused(){return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoderSource(scope),receipt_refusal:None,context_refusal:None,work_refusal:None})}
        let poll=scope.call.expect("checked Source outcome").into_poll();
        match poll{
            RetainedWorkPoll::Pending{work}=>{cx.consume_work(work);Ok(Default::default())},
            RetainedWorkPoll::Complete(turn)=>{let receipt=cx.consume_receiving_retained(grant,progress);cx.consume_work(turn.work);if let Err(failure)=turn.result{return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoder(failure),receipt_refusal:receipt.err(),context_refusal:None,work_refusal:None})}receipt?;if !receiver.recovery_pending(){self.pending=None}Ok(progress)}
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🪫️receiver-idle/🦀️.rs"]
mod idle_tests;

impl<P: ArtifactStoreSnapshot + pack::snapshot::ArtifactPack + Send + 'static> PagedArchiveParent<P> {
    /// 📐️ Quotes the next hash, receiver, pending action, or ready-output transfer.
    pub fn advance_demands(&self, inline: Option<&Vec<u8>>, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some((_, _, _, demand, _, _)) = self.pending { return Ok(demand); }
        let pages = self.pages.as_ref().ok_or_else(|| ValueError::invariant("archive typed Pack has no original pages"))?;
        let inline = inline.filter(|bytes| !bytes.is_empty());
        if inline.is_some() && (!pages.pack.is_empty() || self.snapshot_range.is_some()) { return Err(ValueError::invariant("paged archive has two Pack owners")); }
        let window = self.snapshot_range.map(|(identity, range)| SnapshotSourceRange::new(&pages.spr, identity, range)).transpose()?;
        let source: &dyn RetainedWireByteSource = match (&window, inline) { (Some(window), _) => window, (None, Some(bytes)) => bytes, (None, None) => &pages.pack };
        let remaining = source.original_source_identity().extent.saturating_sub(self.hashed);
        if remaining != 0 { return Ok(RetirementDemand { copy_bytes: remaining.min(65536).min(body).max(1), depth: 1, ..Default::default() }); }
        match self.receiver.as_ref() {
            Some(receiver) if receiver.is_ready() => receiver.take_demand(),
            Some(receiver) => receiver.demands(source, body),
            None if self.snapshot_range.is_some() => P::paged_snapshot_birth_demand(),
            None => Ok(P::paged_snapshot_birth_demand().unwrap_or_else(|_| WholePackReceiver::<P>::birth_demand())),
        }
    }

    /// 🚶️ One turn towards the snapshot. A receiver that neither progresses nor does work of its own for [`IDLE_TURNS_MAXIMUM`] turns
    /// is refused: it would otherwise stay unfinished without saying so.
    pub fn advance(&mut self, inline: Option<&Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> {
        self.worked = 0;
        let before = cx.retained_progress();
        let turn = self.advance_once(inline, cx);
        let posted = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
        let progress = match turn {
            Ok(progress) => progress,
            Err(mut failure) => {
                failure.effects = covering(failure.effects, posted);
                return Err(failure);
            }
        };
        self.advanced = progress != RetainedCloneProgress::default() || self.worked != 0;
        if !idle_turn(progress != RetainedCloneProgress::default(), self.worked, self.receiver_ready(), cx.is_cancelled() || cx.should_yield()) {
            self.idle = 0;
            return Ok(covering(progress, posted));
        }
        self.idle += 1;
        if self.idle < IDLE_TURNS_MAXIMUM {
            return Ok(covering(progress, posted));
        }
        let mut failure: semio_framework_job::OriginalTurnFailure = ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, format!("the stored document cannot be reopened: its receiver made no progress in {IDLE_TURNS_MAXIMUM} turns under a grant of {:?}; {}; it was not changed / das gespeicherte Dokument kann nicht wieder geöffnet werden: der Empfänger kam in {IDLE_TURNS_MAXIMUM} Schritten nicht voran; es wurde nicht verändert", cx.retained_grant(), self.diagnostic())).into();
        failure.effects = covering(failure.effects, posted);
        Err(failure)
    }

    fn advance_once(&mut self, inline: Option<&Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary};
        let Some(pages) = self.pages.as_ref() else {
            return Err(ValueError::invariant("archive typed Pack has no original pages").into());
        };
        let inline=inline.filter(|bytes|!bytes.is_empty());
        if inline.is_some() && (!pages.pack.is_empty() || self.snapshot_range.is_some()) { return Err(ValueError::invariant("paged archive has two Pack owners").into()); }
        let window = self.snapshot_range.map(|(identity, range)| SnapshotSourceRange::new(&pages.spr, identity, range)).transpose()?;
        let source: &dyn RetainedWireByteSource = match (&window, inline) { (Some(window), _) => window, (None, Some(bytes)) => bytes, (None, None) => &pages.pack };
        let length = source.original_source_identity().extent;
        let grant = cx.retained_grant();
        if self.hashed < length {
            let copy = (length - self.hashed).min(65536).min(grant.maximum_copy_bytes)
                .min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
            if copy == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || cx.should_yield() || cx.is_cancelled() { return Ok(Default::default()); }
            let mut page = [0; 4096];
            for from in (0..copy).step_by(page.len()) {
                let part = &mut page[..(copy - from).min(4096)];
                let mut filled = 0;
                while filled < part.len() {
                    let position = self.hashed + from + filled;
                    if let Some(bytes) = source.contiguous_prefix(position, part.len() - filled).filter(|bytes| !bytes.is_empty()) {
                        let count = bytes.len().min(part.len() - filled);
                        part[filled..filled + count].copy_from_slice(&bytes[..count]);
                        filled += count;
                    } else {
                        part[filled] = source.byte_at(position).ok_or_else(|| ValueError::invariant("archive Pack hash lost its source extent"))?;
                        filled += 1;
                    }
                }
                self.digest.update(part);
            }
            self.hashed += copy;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(copy as u64);
            return Ok(progress);
        }

        use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
        let (issued,body,work,demand,action)=if let Some((issued,body,work,demand,action,_))=self.pending{(issued,body,work,demand,action)}else{
            let body=grant.maximum_copy_bytes;
            let (demand,action)=match self.receiver.as_ref(){
                Some(receiver) if receiver.is_ready()=>return Ok(Default::default()),
                Some(receiver)=>(receiver.demands(source,body)?,receiver.select_advance(source,body,cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK))?),
                None=>(if self.snapshot_range.is_some(){P::paged_snapshot_birth_demand()?}else{P::paged_snapshot_birth_demand().unwrap_or_else(|_|WholePackReceiver::<P>::birth_demand())},PagedSnapshotAction::Local{work:1}),
            };
            let (work,items)=match action{PagedSnapshotAction::Local{work}=>(work,1),PagedSnapshotAction::Nested{work,items}=>(work,items)};
            let issued=RetainedCloneGrant{maximum_items:items.max(1),maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
            (issued,body,work,demand,action)
        };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||cx.fuel_remaining()<work+semio_framework_value::ORIGINAL_INVOCATION_WORK{return Ok(Default::default())}
        let mut scope:Option<semio_framework_job::OriginalNativeDecodeSource>=None;
        let completed=cx.with_native_receiving_exact_value(&mut scope,(issued,work+semio_framework_value::ORIGINAL_INVOCATION_WORK),|native,offered|{
            let poll=if let Some(receiver)=self.receiver.as_mut(){match action{
                PagedSnapshotAction::Nested{..}=>receiver.step_nested(source,native,body,work,offered),
                PagedSnapshotAction::Local{..}=>native.with_effect(offered,work,|native,effect|receiver.step_local(source,native,body,effect))?.unwrap_or(RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0})),
            }}else{
                let limits=protocol::PackLimits{max_file_len:protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64,max_total_alloc:(protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES*P::paged_snapshot_expansion()) as u64,..Default::default()};
                let declared=self.snapshot_range.is_some() || P::paged_snapshot_birth_demand().is_ok();
                let turn=native.with_effect(offered,work,|native,effect|if declared{P::admit_paged_snapshot(source,limits,native,effect)}else{WholePackReceiver::<P>::admit(source,effect)})?;
                match turn{None=>RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0}),Some(turn)=>RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{work:turn.work,result:turn.result.map(|value|match value{Some((receiver,progress))=>{self.receiver=Some(receiver);progress},None=>Default::default()}).map_err(Into::into)})}
            };
            Ok(poll.map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into())
        })?;
        if !completed{return Ok(Default::default())}
        let scope=scope.ok_or_else(||ValueError::invariant("paged archive Pack lost its Source outcome"))?;
        let progress=scope.retained_output().map_or_else(Default::default,|poll|poll.retained_progress());
        if scope.retained_output().is_some_and(|poll|poll.is_pending()){self.pending=Some((issued,body,work,demand,action,!scope.is_refused()));}
        if scope.is_refused(){return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoderSource(scope),receipt_refusal:None,context_refusal:None,work_refusal:None})}
        let poll=scope.call.expect("checked Source outcome").into_poll();
        match poll{RetainedWorkPoll::Pending{work}=>{self.worked=work;cx.consume_work(work);Ok(Default::default())},RetainedWorkPoll::Complete(turn)=>{self.worked=turn.work;self.pending=None;let receipt=cx.consume_receiving_retained(issued,progress);cx.consume_work(turn.work);if let Err(failure)=turn.result{return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoder(failure),receipt_refusal:receipt.err(),context_refusal:None,work_refusal:None})}receipt?;Ok(progress)}}
    }
}
