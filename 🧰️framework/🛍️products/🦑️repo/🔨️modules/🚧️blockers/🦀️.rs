//! 🚧️ Fleet blockers: event-sourced blocker reports with fingerprint deduplication, triage and ranking.
//!
//! One stream per machine at `<root>/.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`, written through the
//! append-only store of `📡️events`; every query folds all streams into a ranked projection.
//!
//! @see ./🧬️schema/🔣️.json
//! @see ./README.md

#[path = "📐️model/🦀️.rs"]
mod model;
pub use model::{Blocker, BlockerError, BlockerList, Category, ConfirmPayload, ConfirmRequest, Decision, ListQuery, Listing, Priority, ReportOutcome, ReportPayload, ReportRequest, ResolvePayload, ResolveRequest, Severity, Stamp, Status, Suggestion, SuggestionKind, SuggestionScope, TriagePayload, TriageRequest};
#[path = "🔑️fingerprint/🦀️.rs"]
mod fingerprint;
pub use fingerprint::{fingerprint, jaccard, normalize, tokens};
#[path = "✂️text/🦀️.rs"]
mod text;
pub use text::{cut_code_points, lone_surrogate_escape, well_formed_json};
#[path = "🏷️origin/🦀️.rs"]
mod origin;
pub use origin::{normalize_host, origin, valid_id, valid_origin};
#[path = "🛡️replay/🦀️.rs"]
mod replay;
pub use replay::{decode, declared, gate, Event, Problem, Warning, SCHEMA};
#[path = "📈️projection/🦀️.rs"]
mod projection;
pub use projection::{canonical, closes_cycle, fold, rank, score, similar, unresolved, Folded, Record};
#[path = "🪞️wire/🦀️.rs"]
mod wire;
pub use wire::{listed, listing, report_outcome, rows, table};
#[path = "🗄️store/🦀️.rs"]
mod store;
pub use store::{now_ms, Blockers};

/// 🧩️ Explicit re-export: `Blockers` methods take `&dyn Interrupt` and return events-store errors, so a client needs these names (and `serde_json`, whose `Value` is part of the payload shape) without declaring the events crate itself.
pub use semio_framework_repo_events::{serde_json, Interrupt, Progress, StoreError, Uninterrupted};

//#region 🧪️Tests

#[cfg(test)]
#[path = "./🧪️tests/✂️text/🦀️.rs"]
mod text_tests;

#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#endregion 🧪️Tests
