//! 📤️ Deterministic, resumable Layout export jobs.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_layout_layout_engine_json::JsonScalar;
pub use semio_s_artifact_layout_layout_engine_json::PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE;
use semio_s_artifact_layout_layout_engine_json::JsonValidationCursor;
use semio_s_artifact_layout_layout_engine_json::MAX_LAYOUT_EXPORT_DECODED_ITEMS;
use semio_s_artifact_layout_layout_engine_json::MAX_LAYOUT_EXPORT_STRING_BYTES;
use semio_s_artifact_layout_layout_engine_json::MAX_LAYOUT_EXPORT_CONTENT_BYTES;
use semio_s_artifact_layout_layout_engine_json::StringSource;
use semio_s_artifact_layout_layout_engine_json::{TypedJsonCursor,ChildJsonCursor};
use semio_s_artifact_layout_layout_engine_json::TypedJsonNode;
use semio_s_artifact_layout_layout_engine_json::finite_json_number;
use semio_s_artifact_layout_layout_engine_json::frame_bounds;
use semio_s_artifact_layout_layout_engine_json::typed_json_node_owned_bytes;
use semio_s_artifact_layout_layout_model::{Frame, GridSettings, LayoutBounds, Page, PageOverride};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_framework_action_bus::RetainedToolWireInput;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
#[cfg(any(test, feature = "testkit"))]
use semio_framework_job::{Generation, InteractiveStage, RevisionId};
#[cfg(any(test, feature = "testkit"))]
use semio_framework_job_worker_authority::{BatchDriveConfig,BatchJobParams};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, StepContext};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactMediaExportCompletion, ArtifactMediaExportCredit, ArtifactMediaExportResult, ArtifactOutputChunks, ArtifactReservedToolJob, ArtifactSnapshotCloseLease, ArtifactToolCompletion};
use semio_plugin::{ArtifactReservedJob, ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, EphemeralEmit, Fault, MediaClass, MediaForm, MediaType};
use semio_framework_value_derive::{FromValue, ToValue};
use std::sync::Arc;
use semio_s_artifact_layout_layout_io::interchange::{InterchangeExportSession, InterchangeExportAdvance};
use semio_s_artifact_layout_layout_engine_json::dictionary::DictionaryJsonCursor;

#[path="📍️checkpoint/🦀️.rs"]mod checkpoint;
use semio_s_artifact_layout_layout_engine_export_primitives::output;
use output::{OutputWork,OUTPUT_BODY_BYTES,OUTPUT_COPY_BYTES};

#[path = "📜️export-contract-and-state/🦀️.rs"]
mod export_contract_and_state;
pub use export_contract_and_state::{LAYOUT_EXPORT_PAYLOAD_SCHEMA, LAYOUT_EXPORT_TOOL_IDS, LAYOUT_MEDIA_EXPORT_PAYLOAD_SCHEMA, LAYOUT_MEDIA_EXPORT_SCHEMA, LAYOUT_MEDIA_EXPORT_TOOL_ID, LayoutExportCheckpoint, LayoutExportKind, LayoutExportPublication, LayoutExportPublicationKind, LayoutExportRequest, LayoutExportTurn, LayoutPublicationSlot, MAX_LAYOUT_EXPORT_CHECKPOINT_BYTES, MAX_LAYOUT_EXPORT_COMMAND_RAW_BYTES, MAX_LAYOUT_EXPORT_DIMENSION, MAX_LAYOUT_EXPORT_IMAGE_PIXELS, MAX_LAYOUT_EXPORT_FILES, MAX_LAYOUT_EXPORT_GUIDES_PER_PAGE, MAX_LAYOUT_EXPORT_LAYERS_PER_PAGE, MAX_LAYOUT_EXPORT_LINKS, MAX_LAYOUT_EXPORT_OUTPUT_BYTES, MAX_LAYOUT_EXPORT_PAGES, MAX_LAYOUT_EXPORT_PARENT_PAGES, MAX_LAYOUT_EXPORT_PIXELS, MAX_LAYOUT_EXPORT_PLAN_ITEMS, MAX_LAYOUT_EXPORT_RAW_BYTES, MAX_LAYOUT_EXPORT_SPREADS, MAX_LAYOUT_EXPORT_SPREAD_PAGE_IDS, MAX_LAYOUT_EXPORT_STORIES, MAX_LAYOUT_EXPORT_STYLES};
pub use export_contract_and_state::LayoutPackageAssets;
/// 📏️ Bounds the retained link and entry copied by one package lookup.
pub const fn package_asset_lookup_copy_bytes() -> usize { std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry>>() }
#[cfg(any(test, feature = "testkit"))]
pub use export_contract_and_state::LayoutExportCommit;
use export_contract_and_state::{BASE64_INPUT_BYTES_PER_UNIT, ChunkRope, ExportStage, FramePlanTurn, NestedValidationCursor, LAYOUT_EXPORT_CHECKPOINT_MAGIC, LayoutCloseTurn, LayoutExportCloseStage, MAX_LAYOUT_EXPORT_AUTHORITY_BYTES, OUTPUT_CHUNK_BYTES, PackageSection, PdfItem, PdfPagePlan, PdfRaster, RasterStorage, PdfSection, PngRowSection, ZipEntry, ZipState, PackageMember, layout_close_step};
#[cfg(any(test, feature = "testkit"))]
use export_contract_and_state::MAX_LAYOUT_EXPORT_OUTPUT_CHUNKS;

use semio_s_artifact_layout_layout_engine_export_primitives::plan_storage;
type PlanItems=plan_storage::PlanList<PdfItem>;
type PlanPages=plan_storage::PlanList<PdfPagePlan>;
pub use plan_storage::PlanOffsets;

#[path = "🏗️job-admission-and-close/🦀️.rs"]
mod job_admission_and_close;
pub use job_admission_and_close::LayoutExportJob;

#[path = "🎯️options/🦀️.rs"]
mod options;
pub use options::{check_raster, max_side_scale, output_fault, PageSet, page_entry_name, page_progress_preview, page_selection, pages_fault, projected_scale, raster_fault, raster_scale, raster_size, resolution_fault, LAYOUT_EXPORT_OUTPUT_LIMIT, LAYOUT_EXPORT_FILE_TOO_LARGE, MAX_LAYOUT_EXPORT_PNG_BYTES, LAYOUT_EXPORT_DPI, LAYOUT_EXPORT_PAGES_INVALID, LAYOUT_EXPORT_RASTER_TOO_LARGE, LAYOUT_EXPORT_RESOLUTION_INVALID, MAX_LAYOUT_EXPORT_SCALE, PAGE_ENTRY_NAME_BYTES};

#[path = "📚️pages/🦀️.rs"]
mod pages;

#[path = "🪆️reduce/🦀️.rs"]
mod reduce;

#[path = "🃏️cards/🦀️.rs"]
mod cards;
use cards::ExportCards;

#[path = "✅️validate-plan-and-svg/🦀️.rs"]
mod validate_plan_and_svg;
pub use validate_plan_and_svg::bounded_id;
use validate_plan_and_svg::finite_dimension;

#[path = "📕️pdf-png-and-package-encoding/🦀️.rs"]
mod pdf_png_and_package_encoding;

#[path = "⏭️advance-commit-and-codec/🦀️.rs"]
mod advance_commit_and_codec;
pub use advance_commit_and_codec::{output_name, sanitize_filename};
use advance_commit_and_codec::{decode_base64, encode_checkpoint, push_u16, push_u32};
#[cfg(test)]
use advance_commit_and_codec::crc32_update;
#[cfg(any(test, feature = "testkit"))]
use advance_commit_and_codec::decode_checkpoint;

//#region 🧪️Testkit
#[cfg(any(test, feature = "testkit"))]
#[path = "🧪️testing/🦀️.rs"]
mod test_oracle;
#[cfg(any(test, feature = "fidelity-tests"))]use semio_s_artifact_layout_layout_engine_export_primitives::test_oracle::{append_plan_fixture,close_plan_fixture,close_original_fixture,fixture_effect};
#[cfg(any(test, feature = "testkit"))]
pub use test_oracle::{encode_export_checkpoint_fixture,decode_export_checkpoint_fixture,append_offset_fixture,append_output_fixture,close_output_fixture,output_append_refused_fixture,LAYOUT_EXPORT_FIXTURE_STOCK, LAYOUT_EXPORT_FIXTURE_TURN, LAYOUT_EXPORT_FIXTURE_TURN_BUDGET, LayoutExportObserved, drive_job_batch, export_document_pdf_headless_batch, export_document_png_headless_batch, export_document_svg_headless_batch, export_package_zip_headless_batch, headless_batch_export, headless_page_export, layout_export_fixture_caller, run_layout_export_headless_batch, begin_media_projection_fixture, media_projection_position_fixture, export_stage_fixture, stage_fault_publication_fixture, publication_slot_fixture};

/// 🧪️ The white-box surface of the companion laws: every module the job record, its stages and its codecs live in.
#[cfg(any(test, feature = "testkit"))]
pub mod testkit {
    pub use super::{advance_commit_and_codec::*, export_contract_and_state::*, job_admission_and_close::*, pdf_png_and_package_encoding::*, validate_plan_and_svg::*};
}
//#endregion 🧪️Testkit

#[cfg(test)]
#[path = "🧪️tests/📄️large-sheet/🦀️.rs"]
mod large_sheet_tests;

#[path = "🎨️faithful-primitives/🦀️.rs"]
mod faithful_primitives;
#[path = "🖼️original-image/🦀️.rs"]
mod original_image;
pub use original_image::MAX_LAYOUT_EXPORT_ORIGINAL_ASSET_BYTES;
pub use semio_framework_pixels::image_decoding::PagedRasterFormat;
use faithful_primitives::{FidelityState, PaintShape};

#[cfg(all(feature = "fidelity-tests", not(test)))]
#[path = "🧪️tests/🎨️fidelity/🦀️.rs"]
pub mod fidelity_tests;

#[path="📄️paragraph-planning/🦀️.rs"]
mod paragraph_planning;
use paragraph_planning::ExportTextState;

#[cfg(test)]
#[path="🧪️tests/📄️paragraph/🦀️.rs"]
mod paragraph_export_tests;

use semio_s_artifact_layout_layout_engine::scene::drawing_planning::composition::{DrawingCompositionState,DrawingCompositionTurn};
use semio_s_artifact_layout_layout_engine::scene::drawing_planning::{DrawingSourceAddress,DrawingPlacement};

#[path="🖼️frame-planning/🦀️.rs"]mod frame_planning;

#[cfg(test)]#[path="🧪️tests/🗺️planning/🦀️.rs"]mod retained_plan_tests;

#[cfg(test)]#[path="🧪️tests/♻️buffers/🦀️.rs"]mod physical_close_tests;

#[path="📖️drawing-read/🦀️.rs"]mod drawing_read;
pub use drawing_read::LayoutExportWorkTurn;
