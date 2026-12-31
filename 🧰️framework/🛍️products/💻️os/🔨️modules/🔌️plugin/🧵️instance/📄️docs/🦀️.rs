//! 📄️ Instance components of the plugin SDK: media transfers and envelope jobs.

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;

#[path = "📥️staging/🎟️lease/🦀️.rs"]
pub mod docs_lease;
#[path = "📥️staging/📨️dispatch/🦀️.rs"]
pub mod docs_dispatch;
#[path = "📥️staging/🔌️plugin-app-impl/🦀️.rs"]
pub mod docs_plugin_app_impl;
#[path = "📥️staging/🔒️close-ladder/🦀️.rs"]
pub mod docs_close_ladder;
#[path = "📥️staging/🖼️render/🦀️.rs"]
pub mod docs_render;
#[path = "📥️staging/🧵️instance-root/🦀️.rs"]
pub mod docs_instance_root;
#[path = "📥️staging/🧾️typed-operations/🦀️.rs"]
pub mod docs_typed_operations;
#[path = "📥️staging/🧱️components/🦀️.rs"]
pub mod docs_components;
#[path = "📥️staging/📥️media-download/🦀️.rs"]
pub mod docs_media_download;

#[path="📥️staging/📸️checkpoint/🦀️.rs"]
pub mod native_checkpoint_export;

pub use semio_plugin_instance_docs_envelope::ingress as docs_ingress;
pub use semio_plugin_instance_docs_envelope::maintenance_ladder as docs_maintenance_ladder;
pub use semio_plugin_instance_docs_envelope::projection_mount;
pub use semio_plugin_instance_docs_envelope::ReplayIngressPoll;
pub use semio_plugin_document_media::ArchiveLoadIntent;

/// 🗂️ Bounded archive byte-reference queries and receipts.
#[path = "📦️archive-byte-references/🦀️.rs"]
pub mod archive_byte_references;
