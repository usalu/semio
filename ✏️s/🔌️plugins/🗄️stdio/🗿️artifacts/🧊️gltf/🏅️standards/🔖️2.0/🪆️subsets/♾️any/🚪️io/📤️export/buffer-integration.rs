//! 🧪️ Source-bound self-contained export buffer projection tests.
pub use semio_s_artifact_stdio_gltf_model_schema::standards;
use standards::v2_0::subsets::any::schema::{snapshot::{GltfJson, GltfSourceForm}, snapshot_root::GltfSnapshot};
use standards::v2_0::subsets::any::io::{encode_data_uri, export::{buffer_references::buffer_references, export_self_contained}};
const MESHOPT: &str = "EXT_meshopt_compression";
#[path = "🧭️buffer-selection.rs"] mod buffer_selection;
#[path = "🧩️buffer-overlay.rs"] mod buffer_overlay;

#[path = "🧩️buffer-view.rs"] mod retained_buffer_view;

#[path = "🧩️document-root.rs"] mod retained_document_root;
