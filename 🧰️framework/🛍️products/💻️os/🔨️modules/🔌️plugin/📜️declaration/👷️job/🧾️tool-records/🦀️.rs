//! 🧾️ The app-independent records of the tool job contract: owner witness, reserved job outcomes, bounded fault text, bounded typed operation fault, original authoring effect, raw input lease and the accepted completion fault.
use semio_framework_diagnostic::Fault;
use semio_framework_job::{InteractiveJobCloseStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeKind,JobOutcomeView,StepContext};
use semio_framework_job_payload::{JobPayloadStream,RetainedPayloadBuilder};
use semio_framework_job_publication::{JobPublicationKind,RetainedJobPublication};
use semio_framework_value::{RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep};
#[path="🔎️reserved-outcome-witnesses/🦀️.rs"]
mod reserved_outcome_witnesses;
pub use reserved_outcome_witnesses::*;
#[path="../🩺️typed-operation-faults-and-raw-input/🧯️bounded/🦀️.rs"]
mod bounded;
pub use bounded::*;
#[path="⚠️completion-fault/🦀️.rs"]
pub mod completion_fault;
#[path="../🧾️bounded-proof-and-factory-registry/🪪️registration/🦀️.rs"]
mod registration;
pub use registration::*;
