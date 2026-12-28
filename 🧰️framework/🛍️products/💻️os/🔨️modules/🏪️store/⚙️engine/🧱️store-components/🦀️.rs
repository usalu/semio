//! 🧱️ ArtifactStore components for log, owners, wire and cursor, and the Store mint witness.
//!
//! 🧭️ Layering and decomposition: `PLAN-OS-KERNEL-CRATES.md` sections 6 and 7 (`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/🪓️monolith-split`).

#[path = "📥️lifted/🏪️store/🦀️.rs"]
pub mod lifted_store;
#[path = "📥️lifted/🧾️document/🦀️.rs"]
pub mod lifted_document_materialize;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod unit_tests;

/// 🏁️ How a finished replay's drafts are authored: overwrite them in every alternative and checkpoint containing the
/// operations, supersede them within the existing alternative `alternative_id` only (the line the replay was viewed on — the
/// undo or redo of a finalize), or keep the originals and branch a new alternative `name` at the head that supersedes them.
#[derive(Clone, Debug, PartialEq, Eq,semio_framework_value::RetireOwned)]
pub enum HistoryFinalization {
    Overwrite,
    Scope { alternative_id: String },
    Alternative { name: String },
}

/// ✏️ Where an authored supersession applies: every alternative, one existing alternative, or a new alternative branched at
/// the head.
pub enum SupersedeScope {
    Document,
    Alternative(String),
    NewAlternative(String),
}
