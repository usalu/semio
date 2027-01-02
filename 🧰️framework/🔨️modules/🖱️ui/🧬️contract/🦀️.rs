//! 📃️ Canonical flat semantic documents, exact resident custody, assembly and paged patches.
#[path = "staged-metadata.rs"]
mod staged_metadata;
pub use staged_metadata::{staged_form_status_metadata, STAGED_FORM_ROOT_KEY, STAGED_FORM_STATUS_EXTENSION, STAGED_FORM_STATUS_KEY};
pub use semio_ui_contract_values::*;
pub use semio_ui_contract_actions::*;
pub use semio_ui_contract_presentation::*;
pub use semio_ui_contract_components::*;
pub use semio_ui_contract_operations::*;
pub use semio_ui_contract_builder::*;
pub use semio_ui_contract_text_edit::*;
pub use semio_ui_contract_identity::*;
#[path="🧹️row-action-sweep/🦀️.rs"]
mod row_action_sweep;
pub use row_action_sweep::merge_swept_args;
#[path="📃️document/🦀️.rs"]
mod document;
pub use document::*;
pub use semio_ui_contract_window_resource as window_resource;
#[path="🧾️fields/🦀️.rs"]
mod fields;
#[path="♻️retirement/🌳️typed/📋️fields/🦀️.rs"]
mod typed_retirement;
#[path="🧾️copy/🦀️.rs"]
mod typed_copy;
#[path="🧾️compare/🦀️.rs"]
mod typed_compare;
#[path="♻️retirement/👷️worker/🦀️.rs"]
mod worker_retirement;
pub use worker_retirement::{ui_worker_retirement_admission,ui_worker_retirement_permits,UI_WORKER_RETIREMENT_POLICY};
#[path="🧬️schema/🦀️.rs"]
pub mod schema_metadata;
#[path="♿️accessibility/🦀️.rs"]
mod accessibility_projection;
pub use accessibility_projection::*;

#[cfg(test)]
/// 🚧️ Serializes the tests that open, assemble or compare through the process-wide retained arena and resident ledger.
pub(crate) fn arena_test_gate() -> std::sync::MutexGuard<'static, ()> {
    static GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    GATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]#[path="🧪️tests/🛬️receive/🦀️.rs"]mod native_receiving_tests;

#[path="📊️table-cell-pick/🦀️.rs"]
mod table_cell_pick;
pub use table_cell_pick::{table_column_window_key, table_pinned_columns, table_pinned_rows, TableBandAxis, TableCellPick, WindowTableProjection, TABLE_COLUMN_WIDTH_PX, TABLE_ROW_HEADER_WIDTH_PX};

#[path = "external-link.rs"]
mod external_link;
pub use external_link::{is_external_link, EXTERNAL_LINK_MAX_BYTES};
