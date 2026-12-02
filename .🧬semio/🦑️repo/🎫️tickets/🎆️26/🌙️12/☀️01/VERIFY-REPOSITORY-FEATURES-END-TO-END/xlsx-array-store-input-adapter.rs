//! 🧷 Ticket-local Store-read and grant adapter for the retained XLSX prefix.
use std::{mem::size_of, num::NonZeroUsize, sync::Arc};
use semio_plugin::{ArtifactApp, Fault};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use store::os_store::snapshot_read::{SnapshotRead, artifact_retirement_owned_birth_demands, artifact_retirement_admit_owned, artifact_retirement_box_demands, artifact_retirement_box_close_step};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

#[path = "xlsx-array-prefix-close.rs"]
mod prefix_close;
use super::array_field_cursor::ValidatedArrayFields;

mod array_prefix_types {
    pub use super::super::array_retained_prefix::{PrefixDemand, PrefixRetirementPayload};
    pub use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
        cell_address::XlsxWorksheetAddress, create_array_formula::CreateArrayFormula,
    };
}

/// 🛡 Owns the exact transferred issuer read until its quoted close finishes.
pub struct CapturedArrayRead {
    read: Option<SnapshotRead<XlsxSnapshot>>,
    closing: Option<Box<dyn ErasedSnapshotRetirement>>,
    generation: u64,
    revision: [u8; 32],
}

impl CapturedArrayRead {
    /// 📨 Takes only the Store-issued read bound to the current initiating turn.
    pub fn take<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<Option<Self>, OriginalTurnFailure> {
        let generation = input.operation.generation;
        let revision = input.operation.canonical_base_revision;
        let Some(read) = input.snapshot_read.take_current(generation, revision, cx)? else { return Ok(None) };
        Ok(Some(Self { read: Some(read), closing: None, generation, revision }))
    }

    /// 🔐 Checks both current issuer authority and the exact snapshot read by the host.
    pub fn matches<A: ArtifactApp<Snapshot = XlsxSnapshot>>(&self, input: &ArtifactCommandInputs<'_, A>) -> bool {
        self.read.as_ref().is_some_and(|read|
            self.generation == input.operation.generation &&
            self.revision == input.operation.canonical_base_revision &&
            read.commit_authority_matches(self.generation, self.revision) &&
            std::ptr::eq(read.get(), input.snapshot) &&
            input.snapshot_owner.is_some_and(|owner| std::ptr::eq(owner.as_ref(), read.get())))
    }

    /// 📐 Quotes the next controlled Store-read retirement turn.
    pub fn close_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(active) = &self.closing { artifact_retirement_box_demands(active, copy) }
        else { artifact_retirement_owned_birth_demands(&self.read) }
    }

    /// ♻ Retires the actual read and lease through the Store owner, under the caller's grant.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
            if self.closing.is_some() {
                return artifact_retirement_box_close_step(&mut self.closing, effect.grant().maximum_copy_bytes, effect);
            }
            let turn = artifact_retirement_admit_owned(&mut self.read, &mut self.closing, effect);
            semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }

    /// ✅ Reports when the Store read and its retirement cursor are both empty.
    pub fn terminal_is_empty(&self) -> bool { self.read.is_none() && self.closing.is_none() }
}

/// 🚪 Gates one prefix turn on cancellation, fuel and its exact retained quote.
pub fn admit_prefix_turn(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
    !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() > 0 && cx.retained_work_can_enter(demand)
}

/// 📏 Converts a concrete XLSX cursor storage quote into the framework grant.
pub fn cursor_storage_demand(copy: usize, capacity: usize, release: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, release_bytes: release, depth: 1 }
}

/// 🧮 Charges the actual effects of one successful cursor reservation or release.
pub fn charge_cursor_turn(cx: &mut StepContext<'_>, work: u64, copy: usize, capacity: usize, release: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, released_bytes: release, ..Default::default() })?;
    cx.consume_fuel(work);
    Ok(())
}

/// ⛔ Fails closed when a planned turn has no retained grant.
pub fn require_prefix_grant(cx: &StepContext<'_>, demand: RetirementDemand) -> Result<(), ValueError> {
    if admit_prefix_turn(cx, demand) { Ok(()) }
    else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "xlsx prefix turn lacks an admitted grant")) }
}


/// 🧵 Drives the staged cursor prefix under one genuine retained command input.
pub struct GuardedArrayPrefix {
    source: CapturedArrayRead,
    prefix: super::array_retained_prefix::ArrayPrefix,
    pending: Option<super::array_retained_prefix::PrefixDemand>,
    retirement: prefix_close::PrefixClose,
    closing: bool,
}

/// 🚦 Distinguishes admitted progress on the Store-bound lookup from other turns.
pub enum GuardedArrayPrefixTurn {
    Waiting,
    Advanced,
    WorksheetLookup(ArrayLookupProgress),
}

/// 🧭 Reports actual worksheet lookup work after the initiating Store read and quote checks.
pub struct ArrayLookupProgress(NonZeroUsize);

impl ArrayLookupProgress {
    /// 🧮 Returns the lookup work performed by this successfully charged turn.
    pub fn work(&self) -> NonZeroUsize { self.0 }
}

impl GuardedArrayPrefix {
    /// 📏 Quotes the owner transfers and snapshot alias required to start the prefix.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<CapturedArrayRead>>() + size_of::<Option<ValidatedArrayFields>>()
                + size_of::<Option<Self>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 🧷 Starts the prefix only after funding the whole handoff from the original owners.
    pub fn new<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        source: &mut Option<CapturedArrayRead>, fields: &mut Option<ValidatedArrayFields>,
        input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<Option<Self>, OriginalTurnFailure> {
        let captured = source.as_ref().ok_or_else(|| ValueError::invariant("missing xlsx Store read"))?;
        if !captured.matches(input) { return Err(ValueError::invariant("xlsx captured Store read authority changed").into()); }
        if fields.is_none() { return Err(ValueError::invariant("missing validated xlsx command fields").into()); }
        let demand = Self::birth_demand();
        if !admit_prefix_turn(cx, demand) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let owner = Arc::clone(input.snapshot_owner.expect("verified snapshot owner"));
        let (sheet, bounds, formula) = fields.take().expect("verified fields").into_parts();
        let prefix = super::array_retained_prefix::ArrayPrefix::from_captured(owner, sheet, bounds, formula);
        Ok(Some(Self { source: source.take().expect("verified read"), prefix, pending: None, retirement: Default::default(), closing: false }))
    }

    /// 📏 Reports the next physical work quote to the command scheduler.
    pub fn next_work_demand(&self) -> Result<RetirementDemand, ValueError> {
        use super::array_retained_prefix::PrefixDemand as D;
        match self.pending.as_ref() {
            Some(D::LookupStorage(_, d)) => Ok(cursor_storage_demand(d.copy_bytes, d.capacity_bytes, d.release_bytes)),
            Some(D::PreviewStorage(_, d)) => Ok(cursor_storage_demand(d.copy_bytes, d.capacity_bytes, d.release_bytes)),
            Some(D::Release(bytes)) => Ok(cursor_storage_demand(0, 0, *bytes)),
            Some(D::LookupCopy(bytes) | D::LookupTransfer(bytes) | D::PreviewTransfer(bytes)) => Ok(cursor_storage_demand(*bytes, 0, 0)),
            Some(D::PayloadRetirementRequired) => Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "xlsx payload retirement is not installed")),
            _ => Ok(RetirementDemand { depth: 1, ..Default::default() }),
        }
    }

    /// ⏭ Executes at most one granted work, allocation or release turn.
    pub fn step<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        &mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<GuardedArrayPrefixTurn, OriginalTurnFailure> {
        use super::array_retained_prefix::PrefixDemand as D;
        if self.closing || !self.source.matches(input) {
            self.begin_close();
            return Err(Fault::from("xlsx retained source is cancelled or stale").into());
        }
        if matches!(self.pending.as_ref(), Some(D::Ready))
            || matches!(self.pending.as_ref(), Some(D::Work(n)) if *n > cx.fuel_remaining() as usize) {
            return Ok(GuardedArrayPrefixTurn::Waiting);
        }
        let demand = self.next_work_demand()?;
        if !admit_prefix_turn(cx, demand) { return Ok(GuardedArrayPrefixTurn::Waiting); }
        let requested_work = match self.pending.as_ref() { Some(D::Work(n)) => (*n).max(1), _ => 1 };
        match self.pending.take() {
            Some(D::LookupStorage(request, _)) => {
                let actual = self.prefix.reserve_lookup(request).map_err(Fault::from)?;
                charge_cursor_turn(cx, 1, actual.copy_bytes, actual.capacity_bytes, actual.release_bytes)?;
            }
            Some(D::PreviewStorage(request, _)) => {
                let actual = self.prefix.reserve_preview(request).map_err(Fault::from)?;
                charge_cursor_turn(cx, 1, actual.copy_bytes, actual.capacity_bytes, actual.release_bytes)?;
            }
            Some(D::LookupTransfer(bytes)) => {
                let actual = self.prefix.transfer_lookup(cx.retained_grant().maximum_copy_bytes)
                    .map_err(|detail| Fault::from(detail.as_str()))?;
                let Some(copied) = actual else {
                    self.pending = Some(D::LookupTransfer(bytes));
                    return Ok(GuardedArrayPrefixTurn::Waiting);
                };
                charge_cursor_turn(cx, 1, copied, 0, 0)?;
            }
            Some(D::PreviewTransfer(bytes)) => {
                let actual = self.prefix.transfer_preview(cx.retained_grant().maximum_copy_bytes)
                    .map_err(|detail| ValueError::literal(ValueRefusalKind::InvariantViolated, detail))?;
                let Some(copied) = actual else {
                    self.pending = Some(D::PreviewTransfer(bytes));
                    return Ok(GuardedArrayPrefixTurn::Waiting);
                };
                charge_cursor_turn(cx, 1, copied, 0, 0)?;
            }
            Some(D::Release(bytes)) if bytes != 0 => {
                let actual = self.prefix.release(bytes);
                charge_cursor_turn(cx, 1, 0, 0, actual)?;
            }
            pending => {
                let copy_bytes = match pending { Some(D::LookupCopy(bytes)) => bytes, _ => 0 };
                let budget = (cx.fuel_remaining() as usize).min(requested_work);
                let looking_up = self.prefix.is_looking_up();
                let (work, copied, next) = self.prefix.advance(budget, copy_bytes).map_err(|message| Fault::from(message.as_str()))?;
                if work != 0 { charge_cursor_turn(cx, work as u64, copied, 0, 0)?; }
                self.pending = Some(next);
                if let Some(work) = NonZeroUsize::new(work).filter(|_| looking_up) {
                    return Ok(GuardedArrayPrefixTurn::WorksheetLookup(ArrayLookupProgress(work)));
                }
            }
        }
        Ok(GuardedArrayPrefixTurn::Advanced)
    }

    /// 📤 Transfers the qualified preview while the guarded prefix retains the Store read.
    pub fn take_prepared(&mut self) -> Option<super::array_retained_prefix::PreparedArrayPrefix> {
        use super::array_retained_prefix::PrefixDemand as D;
        if self.closing || !matches!(self.pending.as_ref(), Some(D::Ready)) { return None; }
        let prepared = self.prefix.take_prepared()?;
        self.closing = true;
        self.pending = None;
        Some(prepared)
    }

    /// 🔗 Transfers the read once all prefix-owned payloads have been settled.
    pub fn into_source(self) -> Result<CapturedArrayRead, Self> {
        if !self.prefix.terminal_is_empty() || !self.retirement.is_empty() { return Err(self); }
        Ok(self.source)
    }

    /// 🛑 Seals the prefix before beginning incremental retirement.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.prefix.begin_close();
        self.pending = None;
    }
}

/// 📨 Carries exact Store authority alongside the verified vacancy preview.
pub struct PreparedArrayHandoff {
    pub source: CapturedArrayRead,
    pub prepared: super::array_retained_prefix::PreparedArrayPrefix,
}
