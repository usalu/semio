//! 🎥️ The headless view session's port types: the stateful verb a guest runs and the selection it reads back.

use super::ViewModel;

/// 🎬️ One request against the guest's headless view session.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewRequest {
    Run { capability_id: String, input: serde_json::Value, view_state: ViewModel },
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
