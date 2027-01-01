//! 📸️ Bounded projection capture and publication ownership.

extern crate semio_os_kernel as store;
use semio_framework_job::{InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
use semio_framework_job_payload::{JobPayloadStream, RetainedPayloadBuilder};
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use semio_plugin_original_job_ownership::ArtifactReservedJob;

/// 🪞️ Purpose-bound route and schema for one retained projection capture.
pub const PROJECTION_CAPTURE_TOOL_ID: &str = "projection-capture";
pub const PROJECTION_CAPTURE_TOOL_SCHEMA: &str = "framework.reserved.projection-capture.v1";
pub const PROJECTION_CAPTURE_TOOL_CONTRACT: semio_framework::ToolExecutionContract = semio_framework::ToolExecutionContract::resumable(1, 8_192, 4_096, 4_194_304, 7_500, 1, 1);

#[path = "../projection-payload.rs"]
mod projection_payload;
#[path = "../projection-producer.rs"]
mod projection_producer;
#[path = "../projection-birth.rs"]
mod projection_birth;
#[path = "../projection-mailbox.rs"]
mod projection_mailbox;
pub use projection_payload::ProjectionPayloadTransfer;
pub use projection_producer::ProjectionCaptureProducer;
pub use projection_birth::{ProjectionCaptureBirth, ProjectionCaptureReady};
pub use projection_mailbox::{ProjectionCaptureMailbox, ProjectionMailboxPageStep};

#[path = "📖️json-payload.rs"]
mod json_payload;
pub use json_payload::{CapturedPayloadJsonSource, ToolRunPayloadJsonSource};

#[path = "🧭️json-members.rs"]
mod json_members;
pub use json_members::JsonMemberProjection;

#[path = "🎟️json-session.rs"]
mod json_session;
pub use json_session::{CapturedJsonSession, JsonError, JsonPaidSessionDemand, JsonPaidSessionStep, JsonReadLimits};
