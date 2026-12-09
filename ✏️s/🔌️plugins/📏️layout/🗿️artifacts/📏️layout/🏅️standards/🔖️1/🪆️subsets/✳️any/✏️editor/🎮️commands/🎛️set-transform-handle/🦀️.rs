//! 🎛️ Layout app command — `set-transform-handle`: arms or disarms one handle family of the Transform tool's gumball for every window. It writes the app config only; the document and the windows stay untouched.

use crate::config::{LayoutConfig, LayoutConfigMutation, TransformHandle};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_framework_value_derive::{FromValue, ToValue};

/// 🚫️ Fault code of a handle id outside [`TransformHandle::ALL`]; its localized notice is in `fault_notices`.
pub const TRANSFORM_HANDLE_INVALID_FAULT: &str = "layout.transform.handle-invalid";

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-transform-handle")]
pub struct SetTransformHandle {
    pub handle: String,
    pub enabled: bool,
}

pub fn handle(payload: &SetTransformHandle, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if TransformHandle::parse(&payload.handle).is_none() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new(TRANSFORM_HANDLE_INVALID_FAULT), format!("unknown transform handle '{}'", payload.handle)));
    }
    Ok(Emit::config(vec![LayoutConfigMutation::SetTransformHandle { handle: payload.handle.clone(), enabled: payload.enabled }]))
}
