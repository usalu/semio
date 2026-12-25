//! 🧪️ Shared layout fixture support and its native unit laws have distinct source owners.

#[path = "🧰️context.rs"]
pub mod context;

/// 🔭️ The retained verb scope and active-page text the native laws assert through, re-exported for the companion test crate.
pub use crate::retained_command_factories::{blueprint_required_fault, window_refuses, LAYOUT_RETAINED_TOOL_IDS};
pub use crate::window_engagement_and_labels::layout_active_page_text;

/// 🗂️ Every retained verb whose publication contract writes the document or a child of it.
pub fn layout_document_writing_tool_ids() -> Vec<&'static str> {
    use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationLane};
    <crate::retained_command_factories::LayoutRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter()
        .chain(<crate::retained_command_factories::LayoutFileJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .filter(|contract| contract.lanes.iter().any(|lane| matches!(lane, ArtifactToolPublicationLane::Artifact | ArtifactToolPublicationLane::Child)))
        .map(|contract| contract.tool_id)
        .collect()
}
