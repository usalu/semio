//! 🎟️ Holds a picker until its mounted document edit and Original source have settled.

use semio_framework_job::{
    Operation, OperationId, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_effect_step,
};
use semio_framework_value::{
    OriginalRetirementFailure, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, SharedUtf8, ValueError, retained_clone::RetainedCloneClose,
};
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_ownership::bounded_ownership::{
    PluginLifecycleFailure, PluginLifecycleStep, original_lifecycle_delta, original_lifecycle_step,
};
use semio_plugin_decl_media::original_media::{FormatReceipt, PickerPublishedReplacement, RawMediaInput, RawMediaPicker};

/// 🧾 Names the mounted operation and exact Store frontier of its published picker edit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Commit {
    pub operation: OperationId,
    pub generation: u64,
    pub revision: [u8; 32],
}

const PICKER_REPLACEMENT_ID_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PickerReplacementCandidate {
    operation: OperationId,
    replacement: PickerPublishedReplacement,
    found: bool,
    finished: bool,
}

impl PickerReplacementCandidate {
    fn new(operation: OperationId, incarnation: u64, id: &str) -> Option<Self> {
        Some(Self { operation, replacement: PickerPublishedReplacement::new(incarnation, id)?, found: false, finished: false })
    }

    fn id(&self) -> &str { self.replacement.id() }
}

/// 📌 Remembers the exact picker, actor, and freshly mounted operation until its ownership is returned.
pub struct PickerPublication {
    pub source: OriginalSourceBinding,
    pub meta: Option<ActionMeta>,
    pub input: Option<Box<RawMediaInput>>,
    pub operation: Option<Operation>,
    pub mount_id: Option<OperationId>,
    pub committed: Option<Commit>,
    replacement: Option<PickerReplacementCandidate>,
    pub receipt: Option<FormatReceipt>,
    pub archive_admission: semio_plugin_document_media::OriginalDocumentArchiveAdmission,
    pub archive_producer: Option<Box<dyn semio_plugin_decl_app::OriginalMediaArchiveProducer>>,
    pub archive_failure: Option<OriginalTurnFailure>,
    input_donated: bool,
    input_close: RetainedCloneClose,
}

impl PickerPublication {
    /// ✅ Records the one committed operation and revision that settles this picker as published.
    pub fn mark_committed(&mut self, operation: u64, generation: u64, revision: [u8; 32]) {
        self.committed = Some(Commit { operation: OperationId(operation), generation, revision });
    }

    /// 🧭️ Reports whether this picker already owns its fixed replacement candidate.
    pub fn has_replacement(&self) -> bool { self.replacement.is_some() }

    /// 🧷️ Captures a fixed candidate only under the exact picker Source and mounted operation.
    pub fn capture_replacement(&mut self, operation: OperationId, incarnation: u64, id: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.source.matches(cx) || self.mount_id != Some(operation) || self.committed.is_some() {
            return Err(ValueError::invariant("picker replacement changed its original operation or source").into());
        }
        if id.is_empty() || id.len() > PICKER_REPLACEMENT_ID_BYTES {
            return Err(ValueError::invariant("picker replacement ID exceeds its fixed bound").into());
        }
        let work = (id.len() as u64) + 1;
        let demand = RetirementDemand { copy_bytes: size_of::<Option<PickerReplacementCandidate>>(), depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work
            || (self.replacement.is_none() && !cx.retained_work_can_enter(demand)) { return Ok(false); }
        cx.consume_fuel(work);
        let candidate = PickerReplacementCandidate::new(operation, incarnation, id).ok_or_else(|| ValueError::invariant("picker replacement ID is not ASCII"))?;
        if let Some(existing) = self.replacement {
            if existing != candidate { return Err(ValueError::invariant("picker replacement candidate changed").into()); }
        } else {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            self.replacement = Some(candidate);
        }
        Ok(true)
    }

    /// 🔎️ Borrows the next lookup coordinate under the original Source and published operation.
    pub fn replacement_lookup<'a>(&'a self, cx: &StepContext<'_>) -> Option<(&'a Commit, &'a str, u64, bool)> {
        if !self.source.matches(cx) { return None; }
        let commit = self.committed.as_ref()?;
        let candidate = self.replacement.as_ref()?;
        (self.mount_id == Some(commit.operation) && candidate.operation == commit.operation)
            .then(|| (commit, candidate.id(), candidate.replacement.incarnation(), candidate.finished))
    }

    /// ⏭️ Pays and records the typed committed-location observation.
    pub fn advance_replacement_lookup(&mut self, cx: &mut StepContext<'_>, lookup: impl FnOnce(&str) -> bool) -> Result<bool, OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(ValueError::invariant("picker lookup changed its original source").into()); }
        let candidate = self.replacement.as_mut().ok_or_else(|| ValueError::invariant("picker lookup lost its candidate"))?;
        if candidate.finished { return Ok(true); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<PickerReplacementCandidate>>(), depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < 65 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(65);
        candidate.found = lookup(candidate.id());
        candidate.finished = true;
        Ok(true)
    }

    /// 📌️ Borrows a unique observation; the supplied frontier is not itself authority.
    pub fn observed_replacement<'a>(&'a self, cx: &StepContext<'_>, generation: u64, revision: [u8; 32], incarnation: u64) -> Option<(&'a Commit, &'a PickerPublishedReplacement)> {
        let (commit, _, captured_incarnation, finished) = self.replacement_lookup(cx)?;
        let candidate = self.replacement.as_ref()?;
        (finished && candidate.found && captured_incarnation == incarnation
            && commit.generation == generation && commit.revision == revision).then_some((commit, &candidate.replacement))
    }

    /// 📥 Creates the stable action metadata and pre-funds the eventual Store result.
    pub fn admit(
        picker: &RawMediaPicker, actor: &SharedUtf8, cx: &mut StepContext<'_>,
    ) -> Result<Option<Box<Self>>, OriginalTurnFailure> {
        let Some(loan) = picker.issued_loan() else { return Ok(None); };
        let progress = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Option<Box<Self>>>() + size_of::<Self>() + size_of::<Option<OperationId>>(),
            retained_capacity_bytes: size_of::<Self>(), ..Default::default()
        };
        let combined = progress.checked_add(RawMediaPicker::format_receipt_progress())?
            .checked_add(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < 3 || grant.maximum_depth == 0
            || !combined.fits(grant) {
            return Ok(None);
        }
        let Some(receipt) = picker.reserve_format_receipt(cx)? else { return Ok(None); };
        let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| actor.admit_clone(effect).result)? else {
            return Ok(None);
        };
        cx.consume_fuel(work as u64);
        let (attached_actor, lease) = turn.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(progress.checked_add(lease)?)?;
        cx.consume_fuel(1);
        Ok(Some(Box::new(Self {
            source: OriginalSourceBinding::borrow(cx),
            meta: Some(ActionMeta { actor: attached_actor, instance_id: loan.instance_id, expected_document_revision: Some(*loan.base_revision), view_state: None }),
            input: None, operation: None, mount_id: None, committed: None, replacement: None, receipt: Some(receipt),
            archive_admission: semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty(),
            archive_producer: None, archive_failure: None,
            input_donated: false, input_close: RetainedCloneClose::default(),
        })))
    }

    /// 📦 Transfers the picker pages on the same receiving source before reserved mounting starts.
    pub fn take_input(&mut self, picker: &mut RawMediaPicker, revision: &[u8; 32], current: &str, cx: &mut StepContext<'_>)
        -> Result<bool, OriginalTurnFailure>
    {
        if self.input_donated { return Ok(true); }
        let Some((operation_id, generation, instance_id)) = picker.issued_loan().map(|loan| (loan.operation_id, loan.generation, loan.instance_id)) else { return Ok(false); };
        let live = semio_plugin_decl_media::original_media::OriginalMediaLoan {
            operation_id, generation, instance_id, document_id: current, base_revision: revision,
        };
        self.input_donated = picker.take_format_input(live, &mut self.input, cx)?;
        Ok(self.input_donated)
    }

    /// 📏 Quotes the next release for the archive producer, failure, original input, metadata, or empty carrier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(producer) = self.archive_producer.as_ref() {
            Ok(producer.release_demand())
        } else if self.archive_failure.is_some() {
            self.input_close.next_owner_demands::<OriginalTurnFailure>(true, &None, body)
        } else if self.input.is_some() {
            self.input_close.next_owner_demands::<Box<RawMediaInput>>(true, &None, body)
        } else if self.meta.is_some() || !self.input_close.is_empty() {
            self.input_close.next_owner_demands::<ActionMeta>(self.meta.is_some(), &None, body)
        } else {
            Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<Self>>>(), release_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
        }
    }

    /// ♻️ Settles the producer and failure before returning original input and metadata.
    pub fn close_input(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(producer) = self.archive_producer.as_mut() {
            if !producer.close_step(cx)? { return Ok(false); }
            let demand = producer.release_demand();
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.archive_producer.take();
            return Ok(false);
        }
        if self.archive_failure.is_none() && self.input.is_none() && self.meta.is_none() && self.input_close.is_empty() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| {
            if self.input_close.is_empty() {
                let turn = if self.archive_failure.is_some() {
                    self.input_close.begin_granted(&mut self.archive_failure, effect)
                } else if self.input.is_some() {
                    self.input_close.begin_granted(&mut self.input, effect)
                } else {
                    self.input_close.begin_granted(&mut self.meta, effect)
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    work: turn.work,
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default())))
                        .map_err(OriginalRetirementFailure::from),
                })
            } else {
                self.input_close.step_granted(body, effect)
            }
        }))?;
        Ok(self.archive_failure.is_none() && self.input.is_none() && self.meta.is_none() && self.input_close.is_empty())
    }

    /// 🧹 Returns the input and releases the slot on the original receiving source.
    pub fn close_mounted(slot: &mut Option<Box<Self>>, cx: &mut StepContext<'_>, grant: RetainedCloneGrant)
        -> Result<PluginLifecycleStep, PluginLifecycleFailure>
    {
        let Some(owner) = slot.as_ref() else {
            return Ok(PluginLifecycleStep::Complete(Default::default()));
        };
        if !owner.source.matches(cx) {
            return Ok(PluginLifecycleStep::AwaitingInput { reason: "Original picker awaits its retained receiving source" });
        }
        let demand = owner.close_demand(grant.maximum_copy_bytes)?;
        original_lifecycle_step(cx, grant, demand, |same, _| {
            let before = same.retained_progress();
            if slot.as_mut().unwrap().close_input(same)? {
                same.with_original_retirement(|same| Self::retire(slot, same))?;
            }
            let progress = original_lifecycle_delta(before, same.retained_progress())?;
            Ok((PluginLifecycleStep::Progress(progress), false))
        })
    }

    /// 🧾 Releases this carrier only after its separately paid input and mounted job have closed.
    pub fn retire(slot: &mut Option<Box<Self>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if slot.is_none() { return Ok(true); }
        if slot.as_ref().is_some_and(|owner| owner.archive_producer.is_some() || owner.archive_failure.is_some() || !owner.input_close.is_empty()) {
            return Err(ValueError::invariant("picker archive work must settle before its carrier").into());
        }
        let progress = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Option<Box<Self>>>(),
            released_bytes: size_of::<Self>(), ..Default::default()
        };
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_depth == 0 || !progress.fits(grant) {
            return Ok(false);
        }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        slot.take();
        Ok(true)
    }
}

#[cfg(test)]
mod commit_laws {
    use super::*;

    fn revision(s: &str) -> [u8; 32] {
        let mut out = [0; 32];
        for (index, byte) in out.iter_mut().enumerate() { *byte = u8::from_str_radix(&s[index * 2..index * 2 + 2], 16).unwrap(); }
        out
    }

    #[test]
    fn replacement_candidate_is_bounded_and_operation_scoped() {
        let law = include_str!("🧫️replacement-id.txt");
        let id = law.lines().find_map(|line| line.strip_prefix("valid=")).unwrap();
        let candidate = PickerReplacementCandidate::new(OperationId(7), 11, id).unwrap();
        assert_eq!(candidate.id(), id);
        assert!(PickerReplacementCandidate::new(OperationId(7), 11, "").is_none());
        assert!(PickerReplacementCandidate::new(OperationId(7), 11, &"x".repeat(65)).is_none());
        assert_ne!(candidate.operation, OperationId(8));
    }

    #[test]
    fn replacement_requires_original_source_and_exact_published_operation() {
        use semio_framework_job::{Generation, OriginalJobFixtureCaller};
        let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(7), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let mut owner = None;
        caller.turn(grant, |cx| {
            let mut picker = PickerPublication {
                source: OriginalSourceBinding::borrow(cx), meta: None, input: None, operation: None,
                mount_id: Some(OperationId(7)), committed: None, replacement: None, receipt: None,
                archive_admission: semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty(),
                archive_producer: None, archive_failure: None, input_donated: false, input_close: RetainedCloneClose::default(),
            };
            assert!(picker.capture_replacement(OperationId(8), 11, "representation-1", cx).is_err());
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
            assert!(!cx.with_retained_loan(denied, |cx| picker.capture_replacement(OperationId(7), 11, "representation-1", cx))?);
            assert!(!picker.has_replacement());
            assert!(picker.capture_replacement(OperationId(7), 11, "representation-1", cx)?);
            assert!(picker.observed_replacement(cx, 9, [3; 32], 11).is_none());
            picker.mark_committed(8, 9, [3; 32]);
            assert!(picker.observed_replacement(cx, 9, [3; 32], 11).is_none());
            picker.mark_committed(7, 9, [3; 32]);
            assert!(!cx.with_retained_loan(denied, |cx| picker.advance_replacement_lookup(cx, |_| panic!("unfunded lookup must not read")))?);
            assert!(picker.advance_replacement_lookup(cx, |_| true)?);
            assert_eq!(picker.observed_replacement(cx, 9, [3; 32], 11).map(|(commit, replacement)| (commit.generation, commit.revision, replacement.id(), replacement.incarnation())), Some((9, [3; 32], "representation-1", 11)));
            assert!(picker.observed_replacement(cx, 10, [3; 32], 11).is_none());
            assert!(picker.observed_replacement(cx, 9, [4; 32], 11).is_none());
            assert!(picker.observed_replacement(cx, 9, [3; 32], 12).is_none());
            owner = Some(picker);
            Ok(())
        }).unwrap();
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(8), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        foreign.retain_dispatch().unwrap();
        foreign.turn(grant, |cx| { assert!(owner.as_ref().unwrap().observed_replacement(cx, 9, [3; 32], 11).is_none()); Ok(()) }).unwrap();
        drop(owner);
        caller.retire(grant);
        foreign.retire(grant);
    }

    #[test]
    fn absent_snapshot_tail_never_becomes_a_replacement() {
        use semio_framework_job::{Generation, OriginalJobFixtureCaller};
        let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(7), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        caller.turn(grant, |cx| {
            let mut picker = PickerPublication {
                source: OriginalSourceBinding::borrow(cx), meta: None, input: None, operation: None,
                mount_id: Some(OperationId(7)), committed: None, replacement: None, receipt: None,
                archive_admission: semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty(),
                archive_producer: None, archive_failure: None, input_donated: false, input_close: RetainedCloneClose::default(),
            };
            assert!(picker.capture_replacement(OperationId(7), 11, "representation-1", cx)?);
            picker.mark_committed(7, 9, [3; 32]);
            assert!(picker.advance_replacement_lookup(cx, |_| false)?);
            assert!(picker.observed_replacement(cx, 9, [3; 32], 11).is_none());
            Ok(())
        }).unwrap();
        caller.retire(grant);
    }

    #[test]
    fn commit_identity_uses_the_entire_revision_and_generation() {
        let law = include_str!("🧫️commit-law.txt");
        let field = |key: &str| law.lines().find_map(|line| line.strip_prefix(key)).unwrap();
        assert_eq!(field("same-prefix="), "different");
        let a = Commit { operation: OperationId(7), generation: 9, revision: revision(field("revision-a=")) };
        let b = Commit { revision: revision(field("revision-b=")), ..a };
        assert_eq!(&a.revision[..8], &b.revision[..8]);
        assert_ne!(a, b);
        assert_ne!(a, Commit { generation: 10, ..a });
        assert_ne!(a, Commit { operation: OperationId(8), ..a });
    }
}
