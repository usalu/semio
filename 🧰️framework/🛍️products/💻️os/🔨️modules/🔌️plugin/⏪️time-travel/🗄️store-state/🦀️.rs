//! 🗄️ Store state of the time-travel session: the store-free owners trait, the per-store history-edit state, the replay, preview and commit steps and the typed store commands, outputs and queries. See [`super`].

use super::*;

macro_rules! time_travel_store_fields {
    ($label_of:ident; $($index:literal => $name:ident: $kind:ident($($rule:tt)*);)+) => {
        /// 🧾️ Every field retains one place in the original initialization cursor.
        pub const INITIAL_FIELDS: usize = {
            let fields: &[usize] = &[$($index),+];
            let mut index = 0;
            while index < fields.len() {
                assert!(fields[index] == index);
                index += 1;
            }
            fields.len()
        };

        /// 📐️ Quotes only the next bounded destination slice or complete small metadata field.
        pub fn initial_field_demands(field: usize, byte: usize, body: usize) -> Result<RetirementDemand, ValueError> {
            let _: fn(&Self) = |Self { $($name: _,)+ }| {};
            let copy_bytes = match field {
                $($index => time_travel_store_fields!(@quote byte, body, $kind($($rule)*)),)+
                _ => return Err(ValueError::invariant("initial store field cursor exceeds its inventory")),
            };
            Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
        }

        /// 🧱️ Initializes the selected original store field without an aggregate absent-value temporary.
        ///
        /// # Safety
        /// The destination must remain private and uninitialized until every field and byte range has completed exactly once.
        pub unsafe fn initialize_field_at(target: *mut Self, $label_of: fn(&Mu) -> LocalizedLabel, field: usize, byte: usize, count: usize) -> Result<bool, ValueError> {
            unsafe { match field {
                $($index => time_travel_store_fields!(@write std::ptr::addr_of_mut!((*target).$name), byte, count, $kind($($rule)*)),)+
                _ => Err(ValueError::invariant("initial store field cursor exceeds its inventory")),
            } }
        }
    };
    (@quote $byte:ident, $body:ident, fixed($ty:ty = $value:expr)) => { 2 * size_of::<$ty>() };
    (@quote $byte:ident, $body:ident, absent($ty:ty)) => {
        semio_framework_value::initialization::absent_chunk_bytes(
            semio_framework_value::initialization::absent_field_bytes::<$ty>(), $byte, $body.max(1))?
    };
    (@quote $byte:ident, $body:ident, wrapped($ty:ty)) => { time_travel_store_fields!(@quote $byte, $body, absent($ty)) };
    (@quote $byte:ident, $body:ident, array($ty:ty, $len:literal)) => {
        semio_framework_value::initialization::absent_chunk_bytes(
            semio_framework_value::initialization::absent_array_bytes::<$ty, $len>(), $byte, $body.max(1))?
    };
    (@quote $byte:ident, $body:ident, wrapped_array($ty:ty, $len:literal)) => { time_travel_store_fields!(@quote $byte, $body, array($ty, $len)) };
    (@write $slot:expr, $byte:ident, $count:ident, fixed($ty:ty = $value:expr)) => {{
        if $byte != 0 || $count < 2 * size_of::<$ty>() {
            return Err(ValueError::invariant("initial field requires its complete admitted extent"));
        }
        let slot: *mut $ty = $slot;
        slot.write($value);
        Ok(true)
    }};
    (@write $slot:expr, $byte:ident, $count:ident, absent($ty:ty)) => {
        semio_framework_value::initialization::initialize_absent_field_at::<$ty>($slot, $byte, $count)
    };
    (@write $slot:expr, $byte:ident, $count:ident, wrapped($ty:ty)) => {{
        let slot: *mut ManuallyDrop<Option<$ty>> = $slot;
        time_travel_store_fields!(@write slot.cast(), $byte, $count, absent($ty))
    }};
    (@write $slot:expr, $byte:ident, $count:ident, array($ty:ty, $len:literal)) => {
        semio_framework_value::initialization::initialize_absent_array_at::<$ty, $len>($slot, $byte, $count)
    };
    (@write $slot:expr, $byte:ident, $count:ident, wrapped_array($ty:ty, $len:literal)) => {{
        let slot: *mut ManuallyDrop<[Option<$ty>; $len]> = $slot;
        time_travel_store_fields!(@write slot.cast(), $byte, $count, array($ty, $len))
    }};
}

enum TimeTravelReceivingFailure{Native(ValueError),Semantic(Fault)}
impl From<ValueError> for TimeTravelReceivingFailure{fn from(original:ValueError)->Self{Self::Native(original)}}
impl TimeTravelReceivingFailure{fn progress(&self)->RetainedCloneProgress{match self{Self::Native(original)=>original.retained_progress(),Self::Semantic(original)=>original.retained_progress}}fn into_fault(self)->Fault{match self{Self::Native(original)=>original.into_fault(),Self::Semantic(original)=>original}}fn turn_fault(failure:semio_framework_job::OriginalTurnFailure)->Fault{ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,failure.primary.message().to_owned()).with_retained_progress(failure.retained_progress()).into_fault()}fn settle<T>(ran:bool,stepped:Option<Result<T,Self>>,scope:Option<semio_framework_job::OriginalNativeReceivingOutcome>)->Option<Result<T,Self>>{match scope.filter(|outcome|outcome.call.is_err()||outcome.source_refusal.is_some()){Some(outcome)=>Some(Err(Self::Native(ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,outcome.message().to_owned()).with_retained_progress(outcome.retained_progress())))),None=>stepped.filter(|_|ran)}}}fn refused(failure:semio_framework_job::OriginalTurnFailure)->Fault{ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original history receiving turn refused").with_retained_progress(failure.retained_progress()).into_fault()}
/// 🧾️ Lifts a netted receipt to the physical spend its receiving scope already accepted, because the netting ledger charges the replay's peak while the scope settles against what construction really spent.
fn covering_child(receipt:RetainedCloneProgress,child:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:receipt.copied_items.max(child.copied_items),copied_bytes:receipt.copied_bytes.max(child.copied_bytes),retained_capacity_bytes:receipt.retained_capacity_bytes.max(child.retained_capacity_bytes),released_bytes:receipt.released_bytes.max(child.released_bytes)}}
/// 🫴️ Runs one receiving step in a local scope and posts its actual progress; `None` means the turn could not fund it and nothing ran.
pub fn receive_step<T>(cx:&mut semio_framework_job::StepContext<'_>,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,u64)->T,progress:impl FnOnce(&T)->RetainedCloneProgress)->Result<Option<T>,Fault>{
    let mut scope=None;let mut stepped=None;
    if !cx.with_native_receiving_work(&mut scope, Default::default(), |native,_,work|{stepped=Some(run(native,work));Ok(())}).map_err(refused)?{return Ok(None)}
    let stepped=stepped.ok_or_else(||ValueError::invariant("original history receiving step vanished").into_fault())?;
    let progress=covering_child(progress(&stepped),cx.receiving_child_progress());match cx.receiving_issued_grant(){Some(issued)=>cx.consume_receiving_retained(issued,progress),None=>cx.consume_retained(progress)}.map_err(ValueError::into_fault)?;
    let scope=scope.ok_or_else(||ValueError::invariant("original history receiving scope vanished").into_fault())?;
    if scope.source_refusal.is_some()||scope.call.is_err(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original history receiving scope refused").with_retained_progress(scope.retained_progress()).into_fault())}
    Ok(Some(stepped))
}
/// 🎟️ Like [`receive_step`], and the step also learns the grant its receiving scope issued, so a batched step never claims past it.
pub fn receive_step_issued<T>(cx:&mut semio_framework_job::StepContext<'_>,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->T,progress:impl FnOnce(&T)->RetainedCloneProgress)->Result<Option<T>,Fault>{
    let mut scope=None;let mut stepped=None;
    if !cx.with_native_receiving_work(&mut scope, Default::default(), |native,issued,work|{stepped=Some(run(native,issued,work));Ok(())}).map_err(refused)?{return Ok(None)}
    let stepped=stepped.ok_or_else(||ValueError::invariant("original history receiving step vanished").into_fault())?;
    let progress=covering_child(progress(&stepped),cx.receiving_child_progress());match cx.receiving_issued_grant(){Some(issued)=>cx.consume_receiving_retained(issued,progress),None=>cx.consume_retained(progress)}.map_err(ValueError::into_fault)?;
    let scope=scope.ok_or_else(||ValueError::invariant("original history receiving scope vanished").into_fault())?;
    if scope.source_refusal.is_some()||scope.call.is_err(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original history receiving scope refused").with_retained_progress(scope.retained_progress()).into_fault())}
    Ok(Some(stepped))
}
//#region 🔖️StoreState
/// 🧹️ The store-free half of one store's history-edit owners: whether a replay runs, whether owners still retire, the
/// terminal witness and one bounded retirement unit — callable on a composed member's erased owners without its store.
#[doc(hidden)]
pub trait TimeTravelOwners: Send {
    fn replaying(&self) -> bool;
    fn preview_live(&self) -> bool;
    fn preview_progress(&self) -> Option<store::os_store::replay::ReplayProgress>;
    fn processed(&self) -> Option<u32>;
    fn has_pending_work(&self) -> bool;
    fn terminal_is_empty(&self) -> bool;
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn command_pending(&self)->bool;
    fn finalizing(&self)->bool;
    fn close_session_begin_bytes(&self) -> usize;
    fn begin_session_close(&mut self);
    fn original_sources_close_pending(&self) -> bool;
    fn close_session_handoff_demand(&self) -> Option<RetirementDemand>;
    fn requires_original_control(&self)->bool;
    fn retire_step_controlled(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,control:&mut dyn semio_framework_value::OriginalRetirementControl)->Result<Option<RetainedCloneStep>,Fault>;
    fn retire_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, Fault>;
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// 🗃️ The typed owners of a history edit on ONE store — the document's own or one composed member's (design §12): the
/// edited operation's kind (staged by an open until the session adopts it), the draft preview, the running Report replay,
/// its finished result and replayed head, the retirements of the snapshots they displaced (taken from the store at once,
/// so they retire without it) and the operations a draft discarded.
#[doc(hidden)]
pub  struct TimeTravelStoreState<P, Mu: ::protocol::Mutation<P>+::protocol::ColdMutation<P>+Send+'static> {
    pub(super) preview_base:Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>,
    pub(super) preview_original:Option<Mu>,
    pub(super) preview_source:Option<store::os_store::ArtifactMutationSource<Mu>>,
    pub(super) preview_native_input:Option<semio_framework_value::retained_clone::RetainedOwnedProjection<Mu>>,
    pub(super) preview_derived:Option<store::os_store::ArtifactDerivedOperation<P,Mu>>,
    pub(super) preview_input_close:Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub(super) preview_original_close:Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub(super) preview_cancelled:bool,pub(super) preview_job_closing:bool,pub(super) replay_cancelled:bool,pub(super) finished_cancelled:bool,
    pub(super) discard_effects: Option<Box<discard_decision::TimeTravelDiscardStoreEffects<P,Mu>>>,
    pub label_of: fn(&Mu) -> LocalizedLabel,
    pub(super) staged: Option<Mu>,
    pub(super) kind: Option<Mu>,
    pub(super) kind_fallback:Option<&'static str>,
    pub(super) staged_fallback:Option<&'static str>,
    pub(super) preview: Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>,
    pub(super) preview_job: Option<store::os_store::snapshot_read::ArtifactDerivedHistoryPreview<P, Mu>>,
    pub(super) preview_input: Option<protocol::InputReplacement>,
    pub(super) replay: Option<store::os_store::snapshot_read::ArtifactDerivedReplay<P, Mu>>,
    pub(super) finished: Option<store::os_store::replay::EditReplayResult<P, Mu>>,
    pub(super) commit_request:Option<store::HistoryFinalization>,pub(super) commit_resident:semio_os_store_engine_replay::OriginalReplayResident,commit_publisher:Option<Box<semio_os_store_engine_replay::OriginalReplayPublication<P,Mu>>>,pub(super) commit_receipt:Option<semio_os_store_engine_replay::OriginalReplayPublicationReceipt>,pub(super) commit_outcome:Option<TimeTravelCommit>,pub(super) commit_failure:Option<semio_framework_job::OriginalTurnFailure>,pub(super) commit_request_close:semio_framework_value::retained_clone::RetainedCloneClose,pub(super) commit_stage:u8,pub(super) commit_closing:bool,
    pub(super) head: Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>,
    pub(super) snapshot_aliases: ManuallyDrop<[Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>; 8]>,
    pub(super) snapshot_issuers: ManuallyDrop<Option<(Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<P>>,Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mu>>)>>,
    pub(super) snapshot_close: ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
    pub(super) snapshot_issuer_close: [Option<semio_framework_value::FactoryAuthority>; 2],
    pub(crate) retirements: VecDeque<Box<dyn store::ErasedSnapshotRetirement>>,
    pub(crate) discarded: Vec<Mu>,
    pub(crate) discarded_pending: Option<Mu>,
    pub(super) discarded_active: Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub(crate) discarded_factory: Option<Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mu>>>,
    pub(super) discarded_factory_close: Option<semio_framework_value::FactoryAuthority>,
}

impl<P,Mu: ::protocol::Mutation<P>+::protocol::ColdMutation<P>+Send+'static> Drop for TimeTravelStoreState<P,Mu>{
    fn drop(&mut self){
        let empty=self.commit_request.is_none()&&self.commit_publisher.is_none()&&self.commit_receipt.is_none()&&self.commit_outcome.is_none()&&self.commit_failure.is_none()&&self.commit_request_close.is_empty()&&self.snapshot_aliases.iter().all(Option::is_none)&&self.snapshot_close.is_none()&&self.snapshot_issuers.is_none()&&self.snapshot_issuer_close.iter().all(Option::is_none);
        assert!(std::thread::panicking()||empty,"original derived snapshot custody requires granted retirement");
        if empty{unsafe{ManuallyDrop::drop(&mut self.snapshot_aliases);ManuallyDrop::drop(&mut self.snapshot_close);ManuallyDrop::drop(&mut self.snapshot_issuers)}}
    }
}

impl<P,Mu: ::protocol::StoreMutationFor<P>> TimeTravelStoreState<P,Mu>{
    /// 🎟️ Whether discarded operations wait for an issuer the store has not yet lent.
    pub fn discard_issuer_missing(&self)->bool{self.discarded_factory.is_none()&&(!self.discarded.is_empty()||self.discarded_pending.is_some())}
    /// 🎟️ Adopts the store's operation retirement issuer for the discarded operations.
    pub fn adopt_discard_issuer(&mut self,factory:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mu>>){self.discarded_factory=Some(factory);}
    /// ♻️ Queues the retirement of a displaced snapshot so it retires without the store.
    pub fn queue_retirement(&mut self,owner:Box<dyn store::ErasedSnapshotRetirement>){self.retirements.push_back(owner);}
    /// 🧪️ Adopts one staged draft preview with its edited kind and replacement input, the custody a discard must retire.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub fn adopt_draft_preview(&mut self,kind:Mu,preview:store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>,input:protocol::InputReplacement){self.kind=Some(kind);self.preview=Some(preview);self.preview_input=Some(input);}
    /// 🧪️ Whether the draft preview, its replacement input and its edited kind are all retired.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub fn draft_preview_retired(&self)->bool{self.preview.is_none()&&self.preview_input.is_none()&&self.kind.is_none()}
    /// 🧪️ Whether a staged discard still holds its prepared store effects.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub fn discard_effects_held(&self)->bool{self.discard_effects.is_some()}
}

/// ⏭️ What one replay slice did: progress, a retry request, a completed report (the head is swapped in), or a fault.
#[doc(hidden)]
pub enum TimeTravelReplayStep {
    /// ⏳️ The turn could not fund the step: nothing ran and the replay owner is unchanged, so the next funded turn retries it.
    Unfunded,
    Pending { done: u32, total: u32, ownership:RetainedCloneProgress },
    Refused(ValueError),
    Completed(protocol::ReplayReport,RetainedCloneProgress),
    Faulted,
}

/// 🖼️ One preview slice leaves progress or publishes a complete selected-mutation projection.
#[doc(hidden)]
pub enum TimeTravelPreviewStep {
    Refused(ValueError),
    Pending,
    Progress(RetainedCloneProgress),
    Completed(Vec<protocol::MutationMessage>,RetainedCloneProgress),
}

/// 🌿️ How a finalize ended on its store; a finalize carries the encoded envelopes of every transition it authored (an
/// overwrite's `Supersede`; an alternative's pending-edit commit, `Branch` and scoped `Supersede`), in authoring order.
#[doc(hidden)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TimeTravelCommit {
    Pending,
    Finalized { receipt:semio_os_store_engine_replay::OriginalReplayPublicationReceipt },
    Stale,
    Blocked,
    Failed,
}

/// 📨️ One typed history-edit operation against the store a session edits.
#[doc(hidden)]
pub enum TimeTravelStoreCommand {
    Open { target: MutationId, current: Option<protocol::InputReplacement>, withdraw: bool },
    Adopt(bool),
    Rebuild(DslValue),
    Preview { target: MutationId, replacement: protocol::InputReplacement, drafts: protocol::HistoryInputDrafts, deadline_us: u64, clock: fn() -> Option<u64> },
    StepPreview { deadline_us: u64, clock: fn() -> Option<u64>,grant:RetainedCloneGrant },
    StartReplay { drafts: protocol::HistoryInputDrafts, from: MutationId },
    CancelReplay,
    CancelPreview,
    CloseOriginalSources { grant: RetainedCloneGrant },
    CloseSessionHandoff { grant: RetainedCloneGrant },
    StepReplay { deadline_us: u64, clock: fn() -> Option<u64>,grant:RetainedCloneGrant },
    StepCommit,
    /// 🚪️ A runtime close arriving mid-finalize retires the retained finalization through its close path.
    CloseCommit,
    Read(TimeTravelStage),
}

/// 📬️ What a [`TimeTravelStoreCommand`] answered.
#[doc(hidden)]
pub enum TimeTravelStoreOutput {
    Opened(Result<(TimeTravelEditor, protocol::InputReplacement), TimeTravelActionRefusal>),
    Rebuilt(Result<protocol::InputReplacement, String>),
    Previewed(TimeTravelPreviewStep),
    ReplayStarted(bool),
    Stepped(TimeTravelReplayStep),
    Committed(TimeTravelCommit),
    CommitRefused(semio_framework_job::OriginalTurnFailure),
    OriginalProgress(RetainedCloneProgress),
    OriginalReceivingProgress(RetainedCloneProgress),
    OriginalCloseRefused(semio_framework_job::OriginalTurnFailure),
    Read(Option<(store::os_store::snapshot_read::ErasedSnapshotRead, [u8; 32])>),
    Done,
}

fn recover_store_source(
    cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,demand:RetirementDemand,
    recover:impl FnOnce(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalRetirementFailure>,
)->TimeTravelStoreOutput{
    match cx.with_retained_loan(grant,|cx|cx.recover_native_receiving(demand,recover)){
        Ok(progress)=>TimeTravelStoreOutput::OriginalReceivingProgress(progress),
        Err(failure)=>TimeTravelStoreOutput::OriginalCloseRefused(failure),
    }
}

/// 🔎️ One store-only read a session takes synchronously.
#[doc(hidden)]
pub enum TimeTravelStoreQuery {
    Base,
    CommitCloseDemand(usize),
    Positions(Vec<MutationId>),
    ShownValue(TimeTravelStage),
}

/// 📬️ What a [`TimeTravelStoreQuery`] answered.
#[doc(hidden)]
pub enum TimeTravelQueryOutput {
    Base(TimeTravelBase),
    CommitCloseDemand(Result<RetirementDemand,ValueError>),
    Positions(Option<Vec<TimeTravelTarget>>),
    Value(Option<DslValue>),
}

impl<P, Mu> TimeTravelStoreState<P, Mu>
where
    P: ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + ::protocol::StoreState,
    Mu: ::protocol::StoreMutationFor<P>,
{
    pub(super) fn discarded_has_physical_capacity(&self)->bool{size_of::<Mu>()!=0&&self.discarded.capacity()!=0}
    pub(super) fn discarded_terminal_is_empty(&self)->bool{self.discarded.is_empty()&&!self.discarded_has_physical_capacity()}



    time_travel_store_fields! {
        label_of;
        0 => preview_base: absent(store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>);
        1 => preview_original: absent(Mu);
        2 => preview_source: absent(store::os_store::ArtifactMutationSource<Mu>);
        3 => preview_native_input: absent(semio_framework_value::retained_clone::RetainedOwnedProjection<Mu>);
        4 => preview_derived: absent(store::os_store::ArtifactDerivedOperation<P,Mu>);
        5 => preview_input_close: absent(Box<dyn store::ErasedSnapshotRetirement>);
        6 => preview_original_close: absent(Box<dyn store::ErasedSnapshotRetirement>);
        7 => preview_cancelled: fixed(bool = false);
        8 => preview_job_closing: fixed(bool = false);
        9 => replay_cancelled: fixed(bool = false);
        10 => finished_cancelled: fixed(bool = false);
        11 => discard_effects: absent(Box<discard_decision::TimeTravelDiscardStoreEffects<P,Mu>>);
        12 => label_of: fixed(fn(&Mu) -> LocalizedLabel = label_of);
        13 => staged: absent(Mu);
        14 => kind: absent(Mu);
        15 => kind_fallback: absent(&'static str);
        16 => staged_fallback: absent(&'static str);
        17 => preview: absent(store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>);
        18 => preview_job: absent(store::os_store::snapshot_read::ArtifactDerivedHistoryPreview<P, Mu>);
        19 => preview_input: absent(protocol::InputReplacement);
        20 => replay: absent(store::os_store::snapshot_read::ArtifactDerivedReplay<P, Mu>);
        21 => finished: absent(store::os_store::replay::EditReplayResult<P, Mu>);
        22 => commit_request: absent(store::HistoryFinalization);
        23 => commit_publisher: absent(Box<semio_os_store_engine_replay::OriginalReplayPublication<P,Mu>>);
        24 => commit_receipt: absent(semio_os_store_engine_replay::OriginalReplayPublicationReceipt);
        25 => commit_outcome: absent(TimeTravelCommit);
        26 => commit_failure: absent(semio_framework_job::OriginalTurnFailure);
        27 => commit_request_close: fixed(semio_framework_value::retained_clone::RetainedCloneClose = Default::default());
        28 => commit_stage: fixed(u8 = 0);
        29 => commit_closing: fixed(bool = false);
        30 => head: absent(store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>);
        31 => snapshot_aliases: wrapped_array(store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>, 8);
        32 => snapshot_issuers: wrapped((Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<P>>,Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mu>>));
        33 => snapshot_close: wrapped(Box<dyn store::ErasedSnapshotRetirement>);
        34 => snapshot_issuer_close: array(semio_framework_value::FactoryAuthority, 2);
        35 => retirements: fixed(VecDeque<Box<dyn store::ErasedSnapshotRetirement>> = VecDeque::new());
        36 => discarded: fixed(Vec<Mu> = Vec::new());
        37 => discarded_pending: absent(Mu);
        38 => discarded_active: absent(Box<dyn store::ErasedSnapshotRetirement>);
        39 => discarded_factory: absent(Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mu>>);
        40 => discarded_factory_close: absent(semio_framework_value::FactoryAuthority);
        41 => commit_resident: fixed(semio_os_store_engine_replay::OriginalReplayResident = Default::default());
    }

    /// 🏗️ Owners at rest, labelling the store's operations with `label_of`.
    pub fn new(label_of: fn(&Mu) -> LocalizedLabel) -> Self {
        Self { discard_effects:None,label_of, staged: None, kind: None,kind_fallback:None,staged_fallback:None, preview: None, preview_job: None, preview_input: None, preview_base:None,preview_original:None,preview_source:None,preview_native_input:None,preview_derived:None,preview_input_close:None,preview_original_close:None,preview_cancelled:false,preview_job_closing:false,replay_cancelled:false,finished_cancelled:false,replay: None, finished: None, commit_request:None,commit_resident:Default::default(),commit_publisher:None,commit_receipt:None,commit_outcome:None,commit_failure:None,commit_request_close:Default::default(),commit_stage:0,commit_closing:false, head: None, snapshot_aliases: ManuallyDrop::new(std::array::from_fn(|_|None)), snapshot_issuers: ManuallyDrop::new(None), snapshot_close: ManuallyDrop::new(None), snapshot_issuer_close: std::array::from_fn(|_|None), retirements: VecDeque::new(), discarded: Vec::new(), discarded_pending: None, discarded_active: None, discarded_factory: None, discarded_factory_close: None }
    }

    /// 🪞️ The snapshot the session shows at `stage`: the draft preview while editing; while replaying that preview — or,
    /// for a replay started from a review (Replay again, a restored draft, a moved base), the head reviewed last, so no
    /// window falls back to the committed document in between; the replayed head while reviewing.
    pub fn shown(&self, stage: TimeTravelStage) -> Option<&store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>> {
        match stage {
            TimeTravelStage::Inactive => None,
            TimeTravelStage::Editing => self.preview.as_ref(),
            TimeTravelStage::Replaying => self.preview.as_ref().or(self.head.as_ref()),
            TimeTravelStage::Reviewing | TimeTravelStage::Choosing | TimeTravelStage::Finalizing => self.head.as_ref(),
        }
    }

    fn snapshot_custody_available(&self, count:usize)->Result<(),Fault>{
        if self.snapshot_aliases.iter().filter(|slot|slot.is_none()).count()<count{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original derived snapshots await their granted retirement turn").into_fault())}
        Ok(())
    }

    pub fn retire(&mut self, store: &ArtifactStore<P, Mu>, snapshot: Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>) -> Result<(), Fault> {
        if let Some(snapshot)=snapshot {
            let slot=self.snapshot_aliases.iter_mut().find(|slot|slot.is_none()).expect("original snapshot custody was reserved before source publication");
            *slot=Some(snapshot);
            if self.snapshot_issuers.is_none() {
                match (store.owned_snapshot_retirement_factory(),store.owned_mutation_retirement_factory()) {
                    (Ok(snapshots),Ok(mutations))=>*self.snapshot_issuers=Some((Arc::clone(snapshots),Arc::clone(mutations))),
                    _=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"original derived snapshot retains its missing retirement issuer").into_fault()),
                }
            }
        }
        Ok(())
    }

    /// 🧷️ Whether any owner of a started preview is still unsettled: the one fact both the next selected input's refusal and the pump's pending-work answer read, so a driver cannot stop while the next input would be refused.
    pub(crate) fn preview_owners_live(&self)->bool{self.preview_job.is_some()||self.preview_derived.is_some()||self.preview_original.is_some()||self.preview_source.is_some()||self.preview_native_input.is_some()||self.preview_input_close.is_some()||self.preview_original_close.is_some()}

    fn cancel_preview(&mut self, store: &ArtifactStore<P, Mu>) -> Result<(), Fault> {
        self.preview_cancelled=true;
        if let Some(owner)=self.preview_derived.as_mut(){owner.cancel();}
        let base=self.preview_base.take();self.retire(store,base)?;
        if self.preview_original.is_some()&&self.discarded_factory.is_none(){self.discarded_factory=Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?));}
        Ok(())
    }

    fn cancel_replay(&mut self, _store: &ArtifactStore<P, Mu>) -> Result<(), Fault> {
        self.replay_cancelled=true;
        Ok(())
    }

    fn cancel_finished(&mut self,_store:&ArtifactStore<P,Mu>)->Result<(),Fault>{self.finished_cancelled=self.finished.is_some();Ok(())}

    pub fn discard(&mut self, op: Option<Mu>) {
        self.discarded.extend(op);
    }

    /// 🧽️ Drops what `stage` no longer shows: the kind outside `Editing`, the draft preview once the replay finished or
    /// the session left, the replay outside `Replaying`, every replay owner once it is inactive.
    pub fn settle(&mut self, store: &ArtifactStore<P, Mu>, stage: TimeTravelStage) -> Result<(), Fault> {
        let retiring=usize::from(stage!=TimeTravelStage::Editing&&self.preview_base.is_some())+usize::from(!matches!(stage,TimeTravelStage::Editing|TimeTravelStage::Replaying)&&self.preview.is_some())+usize::from(stage==TimeTravelStage::Inactive&&self.head.is_some());
        if retiring!=0{self.snapshot_custody_available(retiring)?}
        if stage != TimeTravelStage::Editing {
            if (self.kind.is_some() || self.staged.is_some()) && self.discarded_factory.is_none() {
                self.discarded_factory = Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?));
            }
            self.cancel_preview(store)?;
            self.kind_fallback=None;self.staged_fallback=None;
            let kind = self.kind.take();
            self.discard(kind);
            let staged = self.staged.take();
            self.discard(staged);
        }
        if !matches!(stage, TimeTravelStage::Editing | TimeTravelStage::Replaying) {
            let preview = self.preview.take();
            self.retire(store, preview)?;
        }
        if stage != TimeTravelStage::Replaying {
            self.cancel_replay(store)?;
        }
        if stage == TimeTravelStage::Inactive {
            self.commit_closing=self.finalizing();
            self.cancel_finished(store)?;
            let head = self.head.take();
            self.retire(store, head)?;
        }
        Ok(())
    }

    /// 🔎️ A store-only read.
    pub fn query(owners: Option<&Self>, store: &ArtifactStore<P, Mu>, query: TimeTravelStoreQuery) -> TimeTravelQueryOutput {
        match query {
            TimeTravelStoreQuery::CommitCloseDemand(body)=>TimeTravelQueryOutput::CommitCloseDemand(owners.map_or(Ok(Default::default()),|owners|owners.commit_close_demands(store,body))),
            TimeTravelStoreQuery::Base => TimeTravelQueryOutput::Base(TimeTravelBase { content_revision: store.content_revision() }),
            TimeTravelStoreQuery::Positions(targets) => TimeTravelQueryOutput::Positions(targets.into_iter().map(|target| store.mutation_position(&target).ok().map(|(position, _)| TimeTravelTarget { position: u32::try_from(position).unwrap_or(u32::MAX), mutation: target })).collect()),
            TimeTravelStoreQuery::ShownValue(stage) => TimeTravelQueryOutput::Value(owners.and_then(|owners| owners.shown(stage)).map(|shown| semio_framework_value::ToValue::to_value(shown.snapshot()))),
        }
    }

    /// 📨️ Runs one typed command against `store`.
    pub fn run(&mut self, store: &mut ArtifactStore<P, Mu>, command: TimeTravelStoreCommand,receiving:Option<&mut semio_framework_job::StepContext<'_>>) -> Result<TimeTravelStoreOutput, Fault> {
        Ok(match command {
            TimeTravelStoreCommand::Open { target, current, withdraw } => TimeTravelStoreOutput::Opened(self.open(store, &target, current.as_ref(), withdraw)),
            TimeTravelStoreCommand::Adopt(adopt) => {
                if (self.staged.is_some() || self.kind.is_some()) && self.discarded_factory.is_none() {
                    self.discarded_factory = Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?));
                }
                let staged = self.staged.take();let fallback=self.staged_fallback.take();
                match adopt {
                    true => {
                        self.kind_fallback=fallback;let previous = std::mem::replace(&mut self.kind, staged);
                        self.discard(previous);
                    }
                    false => self.discard(staged),
                }
                TimeTravelStoreOutput::Done
            }
            TimeTravelStoreCommand::Rebuild(candidate) => TimeTravelStoreOutput::Rebuilt(self.rebuild(store, candidate)),
            TimeTravelStoreCommand::Preview { target, replacement, drafts, deadline_us, clock } => {
                if self.preview_owners_live(){self.cancel_preview(store)?;return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original preview cancellation must settle before another selected input").into_fault());}
                self.cancel_preview(store)?;
                self.preview_job = Some(store.begin_derived_history_preview(target, drafts).map_err(|error| error.into_fault())?);
                self.preview_cancelled=false;
                self.preview_input = Some(replacement);
                TimeTravelStoreOutput::Previewed(TimeTravelPreviewStep::Pending)
            }
            TimeTravelStoreCommand::StepPreview { deadline_us, clock,grant } => {
                let cx=receiving.ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"history preview requires its original Job receiving issuer").into_fault())?;
                if self.preview_source_advancing(){
                    self.snapshot_custody_available(2)?;
                    let stepped=receive_step(cx,|native,_|self.preview_source.as_mut().unwrap().advance_chained(native,grant).map_err(ValueError::into_fault),|result|match result{Ok(step)=>step.progress(),Err(fault)=>fault.retained_progress,_=>Default::default()})?;
                    TimeTravelStoreOutput::Previewed(match stepped{Some(result)=>TimeTravelPreviewStep::Progress(result?.progress()),None=>TimeTravelPreviewStep::Pending})
                }else{
                    let stepped=receive_step(cx,|native,work|self.step_preview(store,deadline_us,clock,grant,native,work),|result|match result{Ok(TimeTravelPreviewStep::Progress(p)|TimeTravelPreviewStep::Completed(_,p))=>*p,Ok(TimeTravelPreviewStep::Refused(error))=>error.retained_progress(),Err(fault)=>fault.retained_progress,_=>Default::default()})?;
                    match stepped{Some(result)=>{if let Some(work)=self.preview_job.as_mut().and_then(|job|job.take_preparation_work()){cx.consume_fuel(work)}TimeTravelStoreOutput::Previewed(result?)},None=>TimeTravelStoreOutput::Previewed(TimeTravelPreviewStep::Pending)}
                }
            },            TimeTravelStoreCommand::StartReplay { drafts, from } => {
                if self.replay.is_some(){self.cancel_replay(store)?;return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original history replay must close before its replacement is admitted").into_fault())}
                self.cancel_finished(store)?;
                match store.begin_derived_report_replay(drafts, Some(from)) {
                    Ok(replay) => {
                        self.replay = Some(replay);self.replay_cancelled=false;
                        TimeTravelStoreOutput::ReplayStarted(true)
                    }
                    Err(_) => TimeTravelStoreOutput::ReplayStarted(false),
                }
            }
            TimeTravelStoreCommand::CloseOriginalSources { grant } => {
                let cx=receiving.ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"history source closure requires its original Job receiving context").into_fault())?;
                let finished=self.finished_cancelled&&self.finished.is_some();
                if !finished {
                    if let Some(preview)=self.preview_job.as_mut().filter(|_|self.preview_cancelled||self.preview_job_closing) {
                        if preview.pending_receiving_recovery(){
                            let body=grant.maximum_copy_bytes;
                            let demand=match preview.pending_receiving_demand(){Some(demand)=>demand,None=>store.derived_history_preview_retirement_demands(preview,body).map_err(ValueError::into_fault)?};
                            return Ok(recover_store_source(cx,grant,demand,|native|{let turn=preview.recover_receiving(body,native);preview.take_preparation_receipt();preview.take_preparation_work();turn}))
                        }
                    }else if let Some(replay)=self.replay.as_mut().filter(|replay|self.replay_cancelled&&replay.pending_receiving_recovery()){
                        let body=grant.maximum_copy_bytes;
                        let demand=match replay.pending_receiving_demand(){Some(demand)=>demand,None=>store.derived_report_replay_retirement_demands(replay,body).map_err(ValueError::into_fault)?};
                        return Ok(recover_store_source(cx,grant,demand,|native|{let turn=replay.recover_receiving(body,native);replay.take_preparation_receipt();replay.take_preparation_work();turn}))
                    }
                }
                let needs=self.store_sources_require_original_control();
                let outcome=if needs{
                    cx.with_original_source_effect(grant,|cx,effect|cx.with_native_retirement(|control|self.close_original_store_sources_with_control(store,effect,Some(control))))
                }else{
                    cx.with_original_effect(grant,|_,effect|self.close_original_store_sources_with_control(store,effect,None))
                }.map_err(ValueError::into_fault)?;
                let work=self.preview_job.as_mut().and_then(|owner|owner.take_preparation_work()).or_else(||self.replay.as_mut().and_then(|owner|owner.take_preparation_work()));
                let result=match outcome{Some((result,performed))=>{if performed==0{if let Some(work)=work{cx.consume_fuel(work)}}else{cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX))}result},None=>Ok(Default::default())};
                TimeTravelStoreOutput::OriginalProgress(result.map_err(ValueError::into_fault)?)
            },
            TimeTravelStoreCommand::CancelReplay => {
                self.cancel_replay(store)?;
                TimeTravelStoreOutput::Done
            }
            TimeTravelStoreCommand::CancelPreview => {
                self.cancel_preview(store)?;
                TimeTravelStoreOutput::Done
            }
            TimeTravelStoreCommand::CloseSessionHandoff { grant } => TimeTravelStoreOutput::OriginalProgress(
                self.close_session_handoff(store, grant).map_err(ValueError::into_fault)?,
            ),
            TimeTravelStoreCommand::StepReplay { deadline_us, clock,grant } => {
                let cx=receiving.ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"history replay requires its original Job receiving issuer").into_fault())?;
                let stepped=receive_step_issued(cx,|native,issued,work|self.step_replay(store,deadline_us,clock,grant.restricted_by(issued),native,work),|result|match result{Ok(TimeTravelReplayStep::Pending{ownership,..}|TimeTravelReplayStep::Completed(_,ownership))=>*ownership,Ok(TimeTravelReplayStep::Refused(error))=>error.retained_progress(),Err(fault)=>fault.retained_progress,_=>Default::default()})?;
                match stepped{Some(result)=>{if let Some(work)=self.replay.as_mut().and_then(|replay|replay.take_preparation_work()){cx.consume_fuel(work)}TimeTravelStoreOutput::Stepped(result?)},None=>TimeTravelStoreOutput::Stepped(TimeTravelReplayStep::Unfunded)}
            },
            TimeTravelStoreCommand::CloseCommit=>match receiving{Some(cx)=>{self.commit_closing=true;match self.step_commit(store,cx){Ok(outcome)=>TimeTravelStoreOutput::Committed(outcome),Err(failure)=>TimeTravelStoreOutput::CommitRefused(failure)}},None=>TimeTravelStoreOutput::CommitRefused(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"completed replay close requires its original Job continuation").into())},
            TimeTravelStoreCommand::StepCommit=>match receiving{Some(cx)=>match self.step_commit(store,cx){Ok(outcome)=>TimeTravelStoreOutput::Committed(outcome),Err(failure)=>TimeTravelStoreOutput::CommitRefused(failure)},None=>TimeTravelStoreOutput::CommitRefused(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"completed replay publication requires its original Job continuation").into())},
            TimeTravelStoreCommand::Read(stage) => TimeTravelStoreOutput::Read(match self.shown(stage) {
                Some(shown) => Some((store.snapshot_read_derived(shown).map_err(|error| error.into_fault())?, store.content_revision())),
                None => None,
            }),
        })
    }

    /// ✏️ The editor of `target` and its effective input before the session (its payload schema, input descriptors,
    /// validator and the value it starts from: `current`, its accepted draft, else its input); its kind is staged until
    /// the session adopts it. Refused for an unknown operation and for one whose inputs cannot be edited: it plans foreign
    /// steps, declares no input schema, or its schema describes no input the editor shows as a row over that value (design
    /// §22.20: an editor with zero rows never opens; a schema that cannot be read still opens, naming why) — unless the
    /// editor opens to `withdraw` it (a history row's Withdraw, design §22.1): then the store's supersede law decides
    /// ([`time_travel_admits_withdrawal`]), and an operation without editable inputs opens on an editor without inputs.
    /// An operation of a cross-document unit takes no supersession in this document alone (`AppliedMutation::unit`, the
    /// store's authoring law): its Withdraw answers the store's own refusal, its inputs are not editable.
    pub fn open(&mut self, store: &ArtifactStore<P, Mu>, target: &MutationId, current: Option<&protocol::InputReplacement>, withdraw: bool) -> Result<(TimeTravelEditor, protocol::InputReplacement), TimeTravelActionRefusal> {
        let refusal = if withdraw { TimeTravelActionRefusal::NotWithdrawable } else { TimeTravelActionRefusal::NotEditable };
        let row = store.applied_mutation(target).map_err(|_| TimeTravelActionRefusal::UnknownMutation)?;
        if row.unit.is_some() {
            return Err(if withdraw { TimeTravelActionRefusal::UnitSpansDocuments } else { TimeTravelActionRefusal::NotEditable });
        }
        let schema_id = store.envelope().schema.clone();
        let original = match row.supersession {
            Some(supersession) => supersession.replacement.clone(),
            None => protocol::InputReplacement::Input { schema: schema_id, payload: <Mu as ::protocol::OpBinary>::encode_op(row.operation).map_err(|_| refusal)? },
        };
        let decode = |replacement: &protocol::InputReplacement| match replacement {
            protocol::InputReplacement::Input { payload, .. } => <Mu as ::protocol::OpBinary>::decode_op(payload).ok(),
            protocol::InputReplacement::Withdrawn => None,
        };
        let owned_kind=decode(&original);let kind=owned_kind.as_ref().unwrap_or(row.operation);
        if self.discarded_factory.is_none(){self.discarded_factory=Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(|_|refusal)?));}
        let value = match decode(current.unwrap_or(&original)) {
            Some(op) => {
                let value = op.payload_value();
                self.discard(Some(op));
                value
            }
            None => kind.payload_value(),
        };
        let read = kind.input_schema().filter(|_| !kind.may_emit_foreign_steps()).map(|schema| (schema, mutation_input_defs(schema, &registered_input_schema_document)));
        let read = read.filter(|(_, inputs)| inputs.as_ref().map_or(true, |inputs| !time_travel_input_rows(inputs, &value).is_empty()));
        let admitted = if withdraw { time_travel_admits_withdrawal::<P, Mu>(row.operation) } else { read.is_some() };
        if !admitted {
            self.discard(owned_kind);
            return Err(refusal);
        }
        let (schema, inputs, inputs_refused, validator) = match read {
            Some((schema, read)) => {
                let (inputs, inputs_refused) = match read {
                    Ok(inputs) => (inputs, None),
                    Err(error) => (Vec::new(), Some(error)),
                };
                let documents = time_travel_schema_documents(schema);
                (Some(schema), inputs, inputs_refused, semio_framework_schema::OwnedJsonSchemaValidator::compile_with_documents(schema, &documents.iter().map(String::as_str).collect::<Vec<_>>()).map_err(|error| error.to_string()))
            }
            None => (None, Vec::new(), None, Err(TimeTravelLabel::RefusalNotEditable.en().to_string())),
        };
        let editor = TimeTravelEditor {
            target: target.clone(),
            position: u32::try_from(row.position).unwrap_or(u32::MAX),
            op_index: row.op_index,
            label: (self.label_of)(kind),
            schema,
            inputs,
            inputs_refused,
            validator,
            value,
            outcome: Vec::new(),
            refused: None,
            refused_as: "value",
        };
        self.staged_fallback=Some(kind.descriptor().semantic_kind);let previous=std::mem::replace(&mut self.staged,owned_kind);
        self.discard(previous);
        Ok((editor, original))
    }

    /// 🎚️ The validated draft payload `candidate` rebuilt into the edited kind and canonically encoded.
    pub fn rebuild(&mut self, store: &ArtifactStore<P, Mu>, candidate: DslValue) -> Result<protocol::InputReplacement, String> {
        if self.discarded_factory.is_none() {
            self.discarded_factory = Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(|error| error.to_string())?));
        }
        let op=match self.kind.as_ref(){Some(kind)=>kind.with_payload_value(candidate),None=>Mu::from_payload_value(self.kind_fallback.ok_or("the draft editor lost its original semantic kind")?,candidate)}.map_err(|error|error.to_string())?;
        let encoded = <Mu as ::protocol::OpBinary>::encode_op(&op);
        self.discard(Some(op));
        Ok(protocol::InputReplacement::Input { schema: store.envelope().schema.clone(), payload: encoded.map_err(|error| error.to_string())? })
    }

    /// ♻️ Returns genuine history loans to the same Store ledger under original incoming cleanup grants.
    fn store_sources_require_original_control(&self)->bool{self.preview_job.as_ref().is_some_and(|preview|preview.history_source.is_some()||preview.derived_operation.as_ref().is_some_and(|owner|owner.requires_original_control()))||self.replay.as_ref().is_some_and(|replay|replay.history_source.is_some()||replay.replacement_operation.is_some()||replay.failed_operation.as_ref().is_some_and(|owner|owner.requires_original_control())||replay.replay.as_ref().is_some_and(|owner|owner.requires_original_control()))}
    fn close_session_handoff(&mut self, store: &ArtifactStore<P, Mu>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        let Some(demand) = self.close_session_handoff_demand() else { return Ok(Default::default()) };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Ok(Default::default());
        }
        if self.discard_issuer_missing() {
            self.adopt_discard_issuer(Arc::clone(store.owned_mutation_retirement_factory()?));
        } else if self.snapshot_issuer_close.iter().all(Option::is_none)
            && self.snapshot_aliases.iter().any(Option::is_none)
            && (self.preview.is_some() || self.head.is_some())
        {
            store.owned_snapshot_retirement_factory()?;
            store.owned_mutation_retirement_factory()?;
            let snapshot = self.preview.take().or_else(|| self.head.take());
            self.retire(store, snapshot).map_err(|fault| ValueError::literal(
                semio_framework_value::ValueRefusalKind::InvariantViolated,
                "original history close lost admitted snapshot custody",
            ).with_retained_progress(fault.retained_progress))?;
        } else {
            if self.discarded_factory.is_none() {
                self.adopt_discard_issuer(Arc::clone(store.owned_mutation_retirement_factory()?));
            }
            self.discarded_pending = self.staged.take().or_else(|| self.kind.take());
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    fn close_original_store_sources_with_control(&mut self,store:&mut ArtifactStore<P,Mu>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,mut control:Option<&mut dyn semio_framework_value::OriginalRetirementControl>)->Result<RetainedCloneProgress,ValueError>{
      let grant=effect.grant();
      let preview=(self.preview_cancelled||self.preview_job_closing)&&self.preview_job.is_some();let replay=self.replay_cancelled&&self.replay.is_some();let finished=self.finished_cancelled&&self.finished.is_some();if !preview&&!replay&&!finished{return Ok(Default::default())}
      if self.retirements.len()==self.retirements.capacity(){let capacity=(self.retirements.len()+1)*size_of::<Box<dyn ErasedSnapshotRetirement>>();let released=self.retirements.capacity()*size_of::<Box<dyn ErasedSnapshotRetirement>>();if grant.maximum_items==0||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<released||grant.maximum_depth==0{return Ok(Default::default())}self.retirements.try_reserve_exact(1).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"history cleanup queue allocation refused"))?;return Ok(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:self.retirements.capacity()*size_of::<Box<dyn ErasedSnapshotRetirement>>(),released_bytes:released,..Default::default()})}
      if finished{if let Some((owner,p))=store.retire_finished_history_replay(&mut self.finished,grant)?{self.retirements.push_back(owner);self.finished_cancelled=false;return Ok(p)}return Ok(Default::default())}
      if preview{if let Some((owner,p))=match control.as_mut(){Some(control)=>store.retire_derived_history_preview_controlled(&mut self.preview_job,effect,*control),None=>store.retire_derived_history_preview(&mut self.preview_job,effect)}?{self.preview_job_closing=false;self.retirements.push_back(owner);return Ok(p)}return Ok(self.preview_job.as_mut().map_or(Default::default(),|owner|owner.take_preparation_receipt()))}
      if let Some((owner,p))=match control.as_mut(){Some(control)=>store.retire_derived_report_replay_controlled(&mut self.replay,effect,*control),None=>store.retire_derived_report_replay(&mut self.replay,effect)}?{self.retirements.push_back(owner);return Ok(p)}Ok(self.replay.as_mut().map_or(Default::default(),|owner|owner.take_preparation_receipt()))
    }
    /// 🖼️ One bounded prefix slice; only a completed preview displaces the last complete projection.
    fn step_preview(&mut self,store:&mut ArtifactStore<P,Mu>,deadline_us:u64,clock:fn()->Option<u64>,grant:RetainedCloneGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,maximum_work:u64)->Result<TimeTravelPreviewStep,Fault>{
        self.snapshot_custody_available(2)?;
        let idle=RetainedCloneProgress::default();let mut deadline=||clock().is_none_or(|now|now>=deadline_us);
        if self.preview_cancelled{return Ok(TimeTravelPreviewStep::Pending);}
        if self.preview_base.is_none(){let Some(job)=self.preview_job.as_mut()else{return Ok(TimeTravelPreviewStep::Pending)};
            let step=match store.step_derived_history_preview(job,grant,receiving,maximum_work,&mut deadline){Ok(step)=>step,Err(vcs::VcsError::InverseRefused(error))=>return Ok(TimeTravelPreviewStep::Refused(error)),Err(error)=>return Err(error.into_fault())};if !matches!(step,store::os_store::replay::ReplayStep::Finished(_)){return Ok(TimeTravelPreviewStep::Progress(job.take_preparation_receipt()));}
            if self.snapshot_issuers.is_none(){*self.snapshot_issuers=Some((Arc::clone(store.owned_snapshot_retirement_factory().map_err(ValueError::into_fault)?),Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?)));}
            self.preview_base=Some(store.finish_derived_history_preview(&mut self.preview_job).map_err(FaultFrom::into_fault)?);
            self.preview_job_closing=true;return Ok(TimeTravelPreviewStep::Progress(idle));
        }
        let Some(replacement)=self.preview_input.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"selected preview retains its original replacement").into_fault())};
        if matches!(replacement,protocol::InputReplacement::Withdrawn){let copy=size_of::<Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>>();if grant.maximum_items==0||grant.maximum_copy_bytes<copy{return Ok(TimeTravelPreviewStep::Pending);}let next=self.preview_base.take().unwrap();let previous=self.preview.replace(next);self.retire(store,previous)?;self.preview_cancelled=true;return Ok(TimeTravelPreviewStep::Completed(Vec::new(),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..idle}));}
        if self.preview_original.is_none()&&self.preview_source.is_none()&&self.preview_derived.is_none(){let protocol::InputReplacement::Input{payload,..}=replacement else{unreachable!()};if grant.maximum_items==0||grant.maximum_copy_bytes<payload.len()||payload.len()>4096{return Ok(TimeTravelPreviewStep::Pending);}if self.discarded_factory.is_none(){self.discarded_factory=Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?));}self.preview_original=Some(<Mu as ::protocol::OpBinary>::decode_op(payload).map_err(FaultFrom::into_fault)?);return Ok(TimeTravelPreviewStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:payload.len(),..idle}));}
        if self.preview_derived.is_none(){
            if self.preview_source.is_none(){let factory=store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?;let Some((source,p))=store::os_store::ArtifactMutationSource::<Mu>::admit(&mut self.preview_original,factory,grant).map_err(ValueError::into_fault)?else{return Ok(TimeTravelPreviewStep::Pending)};self.preview_source=Some(source);return Ok(TimeTravelPreviewStep::Progress(p));}
            if self.preview_native_input.is_none(){let source=self.preview_source.as_mut().unwrap();if !source.ready(){return Ok(TimeTravelPreviewStep::Pending)}return Ok(TimeTravelPreviewStep::Progress(source.take(&mut self.preview_native_input,grant).map_err(ValueError::into_fault)?.unwrap_or(idle)));}        }
        if self.preview_derived.is_none(){let p=store.begin_derived_operation(&mut self.preview_derived,self.preview_base.as_ref().unwrap(),&mut self.preview_native_input,0,store::os_store::ArtifactDerivedOperationMode::History,grant).map_err(ValueError::into_fault)?.unwrap_or(idle);return Ok(TimeTravelPreviewStep::Progress(p));}
        let owner=self.preview_derived.as_mut().unwrap();
        if owner.is_finished(){let Some(((next,messages),p))=store.take_derived_operation(owner,grant).map_err(ValueError::into_fault)?else{return Ok(TimeTravelPreviewStep::Pending)};let base=self.preview_base.take().unwrap();let result=if let Some(next)=next{self.retire(store,Some(base))?;next}else{base};let previous=self.preview.replace(result);self.retire(store,previous)?;self.preview_cancelled=true;if self.discarded_factory.is_none(){self.discarded_factory=Some(Arc::clone(store.owned_mutation_retirement_factory().map_err(ValueError::into_fault)?));}return Ok(TimeTravelPreviewStep::Completed(messages,p));}
        Ok(match store.step_derived_operation(owner,grant.maximum_copy_bytes,grant,receiving,&mut deadline){Ok(step)=>TimeTravelPreviewStep::Progress(step.progress()),Err(failure)=>TimeTravelPreviewStep::Refused(store::os_store::snapshot_read::failure_value_error(failure))})    }
    fn preview_source_advancing(&self)->bool{!self.preview_cancelled&&self.preview_base.is_some()&&self.preview_derived.is_none()&&self.preview_native_input.is_none()&&self.preview_source.as_ref().is_some_and(|source|!source.ready())}

    /// ⏭️ Steps the replay until `deadline_us` on `clock`; completion swaps the replayed head in and keeps the finished result.
    fn step_replay(&mut self, store: &mut ArtifactStore<P, Mu>, deadline_us: u64, clock: fn() -> Option<u64>,grant:RetainedCloneGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,work:u64) -> Result<TimeTravelReplayStep, Fault> {
        self.snapshot_custody_available(1)?;
        let Some(replay) = self.replay.as_mut() else { return Ok(TimeTravelReplayStep::Faulted) };
        let mut deadline = || clock().is_none_or(|now| now >= deadline_us);
        let stepped=store.step_derived_report_replay_batched(replay,grant,receiving,work,&mut deadline);
        Ok(match stepped {
            Ok(store::os_store::replay::ReplayStep::Pending(progress)) => TimeTravelReplayStep::Pending { done: progress.done, total: progress.total,ownership:replay.take_preparation_receipt() },
            Ok(store::os_store::replay::ReplayStep::Finished(_)) => {
                let ownership=replay.take_preparation_receipt();
                match store.finish_derived_report_replay(&mut self.replay).and_then(|(result, head)| store.replay_report(&result).map(|report| (result, head, report))) {
                    Ok((result, head, report)) => {
                        let previous = std::mem::replace(&mut self.head, head);
                        self.retire(store, previous)?;
                        self.cancel_finished(store)?;
                        self.finished = Some(result);self.finished_cancelled=false;
                        TimeTravelReplayStep::Completed(report,ownership)
                    }
                    Err(_) => TimeTravelReplayStep::Faulted,
                }
            }
            Err(vcs::VcsError::InverseRefused(error))=>TimeTravelReplayStep::Refused(error),
            Err(_) => {
                self.cancel_replay(store)?;
                TimeTravelReplayStep::Faulted
            }
        })
    }
}
//#endregion 🔖️StoreState

#[path="📬️finalize/🦀️.rs"]mod original_finalize;
