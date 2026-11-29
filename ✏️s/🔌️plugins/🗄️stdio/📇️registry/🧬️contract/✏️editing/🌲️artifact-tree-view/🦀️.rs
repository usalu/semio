//! 🌲️ Artifact tree view: the windowed, read-only entity tree every stdio editor renders as its artifact tab body, built from the snapshot details provider and the per-artifact tree specs.

use pack::snapshot::ArtifactDsl;
use semio_framework_value::{Number, ToValue};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{tree_window_indexed_item, BuiltNode, Buildable, HasBase, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText};
use semio_s_artifact_stdio_contract_editing_details::{DslSnapshotDetailsProvider, SnapshotDetailPathSegment, SnapshotDetailValue, SnapshotDetailsProvider};
use semio_ui_contract as ui_contract;
use semio_ui_locale::Locale;

#[path = "🌳️artifact-tree/🦀️.rs"]
mod artifact_tree;
pub use artifact_tree::*;

#[path = "🗂️artifact-tree-specs/🦀️.rs"]
mod artifact_tree_specs;
pub use artifact_tree_specs::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
