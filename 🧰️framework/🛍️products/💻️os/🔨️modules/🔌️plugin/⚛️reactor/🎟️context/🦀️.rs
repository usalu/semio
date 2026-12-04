//! 🌉️ OS guest entries compose the defining General Actor context with original job and wire ownership; the vocabulary lives in the guest contract, the wasm export bindings here.
pub use semio_plugin_guest_contract::original_actor_context::*;
use semio_framework_actor::RetainedTurnInput;
use semio_framework_job::{StepBudget, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use std::mem::ManuallyDrop;

pub use semio_plugin_actor_input as original_input;
#[path="🌉️call/📤️fault-frame/🦀️.rs"]
pub mod original_failure_frame;

use semio_framework_actor::retained_context::{OriginalActorAdmissionReply, OriginalActorCall, OriginalActorCloseReply};

#[path="🎟️admitted-input/🦀️.rs"]
pub mod admitted_input;

#[cfg(all(target_arch="wasm32",target_env="p2"))]
#[path="🌉️call/🎭️exports/🦀️.rs"]
pub mod exports;

#[cfg(test)]
#[path = "🧪️tests/🔁️succession/🦀️.rs"]
mod succession_laws;

#[cfg(test)]
#[path="🌉️call/🧪️tests/🤝️admission/public.rs"]
mod public_admission_tests;
