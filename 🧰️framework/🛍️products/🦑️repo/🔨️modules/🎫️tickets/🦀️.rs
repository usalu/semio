//! 🎫️ The ticket domain of the semio repository: the dated id and path scheme, the
//! `🎫️ticket.json` document codec, the open/close/reopen/change lifecycle, the important-document
//! transaction, generated-output purging, search, plan/spec source resolution and issue synchronisation.
//!
//! Every filesystem touch goes through [`TicketStore`], every issue mutation through the
//! `IssueTracker` port of `🧩️providers`, every clock read through [`Clock`] and every emission
//! through [`EventSink`], so the whole lifecycle runs in memory with nothing on disk and no `gh`
//! on the machine — see `🧪️tests/🔓️open-close-reopen-lifecycle`.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧬️schema/🔣️.json
//! @see 🧰️framework/🛍️products/🦑️repo/AGENTS.md (§5.6, §8.10 — the ticket algebra and id rule)

use semio_framework_repo_model::{Interaction, InteractionFile, Ticket, TicketManagementData, TicketPlan, TicketStatus};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

pub use semio_framework_repo_tickets_core::*;

#[path = "💾️documents/🦀️.rs"]
mod documents;
pub use documents::*;

#[path = "📐️file-scope/🦀️.rs"]
mod file_scope;
pub use file_scope::*;

#[path = "🐙️issue-sync/🦀️.rs"]
mod issue_sync;
pub use issue_sync::*;

#[path = "📝️drafts/🦀️.rs"]
mod drafts;

#[path = "🔓️lifecycle/🦀️.rs"]
mod lifecycle;
pub use lifecycle::*;

#[path = "📇️index/🦀️.rs"]
mod index;
pub use index::*;

#[path = "🔎️search/🦀️.rs"]
mod search;
pub use search::*;

//#region 🧪️Tests

#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "./🧪️tests/🧹️purge-generated/🦀️.rs"]
mod purge_generated_tests;

#[cfg(test)]
#[path = "./🧪️tests/📇️listing-index/🦀️.rs"]
mod listing_index_tests;

//#endregion 🧪️Tests

#[cfg(test)]
#[path = "../🔗️graphql/🧪️tests/🌿️tickets/📁️scope/🦀️.rs"]
mod rooted_lifecycle_tests;
