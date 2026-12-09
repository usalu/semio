//! 🧱️ The base of the ticket domain: the error and result types, the dated id and path scheme, the `🎫️ticket.json` document codec, the store and the clock and event ports every other ticket module builds on.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧬️schema/🔣️.json

use semio_framework_repo_model::{Interaction, InteractionFile, Ticket, TicketAgent, TicketManagementData, TicketPlan, TicketStatus};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

//#region 🔁️Reexports

/// 🔁️ The provider shapes a client of this crate needs in order to call it.
///
/// A client may not name `semio-framework-repo-providers` itself — a generated test host links only
/// the crate under test — so everything the ticket API takes or returns is re-exported here
/// explicitly, per the repository's "reexport explicitly if the client needs it" rule.
pub use semio_framework_repo_providers::{IssueTracker, ManagementIssue, ManagementLabel, ManagementMilestone, ManagementProviders, McpClientKind, NullManagementProvider, ProviderError, ProviderResult};

//#endregion 🔁️Reexports

//#region ❌️Errors

/// ⚠️ Every ticket failure, carrying a class for machine consumers and the Go message verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketError {
    pub class: String,
    pub message: String,
}

impl TicketError {
    /// 🆕️ Builds an error of a class.
    pub fn new(class: &str, message: impl Into<String>) -> TicketError {
        TicketError { class: class.to_string(), message: message.into() }
    }

    /// 🚫️ An input the caller may correct.
    pub fn invalid(message: impl Into<String>) -> TicketError {
        TicketError::new("invalid", message)
    }

    /// 🔍️ A ticket, document or node that is not there.
    pub fn not_found(message: impl Into<String>) -> TicketError {
        TicketError::new("not-found", message)
    }

    /// 💥️ A store operation that failed.
    pub fn store(message: impl Into<String>) -> TicketError {
        TicketError::new("store", message)
    }

    /// 🔀️ A state that forbids the requested transition.
    pub fn conflict(message: impl Into<String>) -> TicketError {
        TicketError::new("conflict", message)
    }
}

impl std::fmt::Display for TicketError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for TicketError {}

/// 🎯️ The result of every operation in this crate.
pub type TicketResult<T> = Result<T, TicketError>;

//#endregion ❌️Errors

#[path = "../🪪️ids/🦀️.rs"]
mod ids;
pub use ids::*;

#[path = "../📄️codec/🦀️.rs"]
mod codec;
pub use codec::*;

#[path = "../🗄️store/🦀️.rs"]
mod store;
pub use store::*;

#[path = "../⏰️ports/🦀️.rs"]
mod ports;
pub use ports::*;
