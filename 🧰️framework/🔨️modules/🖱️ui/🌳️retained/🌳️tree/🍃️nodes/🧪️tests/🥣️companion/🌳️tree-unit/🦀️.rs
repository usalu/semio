//! 🌳️ The arena-backed `UiTree` unit laws, mounted over the public tree surface.

pub use semio_ui_arena::{Arena, NodeId};
pub use semio_ui_declaration::ui::{UiNode, UiTreeItemNode, UiTreeSectionNode};
pub use semio_ui_retained_tree_tree::*;
pub use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiNodeTable, UiRevision, UI_DOCUMENT_NODES};

#[path = "../../../../../../🧪️tests/🔬️targets-wgpu-tree-unit/🦀️.rs"]
mod tests;
