//! 🔁️ Cad transformations and persisted primitive edits over the linked-edit inference owners (see `../💡️inferences/🔗️linked-edit/🦀️.rs`); split from the inference crate to keep each crate inside its source boundary.

pub(crate) use semio_s_artifact_cad_cad_inferences::{linked_edit, notice, primitive_hash};

#[path = "."]
pub mod transformation_apply {
    #[path = "🔁️apply-transformation/🦀️.rs"]
    mod component;
    pub use component::*;
}
#[path = "."]
pub mod brep_bridge {
    #[path = "🧱️brep-bridge/🦀️.rs"]
    mod component;
    pub use component::*;
}
