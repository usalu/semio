//! 🏛️ Norm errors and families of the norm compliance core: the error type, the family ids and trait, and the norm host. See [`super`].

use super::*;
use std::sync::Arc;

// #region 🔖️Error
/// ⚠️ Norm computation error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NormError {
    IncompleteInput { field: String },
    OutOfScope { clause: ClauseId },
    InvalidValue { field: String, reason: String },
}

impl fmt::Display for NormError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IncompleteInput { field } => write!(formatter, "incomplete input: {field}"),
            Self::OutOfScope { clause } => write!(formatter, "out of scope: {clause}"),
            Self::InvalidValue { field, reason } => write!(formatter, "invalid {field}: {reason}"),
        }
    }
}

impl std::error::Error for NormError {}
// #endregion 🔖️Error

// #region 🔖️Family
/// 🏷️ Stable identifier for each norm family crate exposed as a ArtifactApp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "compliance-testing"), derive(serde::Serialize, serde::Deserialize))]
pub enum NormFamilyId {
    Din4108,
    DinEn16798,
    DinV18599,
    En1990,
    En1991,
    En1992,
    En1993,
    En1994,
    En1995,
    En1996,
    En1997,
    En1998,
    En1999,
    Iso16757,
    Vdi3805,
}

impl NormFamilyId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Din4108 => "DIN 4108",
            Self::DinEn16798 => "DIN EN 16798",
            Self::DinV18599 => "DIN V 18599",
            Self::En1990 => "EN 1990",
            Self::En1991 => "EN 1991",
            Self::En1992 => "EN 1992",
            Self::En1993 => "EN 1993",
            Self::En1994 => "EN 1994",
            Self::En1995 => "EN 1995",
            Self::En1996 => "EN 1996",
            Self::En1997 => "EN 1997",
            Self::En1998 => "EN 1998",
            Self::En1999 => "EN 1999",
            Self::Iso16757 => "ISO 16757",
            Self::Vdi3805 => "VDI 3805",
        }
    }

    /// 📅️ The designation with the print edition of the principal part the family implements, `None` for families that cite no single print. The editions are the commonly cited ones and stay unverified until the registry records the print edition at verification (see `NdpSource::edition`).
    pub fn edition(self) -> Option<&'static str> {
        match self {
            Self::En1990 => Some("EN 1990:2002+A1:2005"),
            Self::En1991 => Some("EN 1991-1-1:2002"),
            Self::En1992 => Some("EN 1992-1-1:2004+A1:2014"),
            Self::En1993 => Some("EN 1993-1-1:2005+A1:2014"),
            Self::En1994 => Some("EN 1994-1-1:2004"),
            Self::En1995 => Some("EN 1995-1-1:2004+A2:2014"),
            Self::En1996 => Some("EN 1996-1-1:2005+A1:2012"),
            Self::En1997 => Some("EN 1997-1:2004+A1:2013"),
            Self::En1998 => Some("EN 1998-1:2004+A1:2013"),
            Self::En1999 => Some("EN 1999-1-1:2007+A2:2013"),
            Self::Din4108 | Self::DinEn16798 | Self::DinV18599 | Self::Iso16757 | Self::Vdi3805 => None,
        }
    }
}

/// 🧩️ Headless norm family contract: typed document, undoable operations, and compliance evaluation.
pub trait NormFamily: Send + Sync + 'static {
    type Document: Clone + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + Send + Sync + 'static;
    type Mutation: Mutation<Self::Document> + Clone + PartialEq + Send;

    fn family_id() -> NormFamilyId;
    fn evaluate(document: &Self::Document) -> CheckReport;

    /// 🫧️ Completes `preview`, the committed `document` with provisional leaf writes laid over it, by what the edit of a written leaf changes besides that leaf (a chosen catalogue section brings its numbers), so a preview shows what the release commits.
    fn complete_preview(document: &Self::Document, preview: &mut Self::Document) {
        let _ = (document, preview);
    }

    /// 📐️ Converts an SI remedy value to the named snapshot field's native unit.
    fn remedy_snapshot_value(_path: &str, value: f64) -> f64 {
        value
    }

    /// 🛰️ Settled report of exactly `document` for the owner of `request`, as one shared handle so no reader copies it; families with a retained `SharedEvaluation` (`live_report!`) override it so edits re-run only the affected units, the default is the full fold. The request's token stops this call alone.
    fn live_report(document: &Self::Document, request: &LiveRequest) -> Arc<CheckReport> {
        let _ = request;
        Arc::new(Self::evaluate(document))
    }

    /// 🖼️ Paint path that never freezes: the report as it stands after waiting at most `budget`, plus whether it is the full evaluation (`live_report!` modules override it with `responsive`; the default settles synchronously).
    fn live_responsive(document: &Self::Document, budget: std::time::Duration, request: &LiveRequest) -> (Arc<CheckReport>, bool) {
        let _ = budget;
        (Self::live_report(document, request), true)
    }

    /// 📊️ Progress of the latest live run of `owner`, for the transient lane; idle for families without a retained session.
    fn live_progress(owner: &str) -> incremental_evaluation::EvalProgress {
        let _ = owner;
        incremental_evaluation::EvalProgress::default()
    }

    /// ✅️ Reads a selected evaluation accepted into the exact current window report.
    fn live_selected_revision(_request: &LiveRequest, _report: &CheckReport) -> Option<u64> { None }

    /// 🛑️ Supersedes the live run in flight of `owner` alone; a no-op for families without a retained session.
    fn cancel_live(owner: &str) {
        let _ = owner;
    }

    /// 🚪️ Drops the retained session of a closed window `owner`; a no-op for families without a retained session.
    fn retire_live(owner: &str) {
        let _ = owner;
    }
}

/// 🎒️ A selected run whose original owners return explicitly to its caller.
pub trait NormOwnedSelection: Send + Sized + 'static {
    type Custody: Send + 'static;
    fn step(&mut self, current: &dyn Fn() -> bool, sink: &mut dyn FnMut(incremental_evaluation::SessionEvent)) -> incremental_evaluation::SelectionAdvance;
    fn close(self) -> Self::Custody;
}

impl<S: incremental_evaluation::UnitSource + 'static> NormOwnedSelection for incremental_evaluation::OwnedSharedSelectedSession<S>
where S::Document: Sync {
    type Custody = incremental_evaluation::OwnedSelectedCustody<S>;
    fn step(&mut self, current: &dyn Fn() -> bool, sink: &mut dyn FnMut(incremental_evaluation::SessionEvent)) -> incremental_evaluation::SelectionAdvance {
        incremental_evaluation::OwnedSharedSelectedSession::step(self, current, sink)
    }
    fn close(self) -> Self::Custody { incremental_evaluation::OwnedSharedSelectedSession::close(self) }
}

/// 🎯️ The allocation-free family route to an exact-source owned selection.
pub trait NormEvaluationFamily: NormFamily {
    type Selection: NormOwnedSelection;
    fn admit_owned_selection(owner: &str, source: incremental_evaluation::EvaluationSource, selected: Option<Vec<String>>, token: &incremental_evaluation::CancelToken, current: &dyn Fn() -> bool) -> Result<Self::Selection, (&'static str, Option<Vec<String>>)>;
    fn reserve_window(window: &str, source: incremental_evaluation::EvaluationSource, selected: Option<Vec<String>>, current: &dyn Fn() -> bool) -> Result<incremental_evaluation::SelectionReservation, (incremental_evaluation::ReservationPoll, Option<Vec<String>>)>;
    fn poll_window(window: &str, reservation: &mut incremental_evaluation::SelectionReservation, cancelled: bool) -> incremental_evaluation::ReservationPoll;
    fn candidate_window(window: &str, reservation: &mut incremental_evaluation::SelectionReservation, expected: &str, cancelled: bool, current: &dyn Fn() -> bool) -> incremental_evaluation::CandidatePoll;
    fn handoff_window<P>(window: &str, reservation: &mut incremental_evaluation::SelectionReservation, pending: &incremental_evaluation::PendingSelectedUnit, producer: P, cancelled: bool, current: &dyn Fn() -> bool, transfer: impl FnOnce(P) -> Result<Vec<CheckResult>, P>) -> incremental_evaluation::Handoff<P>;
}

/// ⚡️ Norm family whose evaluation is a fold of independently re-runnable check units; adopting it enables retained incremental sessions.
pub trait IncrementalNormFamily: NormFamily + incremental_evaluation::UnitSource<Document = <Self as NormFamily>::Document> {
    fn evaluate_incrementally(document: &<Self as NormFamily>::Document) -> CheckReport
    where
        Self: Sized,
    {
        incremental_evaluation::evaluate_units::<Self>(document)
    }
}

/// 🧠️ Retained headless session: document inputs plus the last computed compliance report, shared by handle with the live session and the lane clock (a host never owns a copy). The host reads the retained session of its `owner`.
#[derive(Clone, Debug, PartialEq)]
pub struct NormHost<F: NormFamily> {
    pub document: F::Document,
    pub report: Arc<CheckReport>,
    pub owner: Arc<str>,
}

impl<F: NormFamily> Default for NormHost<F>
where
    F::Document: Default,
{
    fn default() -> Self {
        Self { document: F::Document::default(), report: Arc::new(CheckReport::default()), owner: Arc::from(LiveRequest::instance(incremental_evaluation::CancelToken::never()).owner()) }
    }
}

impl<F: NormFamily> NormHost<F> {
    fn request(&self) -> LiveRequest {
        LiveRequest::new(&*self.owner, incremental_evaluation::CancelToken::never())
    }

    /// 🎐 Host over `document` with its settled live report for the owner of `request`: every read is current after any edit, no evaluate command in between.
    pub fn live(document: F::Document, request: &LiveRequest) -> Self {
        let report = F::live_report(&document, request);
        Self { document, report, owner: Arc::from(request.owner()) }
    }

    /// 🖼️ Like [`Self::live`] but bounded by `budget`: slow units keep running on the session worker and the flag tells whether the report is already complete.
    pub fn live_within(document: F::Document, budget: std::time::Duration, request: &LiveRequest) -> (Self, bool) {
        let (report, settled) = F::live_responsive(&document, budget, request);
        (Self { document, report, owner: Arc::from(request.owner()) }, settled)
    }

    pub fn document(&self) -> &F::Document {
        &self.document
    }

    pub fn report(&self) -> &CheckReport {
        &self.report
    }

    /// 🔗️ The report as its shared handle, for readers that keep it beyond the host (the lane clock caches it without a copy).
    pub fn shared_report(&self) -> Arc<CheckReport> {
        self.report.clone()
    }

    pub fn apply(&mut self, mutation: &F::Mutation) -> protocol::MutationApplyResult<()>
    where
        F::Mutation: protocol::ColdMutation<F::Document>,
    {
        let (document, _) = vcs::apply_mutation(&self.document, mutation)?;
        self.document = document;
        self.report = F::live_report(&self.document, &self.request());
        Ok(())
    }

    pub fn replace_document(&mut self, document: F::Document) {
        self.report = F::live_report(&document, &self.request());
        self.document = document;
    }

    /// 🧮️ Re-evaluates the host's document through the live session of its owner.
    pub fn evaluate(&mut self) {
        self.report = F::live_report(&self.document, &self.request());
    }
}
// #endregion 🔖️Family
