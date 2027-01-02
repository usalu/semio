use crate::{ActorInstanceLifetime, ActorUiPatchReceipt};
use serde::{Deserialize, Serialize};
use semio_framework_value::{FromValue, NativeReceive, RetireOwned, ToValue};

const MAX_BROWSER_COUNTER: u64 = 9_007_199_254_740_991;
const MAX_TARGET_BYTES: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, NativeReceive, RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct PaneRefreshRequest {
    pub lifetime: ActorInstanceLifetime,
    pub transition_sequence: u64,
    pub pane_epoch: u64,
    pub refresh_id: u64,
    pub window_id: String,
    pub window_kind_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, NativeReceive, RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct PaneRenderSurface {
    pub instance: u32,
    pub surface: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, NativeReceive, RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct PaneRenderReceipt {
    pub request: PaneRefreshRequest,
    pub surface: PaneRenderSurface,
    pub revision: u64,
    pub patch_receipt: ActorUiPatchReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, NativeReceive, RetireOwned)]
#[serde(tag = "tag", content = "val", rename_all = "camelCase", deny_unknown_fields)]
#[value(crate = "::semio_framework_value", tag = "tag", content = "val", rename_all = "camelCase", deny_unknown_fields)]
pub enum PaneRenderOutcome {
    Refreshed(PaneRenderReceipt),
    Unchanged(PaneRenderReceipt),
    Pending(PaneRefreshRequest),
    Rejected(PaneRefreshRequest),
}

fn counter(value: u64) -> bool {
    (1..=MAX_BROWSER_COUNTER).contains(&value)
}

fn target(value: &str) -> bool {
    !value.is_empty() && value.len() <= MAX_TARGET_BYTES && !value.bytes().any(|byte| byte < 32 || byte == 127)
}

impl PaneRefreshRequest {
    pub fn is_valid(&self) -> bool {
        self.lifetime.is_valid() && counter(self.transition_sequence) && counter(self.pane_epoch)
            && counter(self.refresh_id) && target(&self.window_id) && target(&self.window_kind_id)
    }
}

impl PaneRenderOutcome {
    /// 🪪 Checks the complete receipt before it crosses the actor boundary.
    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Pending(request) | Self::Rejected(request) if request.is_valid() => Ok(()),
            Self::Refreshed(receipt) | Self::Unchanged(receipt)
                if receipt.request.is_valid() && receipt.patch_receipt.is_valid()
                    && receipt.patch_receipt.lifetime == receipt.request.lifetime
                    && receipt.surface.instance == receipt.request.lifetime.instance_id
                    && receipt.surface.surface == receipt.request.window_id
                    && counter(receipt.revision) => Ok(()),
            _ => Err("pane-render.invalid-authority"),
        }
    }
}
