//! 🧭️ Transform gumball — the `translateSelection`/`rotateSelection`/`scaleSelection` verbs. Each is one dispatch of the
//! Transform tool's machine: a one-shot (no `phase`) or one `stream`/`commit`/`abort` step of a gesture the canvas
//! overlay streams, yielding the parametric `drag-frames`/`rotate-frames`/`scale-frames` leaf in ONE tool transaction.

use crate::config::{LayoutConfigMutation, LayoutConfig};
use crate::canvas::gesture::with_cache;
use crate::canvas::marquee::selectable;
use crate::canvas::snap::{candidates, extent, snap_move};
use crate::faults::TRANSFORM_PHASE_INVALID;
use crate::modes::edit::tools::transform::{layout_transform_dispatch, layout_unique_targets, LayoutFrameMotion, LayoutFrameRecord, LayoutTransformDispatch, LayoutTransformPhase, LayoutTransformToolState};
use semio_s_artifact_layout_layout_diff::layout_frame_selection_pivot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// ✋️ `translateSelection` — moves the frames by `{dx, dy}` page units.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "translate-selection")]
pub struct TranslateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub dx: f64,
    #[value(default)]
    pub dy: f64,
    #[value(default)]
    pub phase: Option<String>,
    #[value(default)]
    pub reason: Option<String>,
    /// 🔓️ The snap-off modifier is held: this drag lands exactly where the pointer put it.
    #[value(default)]
    pub free: bool,
}

/// 🔃️ `rotateSelection` — turns the frames by `angle` radians (counter-clockwise) about the centroid of their centres.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rotate-selection")]
pub struct RotateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub angle: f64,
    #[value(default)]
    pub phase: Option<String>,
    #[value(default)]
    pub reason: Option<String>,
}

/// 🗜️ `scaleSelection` — scales the frames by `{sx, sy}` about the centroid of their centres.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "scale-selection")]
pub struct ScaleSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub sx: f64,
    #[value(default)]
    pub sy: f64,
    #[value(default)]
    pub phase: Option<String>,
    #[value(default)]
    pub reason: Option<String>,
}

/// 🎯️ What a gumball verb asks of its frames before the pivot is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutGumballIntent {
    Drag { dx: f64, dy: f64 },
    Rotate { angle: f64 },
    Scale { sx: f64, sy: f64 },
}

impl LayoutGumballIntent {
    /// 📍️ The motion about `pivot`; a turn or scaling without a pivot (no target frame) moves nothing.
    fn motion(self, pivot: impl FnOnce() -> Option<(f64, f64)>) -> Option<LayoutFrameMotion> {
        match self {
            Self::Drag { dx, dy } => Some(LayoutFrameMotion::Drag { dx, dy }),
            Self::Rotate { angle } => pivot().map(|(pivot_x, pivot_y)| LayoutFrameMotion::Rotate { pivot_x, pivot_y, angle }),
            Self::Scale { sx, sy } => pivot().map(|(pivot_x, pivot_y)| LayoutFrameMotion::Scale { pivot_x, pivot_y, sx, sy }),
        }
    }
}

/// 🎛️ One gumball verb, decoded: its manifest id, its gesture phase, the frames it names and what it asks of them.
pub struct LayoutGumballVerb<'a> {
    pub verb: &'static str,
    pub phase: Option<&'a str>,
    pub reason: Option<&'a str>,
    pub ids: &'a [String],
    pub intent: LayoutGumballIntent,
    pub free: bool,
}

/// 🚦️ App commands admit one-shot or commit phases; streaming and cancellation are window actions.
pub fn command_verb(mut verb: LayoutGumballVerb<'_>) -> LayoutGumballVerb<'_> {
    if !matches!(verb.phase, None | Some("commit")) { verb.phase = Some("invalid"); }
    verb
}

impl TranslateSelection {
    /// 🎛️ This payload as a gumball verb.
    pub fn verb(&self) -> LayoutGumballVerb<'_> {
        LayoutGumballVerb { verb: "translateSelection", phase: self.phase.as_deref(), reason: self.reason.as_deref(), ids: &self.ids, intent: LayoutGumballIntent::Drag { dx: self.dx, dy: self.dy }, free: self.free }
    }
}

impl RotateSelection {
    /// 🎛️ This payload as a gumball verb.
    pub fn verb(&self) -> LayoutGumballVerb<'_> {
        LayoutGumballVerb { verb: "rotateSelection", phase: self.phase.as_deref(), reason: self.reason.as_deref(), ids: &self.ids, intent: LayoutGumballIntent::Rotate { angle: self.angle }, free: false }
    }
}

impl ScaleSelection {
    /// 🎛️ This payload as a gumball verb.
    pub fn verb(&self) -> LayoutGumballVerb<'_> {
        LayoutGumballVerb { verb: "scaleSelection", phase: self.phase.as_deref(), reason: self.reason.as_deref(), ids: &self.ids, intent: LayoutGumballIntent::Scale { sx: self.sx, sy: self.sy }, free: false }
    }
}

/// 📄️ The page that owns the first of `targets` and those targets that lie on it; `None` when no target lies on a page of the document.
fn owning_page<'a>(document: &'a LayoutSnapshot, targets: Vec<String>) -> Option<(&'a Page, Vec<String>)> {
    let page = document.pages.iter().find(|page| page.frames.iter().any(|frame| targets.iter().any(|id| id == frame.id())))?;
    let on_page = targets.into_iter().filter(|id| page.frames.iter().any(|frame| frame.id() == id)).collect();
    Some((page, on_page))
}

/// 🧲️ The key one gumball drag's candidates are cached under, shared by its dispatches and its preview.
pub(crate) fn snap_key(revision: &str, page_id: &str, targets: &[String]) -> String {
    format!("gumball/{revision}/{page_id}/{}", targets.join(","))
}

/// 🧲️ `delta` snapped as a Select-tool drag of the same frames snaps; an axis the handle does not move stays still.
fn snapped_drag(document: &LayoutSnapshot, page: &Page, targets: &[String], delta: [f64; 2], zoom: f64, revision: &str) -> [f64; 2] {
    let moved = page.frames.iter().filter(|frame| targets.iter().any(|id| id == frame.id()) && selectable(document, page, frame));
    let Some(area) = extent(moved.map(|frame| frame.bounds())) else { return delta };
    let index = with_cache(|cache| cache.snap(snap_key(revision, &page.id, targets), || candidates(document, page, targets, None)));
    let (snapped, _) = snap_move(&index, area, delta, zoom);
    [0, 1].map(|axis| if delta[axis] == 0.0 { 0.0 } else { snapped[axis] })
}

/// 🧭️ Runs one gumball verb through the window's transform tool on the page that owns its frames: the frames are the
/// verb's `ids`, else `selected`; a turn or scaling records the centroid of the frame centres as its pivot. An unknown
/// phase is refused with [`TRANSFORM_PHASE_INVALID`] without touching the gesture. `snapping` is the window's zoom when its
/// streamed drags snap; a `free` drag does not. `notice` is the localized sentence a
/// fully locked request raises.
pub fn transform(verb: LayoutGumballVerb<'_>, doc: &ArtifactView<'_, LayoutSnapshot>, selected: &[String], open: Option<&LayoutTransformToolState>, snapping: Option<f64>, notice: Option<&str>) -> Result<LayoutTransformDispatch, Fault> {
    let Some(phase) = LayoutTransformPhase::parse(verb.phase, verb.reason) else {
        return Err(TRANSFORM_PHASE_INVALID.fault());
    };
    let operation = doc.operation_optional();
    let seed = operation.map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
    let revision = operation.map(|operation| operation.canonical_base_revision.iter().map(|byte| format!("{byte:02x}")).collect::<String>()).unwrap_or_default();
    let snapping = snapping.filter(|_| !verb.free && matches!(phase, LayoutTransformPhase::Stream | LayoutTransformPhase::Commit));
    let record = owning_page(doc.snapshot, layout_unique_targets(if verb.ids.is_empty() { selected } else { verb.ids }.iter().cloned())).and_then(|(page, targets)| {
        let intent = match (verb.intent, snapping) {
            (LayoutGumballIntent::Drag { dx, dy }, Some(zoom)) => {
                let [dx, dy] = snapped_drag(doc.snapshot, page, &targets, [dx, dy], zoom, &revision);
                LayoutGumballIntent::Drag { dx, dy }
            }
            (intent, _) => intent,
        };
        let motion = intent.motion(|| layout_frame_selection_pivot(page, &targets))?;
        Some(LayoutFrameRecord { page_id: page.id.clone(), targets, motion })
    });
    let phase = if record.is_none() && open.is_some() && matches!(phase, LayoutTransformPhase::Stream | LayoutTransformPhase::Commit) {
        LayoutTransformPhase::Abort(semio_framework_tool_machine::ToolAbortReason::CaptureLost)
    } else {
        phase
    };
    Ok(layout_transform_dispatch(verb.verb, phase, record, doc.snapshot, open, seed, &revision, notice))
}

/// ✋️ `translateSelection` without a window: a one-shot transaction (a streamed phase has no window to persist in).
pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(transform(payload.verb(), doc, &[], None, None, None)?.emit)
}

/// 🔃️ `rotateSelection` without a window: a one-shot transaction.
pub fn rotate(payload: &RotateSelection, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(transform(payload.verb(), doc, &[], None, None, None)?.emit)
}

/// 🗜️ `scaleSelection` without a window: a one-shot transaction.
pub fn scale(payload: &ScaleSelection, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(transform(payload.verb(), doc, &[], None, None, None)?.emit)
}

