use crate::{PaneRefreshRequest, PaneRenderSurface};
use serde::{Deserialize, Serialize};
use semio_framework_value::{NativeReceive, RetireOwned};

pub const PANE_VIEW_MAXIMUM_BYTES: usize = 1_242_240;
pub const PANE_BODY_KEY_MAXIMUM_BYTES: usize = 1_024;
pub const PANE_TARGET_MAXIMUM_BYTES: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, NativeReceive, RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct PaneRefreshWindow {
    pub surface: PaneRenderSurface,
    pub body_key: String,
    pub view_state: Vec<u8>,
}

fn bounded(value: &str, maximum: usize) -> bool {
    !value.is_empty() && value.len() <= maximum && !value.bytes().any(|byte| byte < 32 || byte == 127)
}

/// 🪪 Verifies the encoded request refers to the same window and exact pane incarnation as its render context.
pub fn valid_pane_refresh(request: &PaneRefreshRequest, window: &PaneRefreshWindow) -> bool {
    request.is_valid() && request.transition_sequence == request.pane_epoch &&
        bounded(&request.window_id, PANE_TARGET_MAXIMUM_BYTES) &&
        bounded(&request.window_kind_id, PANE_TARGET_MAXIMUM_BYTES) &&
        request.window_id == window.surface.surface && request.lifetime.instance_id == window.surface.instance &&
        bounded(&window.body_key, PANE_BODY_KEY_MAXIMUM_BYTES) && window.view_state.len() <= PANE_VIEW_MAXIMUM_BYTES
}
