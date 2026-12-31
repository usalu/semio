//! 📣️ What an ended reconstruction run leaves for its one notice. See [`super`].

use super::ReconstructionRunReason;
use semio_framework_tool_run::{ToolRunId, ToolRunState};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::Refusal;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{CaptureDiagnosis, CaptureFacts, CaptureReasonKind};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use std::cell::RefCell;
use std::collections::VecDeque;

const RUN_ENDINGS_MAX: usize = 16;

/// 🧮️ How many of the photos a run worked on have a camera position, and why it made no model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunEnding {
    pub placed: u64,
    pub photos: u64,
    pub refusal: Option<Refusal>,
}

struct Noted {
    run: ToolRunId,
    announced: bool,
    ending: Option<RunEnding>,
}

thread_local! {
    static ENDINGS: RefCell<VecDeque<Noted>> = const { RefCell::new(VecDeque::new()) };
}

fn keep(endings: &mut VecDeque<Noted>, noted: Noted) {
    endings.retain(|held| held.run != noted.run);
    endings.truncate(RUN_ENDINGS_MAX - 1);
    endings.push_front(noted);
}

/// 📝️ Notes the counts of the run `run` as it ends.
pub fn record_run_ending(run: ToolRunId, ending: RunEnding) {
    ENDINGS.with_borrow_mut(|endings| keep(endings, Noted { run, announced: false, ending: Some(ending) }));
}

/// 📒️ What the run `run` noted as it ended, while this instance remembers it.
pub fn run_ending(run: ToolRunId) -> Option<RunEnding> {
    ENDINGS.with_borrow(|endings| endings.iter().find(|held| held.run == run).and_then(|held| held.ending))
}

/// 🛑️ Why a run that faulted with `reason` made no model, judged with what it knew about its photos; `None` where the
/// reason's own words say it best. A reason that is not about the photos is a limit of the run.
pub fn refusal_of(reason: Option<ReconstructionRunReason>, facts: Option<&CaptureFacts>) -> Option<Refusal> {
    let diagnosis = facts.map(CaptureDiagnosis::of).unwrap_or_default();
    let found = |kind: CaptureReasonKind| diagnosis.reasons.iter().find(|reason| reason.kind == kind);
    let seen = || {
        if found(CaptureReasonKind::TurnedOnly).is_some() {
            Some(Refusal::SameSpot)
        } else if let Some([blurred, pictures]) = found(CaptureReasonKind::Blurred).map(|reason| [reason.args[0], reason.args[1]]) {
            Some(Refusal::Blurred { sharp: pictures.saturating_sub(blurred), pictures })
        } else if found(CaptureReasonKind::TooDark).is_some() {
            Some(Refusal::TooDark)
        } else if found(CaptureReasonKind::NoTexture).is_some() {
            Some(Refusal::NoTexture)
        } else if found(CaptureReasonKind::RepeatedPattern).is_some() {
            Some(Refusal::RepeatedPattern)
        } else if [CaptureReasonKind::NoOverlap, CaptureReasonKind::SeparateParts, CaptureReasonKind::PhotosNotPlaced].into_iter().any(|kind| found(kind).is_some()) {
            Some(Refusal::NoSharedDetail)
        } else {
            found(CaptureReasonKind::FewPhotos).map(|reason| Refusal::TooFewPictures { usable: reason.args[0] })
        }
    };
    match reason {
        Some(ReconstructionRunReason::FrameUnusable | ReconstructionRunReason::InputsChanged | ReconstructionRunReason::OutputTooLarge | ReconstructionRunReason::DuplicateFrameIndices) => None,
        Some(ReconstructionRunReason::FixedPosesUnsupported) => Some(Refusal::FixedCameraConstraints),
        Some(ReconstructionRunReason::TooFewFrames) => facts.map(|facts| {
            let (sharp, blurred) = (u64::from(facts.accepted), u64::from(facts.blurred));
            if blurred > 0 { Refusal::Blurred { sharp, pictures: sharp + blurred } } else { Refusal::TooFewPictures { usable: sharp } }
        }),
        Some(ReconstructionRunReason::NoCameraRegistered) => Some(seen().unwrap_or(Refusal::NoSharedDetail)),
        Some(ReconstructionRunReason::ResultWithoutMesh | ReconstructionRunReason::MeshEmpty) => Some(seen().unwrap_or(Refusal::NoSurface)),
        Some(ReconstructionRunReason::PipelineFailed) if facts.is_some_and(|facts| facts.placed < 2) => Some(seen().unwrap_or(Refusal::Internal)),
        _ => Some(Refusal::Internal),
    }
}

/// 📣️ The notice of the run `run` in `state`, once; a run that is not over, or was only revalidated, has none.
pub fn announce_run_end(run: ToolRunId, state: ToolRunState, labels: &RemodelingLabels) -> Option<String> {
    let failed = match state {
        ToolRunState::Faulted => true,
        ToolRunState::Complete | ToolRunState::Finalizing | ToolRunState::Finalized => false,
        _ => return None,
    };
    ENDINGS.with_borrow_mut(|endings| {
        let held = endings.iter().find(|held| held.run == run);
        if held.is_some_and(|held| held.announced) {
            return None;
        }
        let ending = held.and_then(|held| held.ending);
        keep(endings, Noted { run, announced: true, ending });
        (failed || ending.is_some()).then(|| labels.run_notice(failed, ending.map(|ending| (ending.placed, ending.photos))))
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
