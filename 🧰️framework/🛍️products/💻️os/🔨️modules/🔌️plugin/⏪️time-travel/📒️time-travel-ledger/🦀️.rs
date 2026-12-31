//! 📒️ Time-travel ledger: the per-instance ledger hosting the pure session reducer, the supersede authoring records and the ledger operations. See [`super`].

use super::*;

//#region 🔖️Ledger
/// 🧯️ Consecutive turns without spend after which an owned replay or publication refuses as underfunded.
pub const TIME_TRAVEL_UNFUNDED_TURN_LIMIT:u32=256;
/// 🧯️ Counts consecutive owned turns that spent nothing, so a stock that cannot fund the next unit refuses typed instead of stalling; answers whether the limit is reached.
pub fn observe_turn_funding(unfunded_turns:&mut u32,progressed:bool)->bool{*unfunded_turns=if progressed{0}else{unfunded_turns.saturating_add(1)};*unfunded_turns>=TIME_TRAVEL_UNFUNDED_TURN_LIMIT}
/// 🧾️ The refusal an exhausted stock answers with.
pub fn time_travel_underfunded()->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"the job's retained stock cannot fund the next history unit")}

/// 🕰️ The ephemeral local-only history edit of one document instance (design §4 and §7): the pure session, the draft
/// editor, and the typed owners of the store the session edits — the document's own, or one composed member's (§12):
/// the preview the renderer reads while editing (state before the target with the draft), the running Report replay,
/// its finished result (whose head is the reviewing preview and whose report finalizes without replaying again), and
/// the owners still retiring. Nothing here is persisted or shared; closing the instance discards it.
pub struct TimeTravelLedger<A: ArtifactApp> {
    pub session: TimeTravelSession,
    pub pending_command: Option<semio_framework_time_travel::TimeTravelCommandCustody>,
    pub discard_cursor: Option<Box<semio_framework_time_travel::TimeTravelDiscardCursor>>,
    pub command_retirements: semio_framework_value_retirement_queue::RetirementQueue,
    pub finalize_outcome:Option<TimeTravelCommit>,pub authoring_finalization:bool,
    pub unfunded_turns:u32,
    pub command_receipt: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    pub session_retirement: Option<ControlledRetirement<TimeTravelSession>>,
    pub(super) session_retired: bool,
    pub editor: Option<TimeTravelEditor>,
    pub document: TimeTravelStoreState<A::Snapshot, A::Mutation>,
    pub member: Option<TimeTravelMemberSubject>,
    pub retiring: Vec<Box<dyn TimeTravelOwners>>,
    pub closing: bool,
    pub ui_dirty: bool,
    pub document_dirty: bool,
    pub refreshed_ms: u64,
    pub refreshed_done: u32,
    pub patch_due: bool,
    pub patch: Option<HistoryPatch>,
    pub reprojection_paused: bool,
    pub reprojection_fault: Option<(String, HistoryReprojectionKind)>,
    pub reprojection_refreshed_ms: u64,
    pub deferred_history_row: Option<String>,
    pub authoring: Option<SupersedeAuthoring<A::Snapshot, A::Mutation>>,
    pub history_unavailable: bool,
    pub turn_clock: fn() -> Option<u64>,
    pub queued: QueuedTimeTravelEffects,
}

/// ⏳️ The effects the driver could not admit yet because the live owner of their kind is still settling: at most one per owner kind, a newer one supersedes an older one, admitted on the next paid maintenance turn once the owner closed. See [`TimeTravelLedger`].
#[doc(hidden)]
#[derive(Default)]
pub struct QueuedTimeTravelEffects {
    pub preview: Option<(MutationId, protocol::InputReplacement)>,
    pub replay: Option<(Vec<protocol::SupersededInput>, MutationId)>,
}

impl QueuedTimeTravelEffects {
    pub fn is_empty(&self) -> bool {
        self.preview.is_none() && self.replay.is_none()
    }
}

/// ✍️ The undo or redo of a finalize being authored resumably: the Report replay of its inputs over the applied history,
/// stepped per reactor turn, and how it finalizes (unscoped, or within the history edit's own line).
#[doc(hidden)]
pub struct SupersedeAuthoring<P, Mu: ::protocol::Mutation<P>+Send+'static> {
    pub replay: Option<store::os_store::snapshot_read::ArtifactDerivedReplay<P, Mu>>,
    pub result:Option<store::os_store::replay::EditReplayResult<P,Mu>>,pub ready:bool,pub failure:Option<vcs::VcsError>,pub retirement:semio_framework_value::retained_clone::RetainedCloneClose,
    pub finalization: Option<store::HistoryFinalization>,
    pub closing:bool,
}

/// 🧮️ Where authoring the undo or redo of a finalize stands.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupersedeAuthored {
    Landed,
    Pending,
    Refused,
    Busy,
}

impl<A: ArtifactApp> Default for TimeTravelLedger<A> {
    fn default() -> Self {
        Self {
            session: TimeTravelSession::default(),
            pending_command: None,
            discard_cursor: None,
            command_retirements: Default::default(),
            finalize_outcome:None,authoring_finalization:false,
            unfunded_turns:0,
            command_receipt: None,
            session_retirement: None,
            session_retired: false,
            editor: None,
            document: TimeTravelStoreState::new(time_travel_mutation_label::<A>),
            member: None,
            retiring: Vec::new(),
            closing: false,
            ui_dirty: false,
            document_dirty: false,
            refreshed_ms: 0,
            refreshed_done: 0,
            patch_due: false,
            patch: None,
            reprojection_paused: false,
            reprojection_fault: None,
            reprojection_refreshed_ms: 0,
            deferred_history_row: None,
            authoring: None,
            history_unavailable: false,
            turn_clock: semio_framework_job::default_now_us,
            queued: QueuedTimeTravelEffects::default(),
        }
    }
}

impl<A: ArtifactApp> TimeTravelLedger<A> {


    /// 🧾️ The document's field inventory is flattened into the ledger's retained cursor.
    pub const INITIAL_FIELDS: usize = 28 + TimeTravelStoreState::<A::Snapshot, A::Mutation>::INITIAL_FIELDS;

    /// 📏️ The same caller pays each selected field or absent-value byte page.
    pub fn initial_field_demands(field: usize, byte: usize, body: usize) -> Result<RetirementDemand, ValueError> {
        let document_fields = TimeTravelStoreState::<A::Snapshot, A::Mutation>::INITIAL_FIELDS;
        if (10..10 + document_fields).contains(&field) {
            return TimeTravelStoreState::<A::Snapshot, A::Mutation>::initial_field_demands(field - 10, byte, body);
        }
        let field = if field < 10 { field } else { field - document_fields };
        let copy_bytes = match field {
            0 => 2 * size_of::<TimeTravelSession>(),
            1 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<semio_framework_time_travel::TimeTravelCommandCustody>(), byte, body.max(1))?,
            2 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<Box<semio_framework_time_travel::TimeTravelDiscardCursor>>(), byte, body.max(1))?,
            3 => 2 * size_of::<semio_framework_value_retirement_queue::RetirementQueue>(),
            4 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<TimeTravelCommit>(), byte, body.max(1))?,
            5 => 2 * size_of::<bool>(),
            6 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<(RetainedCloneGrant,RetainedCloneProgress)>(), byte, body.max(1))?,
            7 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<ControlledRetirement<TimeTravelSession>>(), byte, body.max(1))?,
            8 => 2 * size_of::<bool>(),
            9 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<TimeTravelEditor>(), byte, body.max(1))?,
            10 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<TimeTravelMemberSubject>(), byte, body.max(1))?,
            11 => 2 * size_of::<Vec<Box<dyn TimeTravelOwners>>>(),
            12 => 2 * size_of::<bool>(),
            13 => 2 * size_of::<bool>(),
            14 => 2 * size_of::<bool>(),
            15 => 2 * size_of::<u64>(),
            16 => 2 * size_of::<u32>(),
            17 => 2 * size_of::<bool>(),
            18 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<HistoryPatch>(), byte, body.max(1))?,
            19 => 2 * size_of::<bool>(),
            20 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<(String, HistoryReprojectionKind)>(), byte, body.max(1))?,
            21 => 2 * size_of::<u64>(),
            22 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<String>(), byte, body.max(1))?,
            23 => semio_framework_value::initialization::absent_chunk_bytes(semio_framework_value::initialization::absent_field_bytes::<SupersedeAuthoring<A::Snapshot, A::Mutation>>(), byte, body.max(1))?,
            24 => 2 * size_of::<bool>(),
            25 => 2 * size_of::<fn() -> Option<u64>>(),
            26 => 2 * size_of::<QueuedTimeTravelEffects>(),
            27 => 2 * size_of::<u32>(),
            _ => return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial ledger field cursor exceeds its inventory")),
        };
        Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 🧩️ Initializes exactly one selected original ledger range at its final address.
    ///
    /// # Safety
    /// The destination must remain private and uninitialized until every field and byte range has completed exactly once.
    pub unsafe fn initialize_field_at(target: *mut Self, field: usize, byte: usize, count: usize) -> Result<bool, ValueError> {
        let document_fields = TimeTravelStoreState::<A::Snapshot, A::Mutation>::INITIAL_FIELDS;
        if (10..10 + document_fields).contains(&field) {
            return unsafe { TimeTravelStoreState::<A::Snapshot, A::Mutation>::initialize_field_at(std::ptr::addr_of_mut!((*target).document), time_travel_mutation_label::<A>, field - 10, byte, count) };
        }
        let field = if field < 10 { field } else { field - document_fields };
        unsafe { match field {
            0 => { if byte != 0 || count < 2 * size_of::<TimeTravelSession>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).session).write(TimeTravelSession::default()); Ok(true) },
            1 => semio_framework_value::initialization::initialize_absent_field_at::<semio_framework_time_travel::TimeTravelCommandCustody>(std::ptr::addr_of_mut!((*target).pending_command), byte, count),
            2 => semio_framework_value::initialization::initialize_absent_field_at::<Box<semio_framework_time_travel::TimeTravelDiscardCursor>>(std::ptr::addr_of_mut!((*target).discard_cursor), byte, count),
            3 => { if byte != 0 || count < 2 * size_of::<semio_framework_value_retirement_queue::RetirementQueue>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).command_retirements).write(Default::default()); Ok(true) },
            4 => semio_framework_value::initialization::initialize_absent_field_at::<TimeTravelCommit>(std::ptr::addr_of_mut!((*target).finalize_outcome), byte, count),
            5 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).authoring_finalization).write(false); Ok(true) },
            6 => semio_framework_value::initialization::initialize_absent_field_at::<(RetainedCloneGrant,RetainedCloneProgress)>(std::ptr::addr_of_mut!((*target).command_receipt), byte, count),
            7 => semio_framework_value::initialization::initialize_absent_field_at::<ControlledRetirement<TimeTravelSession>>(std::ptr::addr_of_mut!((*target).session_retirement), byte, count),
            8 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).session_retired).write(false); Ok(true) },
            9 => semio_framework_value::initialization::initialize_absent_field_at::<TimeTravelEditor>(std::ptr::addr_of_mut!((*target).editor), byte, count),
            10 => semio_framework_value::initialization::initialize_absent_field_at::<TimeTravelMemberSubject>(std::ptr::addr_of_mut!((*target).member), byte, count),
            11 => { if byte != 0 || count < 2 * size_of::<Vec<Box<dyn TimeTravelOwners>>>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).retiring).write(Vec::new()); Ok(true) },
            12 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).closing).write(false); Ok(true) },
            13 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).ui_dirty).write(false); Ok(true) },
            14 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).document_dirty).write(false); Ok(true) },
            15 => { if byte != 0 || count < 2 * size_of::<u64>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).refreshed_ms).write(0); Ok(true) },
            16 => { if byte != 0 || count < 2 * size_of::<u32>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).refreshed_done).write(0); Ok(true) },
            17 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).patch_due).write(false); Ok(true) },
            18 => semio_framework_value::initialization::initialize_absent_field_at::<HistoryPatch>(std::ptr::addr_of_mut!((*target).patch), byte, count),
            19 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).reprojection_paused).write(false); Ok(true) },
            20 => semio_framework_value::initialization::initialize_absent_field_at::<(String, HistoryReprojectionKind)>(std::ptr::addr_of_mut!((*target).reprojection_fault), byte, count),
            21 => { if byte != 0 || count < 2 * size_of::<u64>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).reprojection_refreshed_ms).write(0); Ok(true) },
            22 => semio_framework_value::initialization::initialize_absent_field_at::<String>(std::ptr::addr_of_mut!((*target).deferred_history_row), byte, count),
            23 => semio_framework_value::initialization::initialize_absent_field_at::<SupersedeAuthoring<A::Snapshot, A::Mutation>>(std::ptr::addr_of_mut!((*target).authoring), byte, count),
            24 => { if byte != 0 || count < 2 * size_of::<bool>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).history_unavailable).write(false); Ok(true) },
            25 => { if byte != 0 || count < 2 * size_of::<fn() -> Option<u64>>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).turn_clock).write(semio_framework_job::default_now_us); Ok(true) },
            26 => { if byte != 0 || count < 2 * size_of::<QueuedTimeTravelEffects>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).queued).write(QueuedTimeTravelEffects::default()); Ok(true) },
            27 => { if byte != 0 || count < 2 * size_of::<u32>() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial field requires its complete admitted extent")); } std::ptr::addr_of_mut!((*target).unfunded_turns).write(0); Ok(true) },
            _ => Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "initial ledger field cursor exceeds its inventory")),
        } }
    }




    /// ⏱️ Replaces the clock every driver turn reads its wall deadline from (laws drive a counted clock).
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn set_turn_clock(&mut self, clock: fn() -> Option<u64>) {
        self.turn_clock = clock;
    }

    /// 🕰️ The pure session state.
    pub fn session(&self) -> &TimeTravelSession {
        &self.session
    }

    /// 🎟️ Transfers the original caller-funded command receipt to its mounted parent.
    pub fn take_command_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.command_receipt.take()}

    /// 📨️ Borrows whether the mounted caller still owns an unconsumed original command receipt.
    pub fn has_command_receipt(&self)->bool{self.command_receipt.is_some()}
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn original_close_diagnostic(&self)->String{format!("closing={} sessionRetired={} sessionOwner={} sessionUntouched={} sessionEmpty={} sessionDemand={:?} commandReceipt={} pendingCommand={} discardCursor={} documentEmpty={} member={} authoring={} patch={} commandRetirementsEmpty={}",self.closing,self.session_retired,self.session_retirement.is_some(),self.session_retirement.as_ref().is_some_and(|owner|owner.original_is_untouched()),self.session_retirement.as_ref().is_none_or(|owner|owner.terminal_is_empty()),self.session_retirement_demands(32768),self.command_receipt.is_some(),self.pending_command.is_some(),self.discard_cursor.is_some(),self.document.terminal_is_empty(),self.member.is_some(),self.authoring.is_some(),self.patch.is_some(),self.command_retirements.terminal_is_empty())+&format!(" documentFrontier aliases={} snapshotClose={} issuers={} issuerClose={} discardedLen={} discardedCap={} discardedPending={} discardedActive={} discardedFactory={} discardedFactoryClose={} effects={} staged={} kind={} preview={} previewJob={} previewInput={} replay={} finished={} head={}",self.document.snapshot_aliases.iter().filter(|slot|slot.is_some()).count(),self.document.snapshot_close.is_some(),self.document.snapshot_issuers.is_some(),self.document.snapshot_issuer_close.iter().filter(|slot|slot.is_some()).count(),self.document.discarded.len(),self.document.discarded.capacity(),self.document.discarded_pending.is_some(),self.document.discarded_active.is_some(),self.document.discarded_factory.is_some(),self.document.discarded_factory_close.is_some(),self.document.discard_effects.is_some(),self.document.staged.is_some(),self.document.kind.is_some(),self.document.preview.is_some(),self.document.preview_job.is_some(),self.document.preview_input.is_some(),self.document.replay.is_some(),self.document.finished.is_some(),self.document.head.is_some())}

    /// 🔭️ Exposes the original replay and finalization frontiers to mounted tests.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn original_history_diagnostic(&self) -> String {
        let preview = self.document.preview_job.as_ref().map(|owner| {
            let replacement=owner.replacement.operation.map(|_|(owner.replacement.receiving.retains_source(),owner.replacement.receiving.ready()));
            (owner.cursor,owner.operation,owner.progress(),owner.operation_adopted,owner.history_input.is_some(),replacement)
        });
        let replay = self.document.replay.as_ref().map(|owner| {
            let plan = owner.plan.as_ref().map(|plan| (plan.native_phase, plan.native_row, plan.cursor));
            let fold = owner.replay.as_ref().map(|fold| (fold.cursor, fold.operation, fold.original_preparation_ready(), fold.prepared_operation.is_some(), fold.progress()));
            (plan, fold, owner.history_operation, owner.history_input.is_some(), owner.target_operation, owner.replacement_phase, owner.replacement.retains_source(), owner.replacement.ready(), owner.operation_preparation_progress())
        });
        let publisher=self.document.original_publication_phase();
        let refusal=&self.document.commit_failure;
        format!("preview={preview:?} replay={replay:?} publisher={publisher:?} refusal={refusal:?} finalizeStage={} finalizeClosing={} finalizeActive={} finalizeOutcome={}", self.document.commit_stage, self.document.commit_closing, self.document.finalizing(), self.finalize_outcome.is_some())
    }

    /// 📊️ Names the original replay or publication phase without allocating during fixture measurement.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn original_history_census_phase(&self) -> u8 {
        if let Some(phase)=self.document.original_publication_phase().filter(|phase|*phase<16){return phase}
        if let Some(derived)=self.authoring.as_ref().and_then(|owner|owner.replay.as_ref()){
            let Some(replay)=derived.replay.as_ref()else{return 22};
            return if replay.operation_message_settlement.is_some(){21}else if replay.operation_retirement.is_some(){19}else if replay.operation_preparation.is_some(){16}else if replay.prepared_operation.is_some(){20}else if replay.original_preparation_ready(){23}else{24};
        }
        17
    }

    /// ✏️ The draft editor while a mutation is being edited.
    pub fn editor(&self) -> Option<&TimeTravelEditor> {
        self.editor.as_ref()
    }

    /// ✏️ The draft editor for a law that exercises a descriptor the fixture app's leaves do not declare.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn editor_mut(&mut self) -> Option<&mut TimeTravelEditor> {
        self.editor.as_mut()
    }

    /// 🔗️ The ids every `Reference` input of the open draft holds, per selection domain the input declares (draft order,
    /// each id once) — what a render highlights while the draft targets entities; empty while no draft editor is open.
    pub fn draft_references(&self) -> BTreeMap<String, Vec<String>> {
        let mut references: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let Some(editor) = self.editor.as_ref() else { return references };
        for row in time_travel_input_rows(&editor.inputs, &editor.value) {
            let ArgSchema::Reference { domain: Some(domain), .. } = &row.input.schema else { continue };
            let ids = references.entry(domain.clone()).or_default();
            let held: Vec<String> = match &row.value {
                DslValue::Array(items) => items.iter().filter_map(reference_id_text).collect(),
                other => reference_id_text(other).into_iter().collect(),
            };
            for id in held {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        references
    }

    /// 🚦️ Whether a history edit is open on this instance.
    pub fn is_active(&self) -> bool {
        self.session.stage != TimeTravelStage::Inactive
    }

    /// 🧊️ Artifact-lane app commands, owned-child edits, agent transactions and history-lane verbs are refused with
    /// `timeTravel.frozen` while a history edit is open; selection, view and remote ingest keep working.
    pub fn freezes_local_emits(&self) -> bool {
        self.is_active()
    }

    /// 🪞️ The document every render seam reads: while editing, the state before the edited mutation with its draft
    /// (downstream not applied); while reviewing, the replayed head; otherwise the tool run overlay or `committed`.
    /// A poll, a command and a context menu keep deciding over what landed, never over this preview.
    /// A session on a composed member leaves the parent document as it is: the member's preview reaches the render seams
    /// through [`Self::render_children_or`].
    pub fn render_snapshot_or<'a>(&'a self, tool_runs: &'a ToolRunLedger<A>, committed: &'a Arc<A::Snapshot>, child_generation: u64) -> &'a Arc<A::Snapshot> {
        match (self.session.stage, self.member.is_some()) {
            (TimeTravelStage::Inactive, _) | (_, true) => tool_runs.overlay_or(committed, child_generation),
            (stage, false) => self.document.shown(stage).map(store::os_store::snapshot_read::ArtifactDerivedSnapshot::snapshot_owner).unwrap_or(committed),
        }
    }

    /// 🪞️ The composed children every render seam reads: while a session on a member shows that member's preview or
    /// replayed head, the live children with that member in its place (design §12); otherwise the member tool run's composed
    /// read or `live` (`ToolRunLedger::children_or`).
    pub fn render_children_or<'a>(&'a self, tool_runs: &'a ToolRunLedger<A>, live: &'a ChildContentView) -> &'a ChildContentView {
        self.member.as_ref().and_then(|member| member.children.as_ref()).filter(|_| self.is_active()).unwrap_or_else(|| tool_runs.children_or(live))
    }

    /// ⏯️ Whether the store the session edits holds a running replay.
    pub fn replaying(&self) -> bool {
        match self.member.as_ref() {
            None => TimeTravelOwners::replaying(&self.document),
            Some(member) => member.owners.as_deref().is_some_and(TimeTravelOwners::replaying),
        }
    }

    /// 🧷️ Whether the store the session edits still holds a preview owner that has not settled.
    pub fn preview_live(&self) -> bool {
        match self.member.as_ref() {
            None => TimeTravelOwners::preview_live(&self.document),
            Some(member) => member.owners.as_deref().is_some_and(TimeTravelOwners::preview_live),
        }
    }

    pub fn preview_progress(&self) -> Option<store::os_store::replay::ReplayProgress> {
        match self.member.as_ref() {
            None => self.document.preview_progress(),
            Some(member) => member.owners.as_deref().and_then(TimeTravelOwners::preview_progress),
        }
    }

    pub fn processed(&self) -> Option<u32> {
        match self.member.as_ref() {
            None => self.document.processed(),
            Some(member) => member.owners.as_deref().and_then(TimeTravelOwners::processed),
        }
    }

    /// 🧩️ The composed member store the session edits (`<slot>/<childId>`), `None` for the document's own.
    pub fn member_store(&self) -> Option<String> {
        self.member.as_ref().map(TimeTravelMemberSubject::store)
    }

    /// 🧹️ Every typed owner set the ledger holds: the document's, the member's being edited, and the members' still
    /// retiring after the session left them.
    pub fn owners(&self) -> impl Iterator<Item = &dyn TimeTravelOwners> {
        std::iter::once(&self.document as &dyn TimeTravelOwners).chain(self.member.iter().filter_map(|member| member.owners.as_deref())).chain(self.retiring.iter().map(|owners| &**owners))
    }

    /// 🏃️ Whether a driver turn has work: a live replay, an undo or redo of a finalize being authored, retirement, an owed
    /// UI scope or an owed history patch.
    pub fn has_pending_work(&self) -> bool {
        if self.finalize_outcome.is_some(){return true}
        let replaying = self.session.stage == TimeTravelStage::Replaying && self.owners().any(TimeTravelOwners::replaying);
        self.member.as_ref().is_some_and(|_|self.closing||self.session.stage==TimeTravelStage::Inactive) || self.review_children_pending() || self.command_receipt.is_some() || self.pending_command.is_some() || self.discard_cursor.is_some() || !self.command_retirements.terminal_is_empty() || replaying || self.authoring.is_some() || self.owners().any(TimeTravelOwners::has_pending_work) || !self.queued.is_empty() || self.is_ui_dirty() || self.patch_due || self.patch.is_some()
    }

    pub fn review_children_pending(&self)->bool{
        self.member.as_ref().is_some_and(|member|match member.review_children.as_ref(){Some(review)=>self.closing||review.base!=self.session.base||!matches!(self.session.stage,TimeTravelStage::Editing|TimeTravelStage::Reviewing)||self.session.stage==TimeTravelStage::Reviewing&&(review.generation!=self.session.generation||member.children.as_ref().is_none_or(|view|!review.view.same_owner(view))),None=>!self.closing&&self.session.stage==TimeTravelStage::Reviewing&&member.children.is_some()})
    }

    /// 📨️ Pays the original received command slot while retaining unadmitted input in its caller.
    pub fn stage_time_travel_command(&mut self,original:&mut Option<TimeTravelEvent>,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,ValueError>{
        if self.command_receipt.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"actor original command receipt awaits its caller"))}
        if self.closing||self.pending_command.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"actor already retains an original pending command"))}
        let parent_copy=size_of::<Option<semio_framework_time_travel::TimeTravelCommandCustody>>();
        if grant.maximum_copy_bytes<parent_copy||grant.maximum_depth<2{return Ok(None)}
        let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent_copy,maximum_depth:grant.maximum_depth-1,..grant};
        let Some((owner,mut receipt))=semio_framework_time_travel::TimeTravelCommandCustody::admit_original(original,child)?else{return Ok(None)};
        if !receipt.fits(child){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original command admission exceeded its caller"))}
        receipt.copied_bytes+=parent_copy;self.pending_command=Some(owner);Ok(Some(receipt))
    }

    /// 🫥️ Whether the document holds no history because a pure command hydrated its head alone
    /// (`📓️api-stepped-document-load.md` §4): history verbs and queries answer `pure.history-unavailable`.
    pub fn history_unavailable(&self) -> bool {
        self.history_unavailable
    }

    /// 🫥️ Marks the document as hydrated head-only (`true`) or loaded with its history (`false`).
    pub fn set_history_unavailable(&mut self, unavailable: bool) {
        self.history_unavailable = unavailable;
    }

    /// ⏸️ Whether the user paused the replay of a waiting remote history change.
    pub fn reprojection_paused(&self) -> bool {
        self.reprojection_paused
    }

    /// ✍️ Whether the undo or redo of a finalize is still replaying before it commits.
    pub fn authoring_pending(&self) -> bool {
        self.authoring.is_some()
    }

    /// 🚩️ Whether a session change still owes the host a UI scope.
    pub fn is_ui_dirty(&self) -> bool {
        self.ui_dirty || self.document_dirty
    }

    /// 🧾️ The history patch a driver turn prepared for the next unsolicited UI progress frame, so replay progress
    /// and stage changes reach every host's band without a dispatch.
    pub fn take_patch(&mut self) -> Option<HistoryPatch> {
        self.patch.take()
    }

    /// 🧾️ Whether a prepared history patch still waits for its unsolicited UI progress frame.
    pub fn has_patch(&self) -> bool {
        self.patch.is_some()
    }

    /// 🎯️ The scope a session change dirties: every body once when the rendered document was swapped, else the
    /// history body and the per-window engagement chips.
    pub fn dirty_scope(&self) -> UiDirtyScope {
        if self.document_dirty {
            return UiDirtyScope::Full;
        }
        UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![FRAMEWORK_HISTORY_BODY_KEY.to_string()], utilities: false, tools: false, engagements: true, measures: false, labels: false }
    }

    /// ✍️ The accepted drafts keyed by target, the shape every store read takes.
    pub fn accepted_drafts(&self) -> protocol::HistoryInputDrafts {
        self.session.accepted.iter().map(|draft| (draft.target.mutation.clone(), draft.replacement.clone())).collect()
    }

    pub fn replace_editor(&mut self, editor: Option<TimeTravelEditor>) {
        self.editor = editor;
    }

    /// 🧹️ One bounded retirement unit of the first typed owner set still retiring; `None` when nothing retires. A member
    /// owner set the session already left is dropped once it is terminal-empty.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let demand=self.pending_command_retirement_demands(body)?;
        if demand!=RetirementDemand::default(){return Ok(demand);}
        let demand=self.session_retirement_demands(body)?;
        if demand!=RetirementDemand::default(){return Ok(demand);}
        let demand=self.document.retirement_demands(body)?;
        if demand!=RetirementDemand::default(){return Ok(demand);}
        if let Some(owners)=self.member.as_ref().and_then(|member|member.owners.as_ref()){let demand=owners.retirement_demands(body)?;if demand!=RetirementDemand::default(){return Ok(demand);}}
        if let Some(owners)=self.retiring.last(){return if owners.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of_val(owners.as_ref()),depth:1,..Default::default()})}else{owners.retirement_demands(body)};}
        if self.retiring.capacity()!=0{return Ok(RetirementDemand{release_bytes:self.retiring.capacity()*size_of::<Box<dyn TimeTravelOwners>>(),depth:1,..Default::default()});}
        Ok(Default::default())
    }
    pub fn requires_original_control(&self)->bool{self.document.requires_original_control()||self.member.as_ref().and_then(|member|member.owners.as_ref()).is_some_and(|owners|owners.requires_original_control())||self.retiring.iter().any(|owners|owners.requires_original_control())}
    pub fn retire_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneStep>,Fault>{self.retire_step_with_control(effect,None)}
    pub fn retire_step_controlled(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,control:&mut dyn semio_framework_value::OriginalRetirementControl)->Result<Option<RetainedCloneStep>,Fault>{self.retire_step_with_control(effect,Some(control))}
    fn retire_step_with_control(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,mut control:Option<&mut dyn semio_framework_value::OriginalRetirementControl>)->Result<Option<RetainedCloneStep>,Fault>{
        let grant=effect.grant();
        if grant.maximum_items==0{return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
        if let Some(step)=self.pending_command_retirement_step(effect).map_err(ValueError::into_fault)?{return Ok(Some(step));}
        if let Some(step)=self.session_retirement_step(effect).map_err(ValueError::into_fault)?{return Ok(Some(step));}
        if let Some(step)=match control.as_mut(){Some(control)=>self.document.retire_step_controlled(effect,*control),None=>self.document.retire_step(effect)}?{return Ok(Some(RetainedCloneStep::Progress(step.progress())));}
        if let Some(owners)=self.member.as_mut().and_then(|member|member.owners.as_mut()){if let Some(step)=match control.as_mut(){Some(control)=>owners.retire_step_controlled(effect,*control),None=>owners.retire_step(effect)}?{return Ok(Some(RetainedCloneStep::Progress(step.progress())));}}
        if let Some(owners)=self.retiring.last_mut(){
            if !owners.terminal_is_empty(){return match control.as_mut(){Some(control)=>owners.retire_step_controlled(effect,*control),None=>owners.retire_step(effect)}.map(|step|step.map(|step|RetainedCloneStep::Progress(step.progress())));}
            let demand=self.retirement_demands(grant.maximum_copy_bytes).map_err(ValueError::into_fault)?;
            if grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
            drop(self.retiring.pop());return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})));
        }
        if self.retiring.capacity()!=0{let bytes=self.retiring.capacity()*size_of::<Box<dyn TimeTravelOwners>>();if grant.maximum_release_bytes<bytes||grant.maximum_depth==0{return Ok(Some(RetainedCloneStep::Progress(Default::default())));}drop(std::mem::take(&mut self.retiring));return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()})));}
        Ok(None)
    }

    /// 🚪️ Document close, instance retirement or reload: the session vanishes with every draft (ephemeral state). The
    /// typed owners settle at the runtime's close step, which reaches their stores.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.document.begin_session_close();
        if let Some(owners) = self.member.as_mut().and_then(|member| member.owners.as_deref_mut()) {
            owners.begin_session_close();
        }
    }

    /// 📏️ Quotes only cancellation flags on the ledger and its mounted store owners.
    pub fn begin_close_demand(&self) -> RetirementDemand {
        let member = self.member.as_ref().and_then(|member| member.owners.as_deref());
        RetirementDemand {
            copy_bytes: size_of::<bool>() + self.document.close_session_begin_bytes()
                + member.map_or(0, TimeTravelOwners::close_session_begin_bytes),
            depth: 1,
            ..Default::default()
        }
    }

    /// 🔎️ Names the first field that keeps the ledger from being terminal-empty; `None` when it is.
    pub fn residue(&self) -> Option<&'static str> {
        let held=[(self.finalize_outcome.is_some(),"finalize outcome"),(self.closing&&!self.session_retired,"unretired closing session"),(self.command_receipt.is_some(),"command receipt"),(self.pending_command.is_some(),"pending command"),(self.discard_cursor.is_some(),"discard cursor"),(!self.command_retirements.terminal_is_empty(),"command retirements"),(self.session_retirement.is_some(),"session retirement"),(self.is_active(),"active session"),(self.session.accepted.capacity()!=0,"accepted rows"),(self.session.pending.is_some(),"pending row"),(self.session.report.is_some(),"replay report"),(self.session.fault.is_some(),"session fault"),(self.editor.is_some(),"editor"),(self.member.is_some(),"member"),(self.authoring.is_some(),"authoring frontier"),(self.patch.is_some(),"patch"),(self.reprojection_fault.is_some(),"reprojection fault"),(self.deferred_history_row.is_some(),"deferred history row"),(self.retiring.capacity()!=0,"retiring owners"),(!self.owners().all(TimeTravelOwners::terminal_is_empty),"typed owners")];
        held.into_iter().find_map(|(held,name)|held.then_some(name))
    }

    pub fn terminal_is_empty(&self) -> bool { self.residue().is_none() }

    /// 👉️ The first mutation, in replay order, whose outcome blocks finalizing (`MergePolicy::Normal`, the floor
    /// `ReplayReport::blocks_finalize` reads): what the status names as the next problem (design §22.2); `None` while the
    /// session's report does not block.
    pub fn next_problem(&self) -> Option<String> {
        self.session.report.as_ref()?.outcomes.iter().find(|outcome| outcome.worst.is_some_and(|worst| protocol::MergePolicy::Normal.rejects(worst))).map(|outcome| outcome.mutation_id.0.clone())
    }

    /// ⏪️ The session status every host renders its band from (design §10); `None` while inactive.
    pub fn status(&self) -> Option<HistoryTimeTravel> {
        let session = &self.session;
        let stage = match session.stage {
            TimeTravelStage::Inactive => return None,
            TimeTravelStage::Editing => HistoryTimeTravelStage::Editing,
            TimeTravelStage::Replaying => HistoryTimeTravelStage::Replaying,
            TimeTravelStage::Reviewing => HistoryTimeTravelStage::Reviewing,
            TimeTravelStage::Choosing => HistoryTimeTravelStage::Choosing,
            TimeTravelStage::Finalizing => HistoryTimeTravelStage::Finalizing,
        };
        let preview_progress = (session.stage == TimeTravelStage::Editing).then(|| self.preview_progress()).flatten();
        let replay_progress = session.progress.filter(|progress| progress.total > 0);
        Some(HistoryTimeTravel {
            session_id: session.id.to_string(),
            generation: session.generation,
            stage,
            target: session.pending.as_ref().map(|pending| pending.target.mutation.0.clone()),
            target_label: self.editor.as_ref().map(|editor| editor.label.clone()),
            done: preview_progress.map(|progress| progress.done).or_else(|| replay_progress.map(|progress| progress.done)),
            total: preview_progress.map(|progress| progress.total).or_else(|| replay_progress.map(|progress| progress.total)),
            processed: (session.stage == TimeTravelStage::Replaying).then(|| self.processed()).flatten(),
            worst: session.report.as_ref().and_then(|report| report.worst),
            blocking: session.report.as_ref().is_some_and(protocol::ReplayReport::blocks_finalize),
            fault: session.fault.clone(),
            accepted_count: u32::try_from(session.accepted.len()).unwrap_or(u32::MAX),
            review: session.review().map(|review| match review {
                TimeTravelReview::NoChanges => HistoryTimeTravelReview::NoChanges,
                TimeTravelReview::NeedsReplay => HistoryTimeTravelReview::NeedsReplay,
                TimeTravelReview::Blocked => HistoryTimeTravelReview::Blocked,
                TimeTravelReview::Ready => HistoryTimeTravelReview::Ready,
            }),
            rerunnable: session.rerun_refusal().is_none(),
            next_problem: self.next_problem().map(|mutation_id| HistoryTimeTravelProblem { mutation_id, store: self.member_store() }),
        })
    }

    /// 👥️ The ephemeral shared summary of the open session a host stamps on `PresencePeer.history_edit`: the mutation
    /// being edited (else the newest accepted draft's), the stage and the accepted draft count; `None` while inactive.
    pub fn presence(&self) -> Option<protocol::PresenceHistoryEdit> {
        let session = &self.session;
        let stage = match session.stage {
            TimeTravelStage::Inactive => return None,
            TimeTravelStage::Editing => protocol::PresenceHistoryEditStage::Editing,
            TimeTravelStage::Replaying => protocol::PresenceHistoryEditStage::Replaying,
            TimeTravelStage::Reviewing => protocol::PresenceHistoryEditStage::Reviewing,
            TimeTravelStage::Choosing => protocol::PresenceHistoryEditStage::Choosing,
            TimeTravelStage::Finalizing => protocol::PresenceHistoryEditStage::Finalizing,
        };
        let mutation_id = self.editor.as_ref().map(|editor| editor.target.0.clone()).or_else(|| session.accepted.last().map(|draft| draft.target.mutation.0.clone()))?;
        Some(protocol::PresenceHistoryEdit { mutation_id, stage, drafts: u32::try_from(session.accepted.len()).unwrap_or(u32::MAX) })
    }

    /// 🪧️ The plain-data view the history panel and the history wire read; `None` while inactive.
    pub fn panel(&self) -> Option<TimeTravelPanel> {
        let status = self.status()?;
        let session = &self.session;
        let outcomes = session.report.as_ref().map(|report| report.outcomes.iter().map(|outcome| (outcome.mutation_id.0.clone(), outcome.clone())).collect()).unwrap_or_default();
        let accepted: BTreeSet<String> = session.accepted.iter().map(|draft| draft.target.mutation.0.clone()).collect();
        let mut edited = accepted.clone();
        if let Some(pending) = session.pending.as_ref().filter(|pending| !session.unchanged(pending)) {
            edited.insert(pending.target.mutation.0.clone());
        }
        let next_problem = self.next_problem();
        let editor = self.editor.as_ref().map(|editor| TimeTravelEditorPanel {
            target: editor.target.0.clone(),
            label: editor.label.clone(),
            rows: time_travel_input_rows(&editor.inputs, &editor.value),
            editable: editor.schema.is_some(),
            inputs_refused: editor.inputs_refused.as_ref().map(|error| error.detail.clone()),
            withdrawn: session.pending.as_ref().is_some_and(|pending| pending.replacement == protocol::InputReplacement::Withdrawn),
            outcome: editor.outcome.clone(),
            refused: editor.refused.as_ref().map(|(path, _)| (path.clone(), editor.refused_as.to_string())),
            changed: session.pending.as_ref().is_some_and(|pending| !session.unchanged(pending)),
            reference_labels: BTreeMap::new(),
        });
        Some(TimeTravelPanel {
            status,
            store: self.member_store(),
            stage: session.stage,
            pending_after: session.pending.as_ref().and(self.editor.as_ref()).map(|editor| (editor.position, editor.op_index)),
            finalize_refusal: session.finalize_refusal(),
            review: session.review(),
            rerun_refusal: session.rerun_refusal(),
            begin_refusal: session.begin_refusal(),
            next_problem,
            editor,
            outcomes,
            edited,
            accepted,
        })
    }
}
//#endregion 🔖️Ledger

#[cfg(test)]
mod unfunded_turn_laws{
    use super::*;
    /// ⚖️ LAW: an exhausted stock refuses typed once the unfunded run reaches the limit, and any spend restarts the run.
    #[test]
    fn an_unfunded_run_refuses_at_the_limit_and_spend_restarts_it(){
        let mut turns=0u32;
        for _ in 0..TIME_TRAVEL_UNFUNDED_TURN_LIMIT-1{assert!(!observe_turn_funding(&mut turns,false));}
        assert!(!observe_turn_funding(&mut turns,true));
        for _ in 0..TIME_TRAVEL_UNFUNDED_TURN_LIMIT-1{assert!(!observe_turn_funding(&mut turns,false));}
        assert!(observe_turn_funding(&mut turns,false));
    }
}
