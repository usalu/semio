//! 🧪️ Integration tests for funded borrowed snapshot projections.
extern crate semio_os_kernel as store;
pub use semio_s_artifact_stdio_gltf_model_snapshot_root::standards;
use standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use standards::v2_0::subsets::any::io::snapshot_codecs::pack_codec::borrowed_project::SnapshotSource;
use semio_framework_dsl_record::{BorrowedDslRecord, DslField, native_encoding::{FieldProjectionSource, projection_path_error}};
#[path = "borrowed-json-index.rs"] mod json_index;
#[path = "borrowed-json-path.rs"] mod json_path;
#[path = "borrowed-json-roots.rs"] mod json_roots;
#[path = "borrowed-json-alias-index.rs"] mod json_alias_index;
#[path = "borrowed-snapshot-selected.rs"] mod snapshot_selected;
