//! 🔐️ Retained, resumable reads of the authoritative drawing store: the portable rectangle pack read and the original text source read. See [`super`].

use super::*;
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};

macro_rules! turn {
    ($effect:ident, $receipt:literal, $body:tt) => {{
        let before = $effect.performed_boundary();
        let result = (|| -> Result<_, ValueError> $body)();
        RetainedWorkOutcome { result, work: $effect.performed_since(before).expect($receipt) }
    }};
}

#[path = "🔣️wire/🦀️.rs"]
mod wire;
pub use wire::{decode_rectangle_projection, encode_rectangle_projection, RectangleStroke, RectangleView, StrokeDash, RECTANGLE_PROJECTION_MAX_BYTES, STROKE_DASH_CAPACITY};
pub(in crate::store_and_geometry) use wire::rectangle_view;
use wire::{portable_fill, portable_stroke};

#[path = "📝️text/🦀️.rs"]
mod text;
pub use text::{DrawingTextDecimal, DrawingTextRead, DrawingTextSource, DrawingTextTransfer, DrawingTextTransferOutput, TextSceneView};

pub(super) fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "drawing read left its retained contract")
}

fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> {
    effect.performed(work)?.then_some(()).ok_or_else(invalid)
}

fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn header<T>() -> RetirementDemand {
    RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() }
}

fn stored_key(key: &[u8; 64]) -> Option<&str> {
    std::str::from_utf8(key).ok()
}

fn stored<'a>(store: &'a DrawingStore, key: &[u8; 64]) -> Option<&'a DrawingPack> {
    store.packs.get(stored_key(key)?)
}

/// 🚦️ Where one retained store read stands after a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingReadState {
    Progress,
    Ready,
    Absent,
    Unsupported,
}

/// 🧷️ One paid read turn: the state it reached and the physical progress it made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingReadStep {
    pub state: DrawingReadState,
    pub progress: RetainedCloneProgress,
}

impl DrawingReadStep {
    pub fn progress(&self) -> RetainedCloneProgress {
        self.progress
    }
}

/// 🖼️ Resumable read of the portable rectangle of one stored drawing, keyed by its 64 hex digit handle.
#[derive(Clone, Copy, Debug)]
pub struct DrawingPackRead {
    key: [u8; 64],
    state: DrawingReadState,
    view: Option<RectangleView>,
}

impl DrawingPackRead {
    pub fn admit_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }
    pub const fn admit_work_demand() -> u64 {
        1
    }
    pub fn admit(key: &[u8; 64], output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        turn!(effect, "pack read admission receipt", {
            if output.is_some() {
                return Err(invalid());
            }
            let demand = Self::admit_demand();
            if !admits(effect, demand, Self::admit_work_demand())? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            pay(effect, Self::admit_work_demand())?;
            *output = Some(Self { key: *key, state: DrawingReadState::Progress, view: None });
            Ok(RetainedCloneStep::Complete(receipt(demand)))
        })
    }
    pub fn state(&self) -> DrawingReadState {
        self.state
    }
    pub fn view(&self) -> Option<RectangleView> {
        self.view
    }
    pub fn next_demand(&self, _store: &DrawingStore, _body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        Ok((Self::admit_demand(), 1))
    }
    pub fn step(&mut self, store: &DrawingStore, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<DrawingReadStep> {
        turn!(effect, "pack read step receipt", {
            if self.state != DrawingReadState::Progress {
                return Err(invalid());
            }
            let demand = Self::admit_demand();
            if !admits(effect, demand, 1)? {
                return Ok(DrawingReadStep { state: self.state, progress: Default::default() });
            }
            pay(effect, 1)?;
            self.view = stored(store, &self.key).and_then(|pack| pack.rectangle);
            self.state = match (stored(store, &self.key), self.view) {
                (None, _) => DrawingReadState::Absent,
                (Some(_), None) => DrawingReadState::Unsupported,
                (Some(_), Some(_)) => DrawingReadState::Ready,
            };
            Ok(DrawingReadStep { state: self.state, progress: receipt(demand) })
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
