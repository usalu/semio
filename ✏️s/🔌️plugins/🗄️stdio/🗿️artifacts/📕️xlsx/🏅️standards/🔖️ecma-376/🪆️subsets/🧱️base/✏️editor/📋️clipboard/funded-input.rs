//! 📥️ Paid routing of an owned request's borrowed clipboard fragment.
use super::{funded_rows::FundedClipboardRows, ClipboardError, ClipboardFragment, SCHEMA};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🧭️ Selects native packet handling or a source-bound TSV collector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FragmentRoute { Native, Text }

/// 🚨️ Preserves either semantic clipboard refusal or retained-work refusal.
#[derive(Debug)]
pub enum FragmentAdmissionFailure { Clipboard(ClipboardError), Retained(ValueError) }

/// 📏️ Quotes the output slot and collector header without copying the fragment.
pub fn demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<FundedClipboardRows>>() + size_of::<Option<FragmentRoute>>(), depth: 1, ..Default::default() }
}

/// 🪙️ Admits a route while the caller retains the original fragment through every later turn.
pub fn admit(fragment: &ClipboardFragment, rows: &mut Option<FundedClipboardRows>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(FragmentRoute, RetainedCloneProgress)>, FragmentAdmissionFailure> {
    let boundary = effect.performed_boundary();
    let result = (|| {
        if rows.is_some() { return Err(FragmentAdmissionFailure::Retained(ValueError::invariant("clipboard row recipient is occupied"))); }
        let quote = demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < quote.copy_bytes || grant.maximum_depth < quote.depth || effect.remaining_work_units().map_err(FragmentAdmissionFailure::Retained)? < 1 { return Ok(None); }
        if !effect.performed(1).map_err(FragmentAdmissionFailure::Retained)? { return Err(FragmentAdmissionFailure::Retained(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard route exceeded its work grant"))); }
        let route = if fragment.schema == SCHEMA { FragmentRoute::Native } else {
            *rows = Some(FundedClipboardRows::new(&fragment.dsl_text).map_err(FragmentAdmissionFailure::Clipboard)?);
            FragmentRoute::Text
        };
        Ok(Some((route, RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })))
    })();
    RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard admission work receipt") }
}

