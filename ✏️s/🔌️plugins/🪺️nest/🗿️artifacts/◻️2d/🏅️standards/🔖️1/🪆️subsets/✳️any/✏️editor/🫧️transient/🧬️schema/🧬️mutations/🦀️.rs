//! 🧬️ Semantic `Nest2dTransient` mutation vocabulary.

use crate::editor::nest2d::transient::{Nest2dTransient, Nest2dTransientDiff};

#[path = "✋️set-gesture/🦀️.rs"]
mod set_gesture;
pub use set_gesture::SetGesture;
#[path = "🆕️set-projection/🦀️.rs"]
mod set_projection;
pub use set_projection::SetProjection;

/// 🧬️ Every change of `Nest2dTransient`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Nest2dTransient, diff = Nest2dTransientDiff, schema = "nest.nest2d.transient", reference = Nest2dTransient, reference_diff = Nest2dTransientDiff)]
pub enum Nest2dTransientMutation {
    #[dsl(key = "set-gesture")]
    SetGesture(SetGesture),
    #[dsl(key = "set-projection")]
    SetProjection(SetProjection),
}
