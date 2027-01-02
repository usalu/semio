//! 🪺️ The retained nesting run, its session and its revision-bound preview.
#[path = "🏃️job/🦀️.rs"]
pub mod job;
#[path = "🧠️session/🦀️.rs"]
pub mod session;
use crate::inferences::Nest2dViolation;
use crate::schema::snapshot::Nest2dInstanceKey;
use crate::Nest2dPlacement;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunState};

/// 🛠️ The nest tool id.
pub const TOOL_ID: &str = "nest";
/// 📏️ The curve fill tool id.
pub const CURVE_FILL_TOOL_ID: &str = "fill-curve";
/// 🔧️ The sheet fill preparation stage in its tool progress schema.
pub const SHEET_FILL_PREPARE_STAGE: u16 = 3;
/// 🔧️ The initial sheet solver preparation stage in its tool progress schema.
pub const NEST_PREPARE_STAGE: u16 = 3;
/// 📌️ The linear warm-placement admission stage.
pub const LINEAR_WARM_STAGE: u16 = 4;
/// 📐️ A completed curve layout awaiting review.
pub const LINEAR_READY_STAGE: u16 = 5;
/// 📐️ The sheet fill tool id.
pub const SHEET_FILL_TOOL_ID: &str = "fill-sheet";
/// 🚫️ An oversized layout operation.
pub const REASON_LAYOUT_TOO_LARGE: u16 = 0;

/// 👁️ Each tick describes the working layout, best candidate, and their source revision.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dRunView {
    pub linear: Option<crate::inferences::linear::Nest2dLinearResult>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub retained_linear: Option<crate::inferences::linear::Nest2dLinearResult>,
    pub source_revision: Option<[u8; 32]>,
    pub linear_provisional: bool,
    pub phase: String,
    pub live: Vec<Nest2dPlacement>,
    pub held_reservations_in_targets: Vec<Nest2dInstanceKey>,
    pub best: Vec<Nest2dPlacement>,
    pub placed: u32,
    pub unplaced: u32,
    pub utilisation: f64,
    pub iterations: u64,
    pub history: Vec<f64>,
    pub used_stock: u32,
    pub used_length: f64,
    pub work_units: u64,
    pub unplaced_keys: Vec<Nest2dInstanceKey>,
    pub overlapping: Vec<Nest2dInstanceKey>,
    pub conflicts: Vec<Nest2dViolation>,
    pub refusal: Option<String>,
}

impl Nest2dRunView {
    /// 🖥️ The Curve layout available for painting and pointer identification during setup.
    pub fn linear_for_display(&self) -> Option<&crate::inferences::linear::Nest2dLinearResult> {
        if self.linear_provisional && matches!(self.phase.as_str(), "preparing" | "warming") {
            self.retained_linear.as_ref().or(self.linear.as_ref())
        } else {
            self.linear.as_ref()
        }
    }

    /// 📋️ The current visible candidate, including an empty layout.
    pub fn displayed_rows(&self) -> &[Nest2dPlacement] {
        &self.live
    }
}

fn run_view_allowed(state: ToolRunState, linear: bool, source: Option<[u8; 32]>, revision: Option<[u8; 32]>) -> bool {
    if !linear && state == ToolRunState::Finalized { return false; }
    match revision {
        Some(revision) => source == Some(revision),
        None => state != ToolRunState::Finalized,
    }
}

/// 🏃️ Identifies the active run before its first preview arrives.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunKind { Nest, CurveFill, SheetFill }

/// 👁️ Returns the kind of unfinished nesting run in the current window.
pub fn active_kind(run: Option<&semio_plugin::OriginalToolRunView<'_>>) -> Option<RunKind> {
    let run = run.filter(|run| !run.state.is_terminal())?;
    if run.tool_id == TOOL_ID { Some(RunKind::Nest) }
    else if run.tool_id == CURVE_FILL_TOOL_ID { Some(RunKind::CurveFill) }
    else if run.tool_id == SHEET_FILL_TOOL_ID { Some(RunKind::SheetFill) }
    else { None }
}

/// 👁️ Admits a preview only while its source revision is current.
pub fn run_view_for_revision(run: Option<semio_plugin::OriginalToolRunView<'_>>, revision: Option<[u8; 32]>) -> Option<Nest2dRunView> {
    let run = run.filter(|run| run.tool_id == TOOL_ID || run.tool_id == CURVE_FILL_TOOL_ID || run.tool_id == SHEET_FILL_TOOL_ID)?;
    let payload = run.payload?;
    let source = payload.source_identity();
    if source.id != run.identity.id || revision.is_some_and(|requested| source.base_revision != requested) { return None; }
    let mut text = String::new();
    std::io::Read::read_to_string(&mut payload.reader()?, &mut text).ok()?;
    let mut view: Nest2dRunView = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    if !run_view_allowed(run.state, view.linear.is_some(), view.source_revision, revision) { return None; }
    if revision.is_none() { view.held_reservations_in_targets.clear(); }
    if run.state == ToolRunState::Finalized && view.linear_provisional { return None; }
    Some(view)
}

fn curve_capture_allowed(tool_id: &str, state: ToolRunState, identity: ToolRunIdentity, payload: Option<(ToolRunIdentity, bool)>, revision: [u8; 32]) -> bool {
    tool_id == TOOL_ID && matches!(state, ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete)
        && identity.base_revision == revision && payload.is_some_and(|(source, complete)| complete && source == identity)
}

fn curve_frame_allowed(source_matches: bool, provisional: Option<bool>, phase: Option<&str>, has_result: bool) -> bool {
    source_matches && provisional == Some(false) && matches!(phase, Some("constructing" | "done")) && has_result
}

/// 🪪️ Returns the exact complete solver payload publication using only captured run metadata.
pub fn captured_curve_publication(run: &semio_plugin::OriginalToolRunView<'_>, revision: [u8; 32]) -> Option<u64> {
    let payload = run.payload?;
    curve_capture_allowed(run.tool_id, run.state, run.identity, Some((payload.source_identity(), payload.complete())), revision)
        .then(|| payload.publication())
}

/// 🔎️ Admits exact top-level members from a paid capture, with a fixed 32-byte revision comparison.
pub fn curve_frame_members_allowed(revision: [u8; 32], source: Option<&semio_framework_value::DslValue>, provisional: Option<&semio_framework_value::DslValue>, phase: Option<&semio_framework_value::DslValue>, result: Option<&semio_framework_value::DslValue>) -> bool {
    use semio_framework_value::DslValue;
    let source_matches = source.and_then(DslValue::as_array).is_some_and(|bytes| {
        bytes.len() == revision.len() && bytes.iter().zip(revision).all(|(byte, expected)| byte.as_u64() == Some(u64::from(expected)))
    });
    curve_frame_allowed(source_matches, provisional.and_then(DslValue::as_bool), phase.and_then(DslValue::as_str), matches!(result, Some(DslValue::Object(_))))
}

#[cfg(test)]
fn curve_seed_allowed(tool_id: &str, state: ToolRunState, identity: ToolRunIdentity, payload: Option<(ToolRunIdentity, bool)>, revision: [u8; 32], view: &Nest2dRunView) -> bool {
    curve_capture_allowed(tool_id, state, identity, payload, revision)
        && curve_frame_allowed(view.source_revision == Some(revision), Some(view.linear_provisional), Some(view.phase.as_str()), view.linear.is_some())
}

/// 📏️ One decoded published Curve frame, bound to its producing run and payload publication.
#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedCurveSeed {
    pub identity: ToolRunIdentity,
    pub publication: u64,
    pub result: crate::inferences::linear::Nest2dLinearResult,
}

/// 📸️ Reads a complete exact-source Curve frame; decoding is synchronous and is not an Original-funded receiver.
pub fn captured_curve_seed(run: semio_plugin::OriginalToolRunView<'_>, revision: [u8; 32]) -> Option<CapturedCurveSeed> {
    let publication = captured_curve_publication(&run, revision)?;
    let view = run_view_for_revision(Some(run), Some(revision))?;
    if !curve_frame_allowed(view.source_revision == Some(revision), Some(view.linear_provisional), Some(view.phase.as_str()), view.linear.is_some()) { return None; }
    Some(CapturedCurveSeed { identity: run.identity, publication, result: view.linear? })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
