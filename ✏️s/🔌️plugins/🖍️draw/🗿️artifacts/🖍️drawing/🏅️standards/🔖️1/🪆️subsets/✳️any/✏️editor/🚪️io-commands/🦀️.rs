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

pub const DRAWING_SVG_RAW_BYTES: usize = 16_777_216 + 4096;

pub const DRAWING_SVG_TOOL_IDS: &[&str] = &["importSvg"];

pub const DRAWING_SVG_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "importSvg", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

//#region 🪢️TaxonomyMounts
#[path = "../🎮️commands/📤️export-document/🧵️export/🦀️.rs"]
pub mod export;
#[path = "../🎮️commands/📥️import-svg/🧵️admission/🦀️.rs"]
pub mod svg;
//#endregion 🪢️TaxonomyMounts
