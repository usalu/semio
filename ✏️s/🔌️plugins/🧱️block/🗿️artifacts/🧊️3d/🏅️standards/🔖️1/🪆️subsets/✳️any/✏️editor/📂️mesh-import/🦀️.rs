//! 📂️ Retained original normalized mesh import stages.

pub(crate) const PICKER_TARGET: semio_plugin::original_media::RawMediaTarget = [0x6d65_7368_2d67_6c62, 1, 0, 0, 0, 0, 0, 0];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PickerKind { Brep, Mesh }

pub(crate) fn picker_kind(target: &semio_plugin::original_media::RawMediaTarget) -> Option<PickerKind> {
    if *target == [0; 8] { Some(PickerKind::Brep) } else if *target == PICKER_TARGET { Some(PickerKind::Mesh) } else { None }
}

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};

#[path = "🗂️picker.rs"]
mod picker;

#[path = "🧱️representation.rs"]
mod representation;
use representation::MeshRepresentation;
#[path = "📬️publication.rs"]
mod publication;
pub(crate) use publication::Block3dPickedMeshWork;

fn original_effect(cx: &mut StepContext<'_>, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> Result<(), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else { return Ok(()); };
    cx.consume_work(work);
    match result { Ok(progress) => cx.consume_retained(progress)?, Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)) }
    Ok(())
}
