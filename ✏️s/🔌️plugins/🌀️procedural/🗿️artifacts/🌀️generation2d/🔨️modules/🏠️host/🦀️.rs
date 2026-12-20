//! 🏠️ Artifact document-store and publication authorities.
#![allow(clippy::result_large_err)]
#![allow(unused_imports)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;

#[cfg(test)]

use semio_s_artifact_procedural_2d_io_text::snapshot::camera_from_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::camera_to_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::form_generation_from_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::form_generation_to_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::layout_from_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::layout_to_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::synapse_from_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::synapse_to_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::widget_from_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::widget_to_dsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::CameraJsonDsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::FormGenerationDsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::SynapseSpecDsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::WidgetDsl;
use semio_s_artifact_procedural_2d_io_text::snapshot::WidgetLayoutDsl;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
#[cfg(test)] use protocol::OpBinary;
#[cfg(test)] use semio_s_artifact_procedural_2d_io_text::mutations::{Generation2dOperationDsl,generation2d_operation_to_dsl,generation2d_operation_from_dsl};
use semio_s_artifact_procedural_2d_mutations::central_apply::Generation2dReplayDisplaced;
use semio_s_artifact_procedural_2d_mutations::central_apply::GENERATION2D_MAXIMUM_DOMAIN_ITEMS;
use semio_s_artifact_procedural_2d_mutations::central_apply::GENERATION2D_OWNER_BYTES;
use semio_s_artifact_procedural_2d_mutations::central_apply::GENERATION2D_RETAINED_STACK_CAPACITY;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_apply_initialization_mutation;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_copy_generation;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_copy_string;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_copy_synapse;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_copy_widget;
#[cfg(any(test, feature = "testkit"))]
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_apply_retained_mutations_for_test;
#[cfg(any(test, feature = "testkit"))]
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;

/// 🧾️ Folds one finished retirement poll into a plain value step; a pending poll made no physical progress.
pub fn generation2d_settle_poll(poll: semio_framework_value::OriginalRetirementPoll) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
    match poll {
        semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
        semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result.map_err(|failure| failure.into_parts().0.unwrap_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "retirement failed without a cause"))),
    }
}

#[path = "✉️envelope/🦀️.rs"]
mod envelope;
pub use envelope::*;

#[path = "📚️retained-owner-catalog/🦀️.rs"]
mod retained_owner_catalog;
pub use retained_owner_catalog::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️retained-authority-laws/🦀️.rs"]
mod retained_authority_laws;
