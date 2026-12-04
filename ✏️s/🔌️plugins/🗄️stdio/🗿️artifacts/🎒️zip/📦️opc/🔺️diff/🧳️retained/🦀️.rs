//! 🧳 Retains private OPC edits through the original Store receipt.

use semio_s_artifact_stdio_zip_opc::opc::{OpcContentTypes, diff::{OpcContentTypeEdit, OpcContentTypeList, OpcDiff}};

#[path = "retained-content-type.rs"]
pub mod retained_content_type;
#[path = "content-type-projection.rs"]
pub mod content_type_projection;
#[path = "content-type-post.rs"]
pub mod content_type_post;
#[path = "content-type-row.rs"]
pub mod content_type_row;
#[path = "content-type-edit.rs"]
pub mod content_type_edit;
#[path = "content-type-growth.rs"]
pub mod content_type_growth;
#[path = "content-type-apply.rs"]
pub mod content_type_apply;
#[path = "relationship-preflight.rs"]
pub mod relationship_preflight;
#[path = "relationship-post.rs"]
pub mod relationship_post;
#[doc(hidden)]
#[path = "tracked-post.rs"]
pub mod tracked_post;

#[path = "relationship-authored.rs"]
pub mod relationship_authored;
#[path = "relationship-physical.rs"]
pub mod relationship_physical;
#[path = "relationship-apply.rs"]
pub mod relationship_apply;
#[path = "relationship-modify.rs"]
pub mod relationship_modify;

#[path = "relationship-insert.rs"]
pub mod relationship_insert;
#[doc(hidden)]
#[path = "row-storage-growth.rs"]
pub mod row_storage_growth;
#[path = "relationship-growth.rs"]
pub mod relationship_growth;



