//! 🚪️ Drawing editor IO commands: the retained SVG import and export-document jobs. Both are generic over the owning app and read their typed payload through an extractor the editor supplies, so the editor's command enum never has to live below them.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

/// 🧾️ The payload schema every retained Drawing tool command declares.
pub const DRAWING_BOUNDED_PAYLOAD_SCHEMA: &str = "drawing.tool-command.v1";

pub const DRAWING_EXPORT_TOOL_IDS: &[&str] = &["exportDocument"];

pub const DRAWING_EXPORT_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "exportDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

pub const DRAWING_IMPORT_RAW_BYTES: usize = 22_369_880 + 4096;

pub const DRAWING_IMPORT_TOOL_IDS: &[&str] = &["importDocument"];

pub const DRAWING_IMPORT_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "importDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

//#region 🪢️TaxonomyMounts
#[path = "../🎮️commands/📤️export-document/🧵️export/🦀️.rs"]
pub mod export;
#[path = "../🎮️commands/📥️import-image/🧵️stream/🦀️.rs"]
pub mod image_stream;
#[path = "../🎮️commands/📥️import-document/🧵️stream/🦀️.rs"]
pub mod document_stream;
#[path = "../🎮️commands/📥️import-document/🧵️admission/🦀️.rs"]
pub mod import;
//#endregion 🪢️TaxonomyMounts
