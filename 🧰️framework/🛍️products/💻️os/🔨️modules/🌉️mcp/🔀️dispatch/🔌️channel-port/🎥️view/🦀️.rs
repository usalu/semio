//! 🎥️ The headless view session's port types: the stateful verb a guest runs and the selection it reads back.

use serde::{Deserialize, Serialize};
use semio_framework::ViewModel;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};

/// 🪪️ A host view the gateway owns: the only form in which it keeps one, since both ordered-map roots of a
/// [`ViewModel`] must be retired before it drops.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedViewModel(ViewModel);

impl From<ViewModel> for OwnedViewModel {
    fn from(view: ViewModel) -> Self {
        Self(view)
    }
}

impl std::ops::Deref for OwnedViewModel {
    type Target = ViewModel;

    fn deref(&self) -> &ViewModel {
        &self.0
    }
}

impl std::ops::DerefMut for OwnedViewModel {
    fn deref_mut(&mut self) -> &mut ViewModel {
        &mut self.0
    }
}

impl Drop for OwnedViewModel {
    fn drop(&mut self) {
        std::mem::take(&mut self.0.active_utility_by_window_id).retire_cold();
        std::mem::take(&mut self.0.tool_run_trace_cursor_by_window_id).retire_cold();
    }
}

impl Serialize for OwnedViewModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for OwnedViewModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ViewModel::deserialize(deserializer).map(Self)
    }
}

impl ToValue for OwnedViewModel {
    fn to_value(&self) -> DslValue {
        ToValue::to_value(&self.0)
    }
}

impl FromValue for OwnedViewModel {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        <ViewModel as FromValue>::from_value(value).map(Self)
    }
}

/// 🎬️ One request against the guest's headless view session.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewRequest {
    Run { capability_id: String, input: serde_json::Value, view_state: OwnedViewModel },
    ReadSelection,
}

/// 🧾️ The guest's answer to a [`ViewRequest`].
#[derive(Clone, Debug, PartialEq)]
pub enum ViewReply {
    Ran { output: Option<serde_json::Value>, mutations: usize, diagnostics: Vec<String> },
    Selection(serde_json::Value),
}

/// 📣️ What a preview warning starts with when it is a notice the verb publishes to the person.
pub const NOTICE_WARNING_PREFIX: &str = "notice: ";

/// 🪟️ The preview warning of a verb that changes only view state: it runs statefully in the headless view session instead of through a document transaction.
pub const VIEW_SESSION_WARNING: &str = "view-session: the action changes only view state (selection, camera, tool, draft or config); it runs in the headless view session and commits no document transaction";
