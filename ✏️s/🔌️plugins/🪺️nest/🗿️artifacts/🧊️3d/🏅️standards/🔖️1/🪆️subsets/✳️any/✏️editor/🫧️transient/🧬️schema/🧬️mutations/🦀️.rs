//! 🧬️ Semantic `Nest3dTransient` mutation vocabulary.

use crate::editor::nest3d::transient::{Nest3dTransient, Nest3dTransientDiff};

#[path = "✋️set-gesture/🦀️.rs"]
mod set_gesture;
pub use set_gesture::SetGesture;

#[path = "📄️set-waiting-page/🦀️.rs"]
mod set_waiting_page;
pub use set_waiting_page::SetWaitingPage;

/// 🧬️ Every change of `Nest3dTransient`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Nest3dTransient, diff = Nest3dTransientDiff, schema = "nest.nest3d.transient", reference = Nest3dTransient, reference_diff = Nest3dTransientDiff)]
pub enum Nest3dTransientMutation {
    #[dsl(key = "set-gesture")]
    SetGesture(SetGesture),
    #[dsl(key = "set-waiting-page")]
    SetWaitingPage(SetWaitingPage),
}
