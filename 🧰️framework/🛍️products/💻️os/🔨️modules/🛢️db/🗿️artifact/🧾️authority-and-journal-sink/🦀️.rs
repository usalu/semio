//! 🧾️ Authority and journal sink: `ArtifactAuthority`, the durable group journal sink and commit values and the build and turn types. See [`super`].

use super::*;
use db_artifact_contract::WalJournalCancellation;

//#region 🔖️Ids
//#region 🔖️Actor
/// 🎭️ A live handle to one document's authority actor. Each admitted mailbox message wakes
/// one finite `WorkerPool` turn; no job waits for the next message and no authority owns an OS
/// thread. `db_state::PMap` uses `Arc`-shared HAMT nodes, making the engine movable between turns
/// without sharing mutable actor state or weakening its single-consumer mailbox semantics.
#[cfg(not(target_arch = "wasm32"))]
pub struct ArtifactAuthority {
    pub(super) address: db_actor::Address<ArtifactMessage>,
    pub cancel: Arc<dyn Fn() + Send + Sync>,
    pub handoff: Arc<ArtifactRunnerHandoff>,
    pub retirement: Option<ArtifactRunnerRetirementReservation>,
    pub(super) retirement_close: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    pub(super) _pool_use: Arc<semio_framework_async::WorkerPoolUse>,
    pub(super) done: std::sync::Mutex<Option<db_actor::ReplyReceiver<()>>>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct ArtifactDurableGroupJournalSinkV1 {
    pub(super) address: Option<db_actor::Address<ArtifactMessage>>,
    pub now_ms: u64,
}

#[cfg(not(target_arch = "wasm32"))]
enum ArtifactDurableGroupJournalCommitStateV1 {
    NotSubmitted,
    Awaiting(Pin<Box<db_actor::AskFuture<ArtifactMessage, Result<ArtifactDurableGroupJournalAppendV1, DbError>>>>),
    Rejected(String),
    Failed(String),
    Absent,
    Committed(store::durable_group::DurableOwnedGroupJournalReceiptV1),
    ReceiptTransferred,
    Empty,
}

#[cfg(not(target_arch = "wasm32"))]
struct ArtifactDurableGroupJournalCommitV1 {
    pub(super) address: Option<db_actor::Address<ArtifactMessage>>,
    pub now_ms: u64,
    pub cancelled: Option<WalJournalCancellation>,
    decision_pack: Vec<u8>,
    decision_sha256: Box<str>,
    close_started: bool,
    pub state: ArtifactDurableGroupJournalCommitStateV1,
}

#[cfg(not(target_arch = "wasm32"))]
impl store::durable_group::DurableOwnedGroupJournalSinkV1 for ArtifactDurableGroupJournalSinkV1 {
    fn close_demand(&self, pin: &dyn std::any::Any) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let address = self.address.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("journal sink address already returned"))?;
        let pin = pin.downcast_ref::<db_actor::Address<ArtifactMessage>>().ok_or_else(|| semio_framework_value::ValueError::invariant("journal sink transport pin has the wrong type"))?;
        if !address.same_mailbox_generation(pin) { return Err(semio_framework_value::ValueError::invariant("journal sink transport pin names another mailbox or generation")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.address), depth: 1, ..Default::default() })
    }
    fn close_work(&self, pin: &dyn std::any::Any) -> Result<u64, semio_framework_value::ValueError> { self.close_demand(pin)?; Ok(1) }
    fn close_retained(&mut self, pin: &dyn std::any::Any, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.close_demand(pin)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Default::default()); }
        self.address = None;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    fn close_is_empty(&self) -> bool { self.address.is_none() }
    fn birth_demand(&self, decision_sha256: &str) -> Result<store::durable_group::DurableJournalBirthDemandV1, semio_framework_value::ValueError> {
        if self.address.is_none() { return Err(semio_framework_value::ValueError::invariant("journal sink address already returned")); }
        Ok(store::durable_group::DurableJournalBirthDemandV1 {
            header_copy_bytes: std::mem::size_of::<ArtifactDurableGroupJournalCommitV1>() + std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<Option<Box<dyn store::durable_group::DurableOwnedGroupJournalCommitV1>>>(),
            digest_bytes: decision_sha256.len(),
            journal_box_bytes: std::mem::size_of::<ArtifactDurableGroupJournalCommitV1>(),
            cancellation_bytes: semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicBool>(),
            depth: 1,
        })
    }
    fn birth_work(&self) -> Result<u64, semio_framework_value::ValueError> { Ok(3) }
    fn begin_commit_retained(&mut self, decision_pack: &mut Option<Vec<u8>>, decision_sha256: &str, output: &mut Option<Box<dyn store::durable_group::DurableOwnedGroupJournalCommitV1>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if decision_pack.is_none() || output.is_some() || effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"journal birth lost its original empty slots")); }
        let demand=self.birth_demand(decision_sha256)?;
        let physical=demand.physical()?;
        if !demand.admits(effect.grant())? || !effect.performed(self.birth_work()?)? { return Ok(RetainedCloneProgress::default()); }
        *effect.actual()=Some(0);
        let digest:Box<str>=Box::from(decision_sha256);
        let mut actual=digest.len();
        *effect.actual()=Some(actual);
        let cancelled=WalJournalCancellation::default();
        actual=actual.checked_add(demand.cancellation_bytes).expect("preflighted exact journal cancellation extent");
        *effect.actual()=Some(actual);
        let owner=Box::new(ArtifactDurableGroupJournalCommitV1 { address:Some(self.address.as_ref().expect("live journal sink address").clone()), now_ms:self.now_ms, cancelled:Some(cancelled), decision_pack:decision_pack.take().expect("funded original journal Pack"), decision_sha256:digest, close_started:false, state:ArtifactDurableGroupJournalCommitStateV1::NotSubmitted });
        actual=physical.capacity_bytes;
        *effect.actual()=Some(actual);
        *output=Some(owner);
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:physical.copy_bytes,retained_capacity_bytes:actual,..Default::default()})
    }
    fn transport_pin(&self) -> Option<&dyn std::any::Any> { self.address.as_ref().map(|address| address as &dyn std::any::Any) }
    fn begin_commit(&mut self, decision_pack: Vec<u8>, decision_sha256: String) -> Box<dyn store::durable_group::DurableOwnedGroupJournalCommitV1> {
        Box::new(ArtifactDurableGroupJournalCommitV1 {
            address: Some(self.address.as_ref().expect("live journal sink address").clone()),
            now_ms: self.now_ms,
            cancelled: Some(WalJournalCancellation::default()),
            close_started: false,
            state: ArtifactDurableGroupJournalCommitStateV1::NotSubmitted,
            decision_pack,
            decision_sha256: decision_sha256.into_boxed_str(),
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl store::durable_group::DurableOwnedGroupJournalCommitV1 for ArtifactDurableGroupJournalCommitV1 {
    fn absence_confirmed(&self) -> bool { matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Absent) }
    fn advance(&mut self, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<store::durable_group::DurableOwnedGroupJournalAdvanceV1, String> {
        use store::durable_group::DurableOwnedGroupJournalAdvanceV1;
        if !grant.permits_one() {
            return Ok(DurableOwnedGroupJournalAdvanceV1::Pending);
        }
        if matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::NotSubmitted) {
            let cancelled = self.cancelled.as_ref().expect("live journal cancellation authority");
            if cancelled.is_cancelled() {
                return Ok(DurableOwnedGroupJournalAdvanceV1::Pending);
            }
            if grant.maximum_copy_bytes < self.decision_pack.len() {
                return Ok(DurableOwnedGroupJournalAdvanceV1::Pending);
            }
            match store::durable_group::DurableOwnedGroupJournalRecordV1::admit_retained(&mut self.decision_pack, &self.decision_sha256) {
                Ok(record) => {
                    let cancelled = cancelled.clone();
                    let future = self.address.as_ref().expect("live journal actor authority").ask(Priority::Command, |reply| ArtifactMessage::AppendDurableGroupDecision { record, cancelled, now_ms: self.now_ms, reply });
                    self.state = ArtifactDurableGroupJournalCommitStateV1::Awaiting(Box::pin(future));
                }
                Err(error) => self.state = ArtifactDurableGroupJournalCommitStateV1::Rejected(error.to_string()),
            }
        }
        if let ArtifactDurableGroupJournalCommitStateV1::Awaiting(future) = &mut self.state {
            let polled = future.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop()));
            if let std::task::Poll::Ready(result) = polled {
                self.state = match result {
                    Ok(Ok(ArtifactDurableGroupJournalAppendV1::Absent)) => ArtifactDurableGroupJournalCommitStateV1::Absent,
                    Ok(Ok(ArtifactDurableGroupJournalAppendV1::Rejected(error))) => ArtifactDurableGroupJournalCommitStateV1::Rejected(error.to_string()),
                    Ok(Ok(ArtifactDurableGroupJournalAppendV1::Committed(receipt))) => ArtifactDurableGroupJournalCommitStateV1::Committed(receipt),
                    Ok(Err(error)) | Err(error) => ArtifactDurableGroupJournalCommitStateV1::Failed(error.to_string()),
                };
            }
        }
        match &self.state {
            ArtifactDurableGroupJournalCommitStateV1::NotSubmitted | ArtifactDurableGroupJournalCommitStateV1::Awaiting(_) => Ok(DurableOwnedGroupJournalAdvanceV1::Pending),
            ArtifactDurableGroupJournalCommitStateV1::Rejected(reason) => Ok(DurableOwnedGroupJournalAdvanceV1::Rejected(reason.clone())),
            ArtifactDurableGroupJournalCommitStateV1::Failed(reason) => Err(reason.clone()),
            ArtifactDurableGroupJournalCommitStateV1::Absent => Ok(DurableOwnedGroupJournalAdvanceV1::Absent),
            ArtifactDurableGroupJournalCommitStateV1::Committed(_) | ArtifactDurableGroupJournalCommitStateV1::ReceiptTransferred => Ok(DurableOwnedGroupJournalAdvanceV1::Pending),
            ArtifactDurableGroupJournalCommitStateV1::Empty => Err("durable group journal owner is closed".to_string()),
        }
    }

    fn pre_submission_absence_demand(&self) -> Option<semio_framework_value::RetirementDemand> {
        (matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::NotSubmitted) && self.cancelled.as_ref().is_some_and(WalJournalCancellation::is_cancelled)).then_some(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<ArtifactDurableGroupJournalCommitStateV1>(), depth: 1, ..Default::default() })
    }

    fn confirm_pre_submission_absence(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        let Some(demand) = self.pre_submission_absence_demand() else { return Ok(None); };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        self.state = ArtifactDurableGroupJournalCommitStateV1::Absent;
        Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn committed_receipt_demand(&self) -> Option<semio_framework_value::RetirementDemand> {
        matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Committed(_)).then_some(semio_framework_value::RetirementDemand {
            copy_bytes: std::mem::size_of::<ArtifactDurableGroupJournalCommitStateV1>() + std::mem::size_of::<store::durable_group::DurableOwnedGroupJournalReceiptV1>() + std::mem::size_of::<Option<store::durable_group::DurableOwnedGroupJournalReceiptV1>>(),
            depth: 1,
            ..Default::default()
        })
    }

    fn committed_receipt(&self) -> Option<&store::durable_group::DurableOwnedGroupJournalReceiptV1> {
        if let ArtifactDurableGroupJournalCommitStateV1::Committed(receipt) = &self.state { Some(receipt) } else { None }
    }

    fn take_committed_receipt_into(&mut self, output: &mut Option<store::durable_group::DurableOwnedGroupJournalReceiptV1>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if output.is_some() { return Err(semio_framework_value::ValueError::invariant("journal receipt output remains occupied")); }
        let Some(demand) = self.committed_receipt_demand() else { return Ok(None); };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        let ArtifactDurableGroupJournalCommitStateV1::Committed(receipt) = std::mem::replace(&mut self.state, ArtifactDurableGroupJournalCommitStateV1::ReceiptTransferred) else { unreachable!("selected original receipt remains resident") };
        *output = Some(receipt);
        Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn transport_retirement_demand(&self) -> Option<semio_framework_value::RetirementDemand> {
        if self.close_started && matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Empty) && self.cancelled.is_none() && self.address.is_some() {
            Some(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.address), depth: 1, ..Default::default() })
        } else { None }
    }

    fn retire_transport(&mut self, pin: &dyn std::any::Any, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.transport_retirement_demand().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "durable journal transport is not ready to return"))?;
        let original = self.address.as_ref().expect("transport demand retains its address");
        let pin = pin.downcast_ref::<db_actor::Address<ArtifactMessage>>().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "durable journal transport pin has the wrong type"))?;
        if !original.same_mailbox_generation(pin) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "durable journal transport pin names another mailbox or generation"));
        }
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        self.address = None;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    fn cancel_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { if self.cancelled.is_none(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation authority has retired"))}Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()}) }
    fn cancel_work(&self) -> Result<u64, semio_framework_value::ValueError> {
        if self.cancelled.is_none(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation authority has retired"))}Ok(1)
    }
    fn cancel_retained(&mut self, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let cancelled=self.cancelled.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation authority has retired"))?;
        if effect.grant().maximum_items==0||effect.grant().maximum_depth==0||!effect.performed(1)?{return Ok(Default::default())}
        cancelled.cancel();
        Ok(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})
    }

    fn cancel(&mut self) {
        if let Some(cancelled) = self.cancelled.as_ref() {
            cancelled.cancel();
        }
    }

    fn begin_close(&mut self) {
        self.close_started = true;
    }

    fn begin_close_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.close_started), depth: 1, ..Default::default() })
    }

    fn begin_close_work(&self) -> Result<u64, semio_framework_value::ValueError> { Ok(1) }

    fn begin_close_retained(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        if self.close_started { return Ok(Default::default()); }
        let demand = self.begin_close_demand()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.close_started = true;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
        if matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Empty) {
            if self.cancelled.is_some() {
                return Ok(RetirementDemand {
                    copy_bytes: std::mem::size_of_val(&self.cancelled),
                    release_bytes: semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicBool>(),
                    depth: 1,
                    ..Default::default()
                });
            }
            if self.address.is_some() {
                return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "durable journal retains its original actor address"));
            }
        }
        let release_bytes = match &self.state {
            ArtifactDurableGroupJournalCommitStateV1::Awaiting(_) | ArtifactDurableGroupJournalCommitStateV1::Failed(_) => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "uncertain durable journal retains its original resolution owner")),
            _ if self.decision_pack.capacity() != 0 => self.decision_pack.capacity(),
            _ if self.decision_sha256.len() != 0 => self.decision_sha256.len(),
            ArtifactDurableGroupJournalCommitStateV1::Rejected(message) => message.capacity(),
            ArtifactDurableGroupJournalCommitStateV1::Committed(receipt) => if receipt.anchor_sha256.capacity() != 0 { receipt.anchor_sha256.capacity() } else { receipt.decision_sha256.capacity() },
            ArtifactDurableGroupJournalCommitStateV1::NotSubmitted | ArtifactDurableGroupJournalCommitStateV1::Absent | ArtifactDurableGroupJournalCommitStateV1::ReceiptTransferred | ArtifactDurableGroupJournalCommitStateV1::Empty => 0,
        };
        Ok(RetirementDemand { release_bytes, depth: usize::from(!semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(self)), ..Default::default() })
    }

 }

#[cfg(not(target_arch = "wasm32"))]
impl semio_framework_value::ErasedSnapshotRetirement for ArtifactDurableGroupJournalCommitV1 {
        fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, body) }
fn next_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, 0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, 0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, 0)?.depth) }

    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        let grant = effect.grant();
        let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !self.close_started || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let demand = store::durable_group::DurableOwnedGroupJournalCommitV1::retirement_demands(self, grant.maximum_copy_bytes)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Empty) {
            let cancelled = self.cancelled.take().expect("funded cancellation retirement");
            let released_bytes = if cancelled.return_alias() { demand.release_bytes } else { 0 };
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes, ..Default::default() }));
        }
        match &mut self.state {
            _ if self.decision_pack.capacity() != 0 => drop(std::mem::take(&mut self.decision_pack)),
            _ if self.decision_sha256.len() != 0 => drop(std::mem::take(&mut self.decision_sha256)),
            ArtifactDurableGroupJournalCommitStateV1::Rejected(message) if message.capacity() != 0 => drop(std::mem::take(message)),
            ArtifactDurableGroupJournalCommitStateV1::Committed(receipt) if receipt.anchor_sha256.capacity() != 0 => drop(std::mem::take(&mut receipt.anchor_sha256)),
            ArtifactDurableGroupJournalCommitStateV1::Committed(receipt) if receipt.decision_sha256.capacity() != 0 => drop(std::mem::take(&mut receipt.decision_sha256)),
            _ => self.state = ArtifactDurableGroupJournalCommitStateV1::Empty,
        }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() }))
        })();
        semio_framework_value::RetirementPollExit::settle(effect, result)
    }

    fn terminal_is_empty(&self) -> bool { matches!(self.state, ArtifactDurableGroupJournalCommitStateV1::Empty) && self.address.is_none() && self.cancelled.is_none() }

}

/// 🧳️ The runner owns its engine **boxed**, and every future it drives yields the box, never the
/// engine itself. `ArtifactEngine` measured ~529 KB by value (read off the
/// two `catch_unwind` shim frames of ticket 26/09/18 slice HS1's crash reports), and `run_turn`
/// carries each turn's result out through `std::panic::catch_unwind` → `do_call` → its own frame. A
/// debug build gives every one of those moves its own stack slot, so a by-value engine priced
/// `run_turn` at 3,598,608 B and the whole document-mount chain at 8,506,832 B — on pool workers
/// that own 2 MiB. Moving a pointer instead is what keeps the hub's first document socket from
/// aborting the process; see `📓️hs1-hub-pool-worker-stack-overflow.md`.
#[cfg(not(target_arch = "wasm32"))]
pub(super) type ArtifactBuildFuture = Pin<Box<dyn Future<Output = Result<Box<ArtifactEngine>, ArtifactEngineOpenRejected>> + Send + 'static>>;

#[cfg(not(target_arch = "wasm32"))]
type ArtifactTurnFuture = Pin<Box<dyn Future<Output = Box<ArtifactEngine>> + Send + 'static>>;

#[cfg(not(target_arch = "wasm32"))]
pub(super) enum ArtifactTurn {
    Future(ArtifactTurnFuture),
    CloseFlush(ArtifactTurnFuture),
    History { engine: Option<Box<ArtifactEngine>>, replay: HistoryReplayFuture, reply: Option<db_actor::ReplySender<Result<ArtifactHistoryView, DbError>>> },
}
//#endregion 🔖️Actor
//#endregion 🔖️Ids
