//! 🏗️ Remodeling reconstruction tool run (`📋️tool-run-contract.md` §2.4, §3.7): the `ToolRunDefinition`
//! vocabulary and the run and revalidate jobs. The run job ingests the base document's frames, drives the
//! observed [`ReconstructionEngine`] and turns every pipeline decision into trace records and steps:
//! frame verdicts, per-candidate match verdicts (accepted = success, ratio test = warning, cross check =
//! danger), registered cameras and triangulated points as `instance3d` records the moment they appear,
//! pruned points turning danger, depth maps, dense points and the extracted mesh. Its products are
//! provisional `append-content` ops plus one `commit-reconstruction` op; nothing reaches the document before
//! finalize. Source of record: `🔣️.json` beside this file.

use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::{stream_camera_id, LensEstimates, RadialEstimate, StreamLensEstimate, LENS_ESTIMATES_ASSET_ID, LENS_ESTIMATES_MIME};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::{MotionPath, MotionPathSample, MotionPaths, MOTION_PATHS_ASSET_ID, MOTION_PATHS_MIME};
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::BoundedDecodeProgress;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::BoundedStillDecoder;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::CompressedChunkRope;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::EngineObservation;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::EngineStage;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::EngineStatus;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{MotionTrack, StreamLens};
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{relative_sharpness, FrameAcceptance, FrameCapture};
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::ReconstructionEngine;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{DepthHelpers, DEPTH_TASK};
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{FRAME_RESIDENT_BYTES, MAX_FRAME_LONG_EDGE_PX};
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::TerminalGeoPreparation;
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::{build_engine_params, stream_intrinsics};
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::camera_pose_components;
use semio_s_artifact_remodel_remodeling_geo::editor::remodeling::engine::geo as remodeling_geo;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset;
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::watertight_snapshot;
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::RasterPngPreparation;
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::RasterPngProgress;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::automatic_ground_placement;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::{FRAMES_RECORDED, FRAME_BLURRED, FRAME_UNPLACED, FRAME_UNREADABLE};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_placement::update_placement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Placement;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::commit_reconstruction;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_tracks::replace_tracks;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_sparse::replace_sparse;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_trajectory::replace_trajectory;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_dense::replace_dense;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseCloud;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::AppendContent;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::CommitReconstruction;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::ReconstructionAssetCommit;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::mesh_is_within_resolution_envelope;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_mesh_content_handle;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_texture_layout, MeshPacking};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraPosePreview;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraTrajectory;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoProducts;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MotionTrackSummary, TrackClass};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Float32Buffer;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QcReportSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentDigest;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingMesh;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SparseCloud;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{excluded_photos, DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::WatertightReportSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DURABLE_CHUNK_RAW_BYTES;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::placed_instance;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, ValueError};
use semio_ui_locale::LocalizedLabel;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunStepArg, ToolRunStepKind, ToolRunStepRing,
    ToolRunTickWriter, ToolRunTraceKind, ToolRunTraceSubject, TOOL_RUN_REASON_CONFLICT,
};
pub use semio_framework_tool_run::{tool_run_format, ToolRunProgress, ToolRunState, ToolRunVerdict};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

pub use semio_s_artifact_remodel_remodeling_session_contract::editor::remodeling::reconstruction_session_contract::*;

#[path = "🛰️provisional-view/🦀️.rs"]
mod provisional_view;
use provisional_view::*;
#[path = "🔑️trace-checkpoint-and-ingestion/🦀️.rs"]
mod trace_checkpoint_and_ingestion;
pub use trace_checkpoint_and_ingestion::*;

use semio_s_artifact_remodel_remodeling_session_products::editor::remodeling::reconstruction_session_products::*;

#[path = "🗂️colmap-views/🦀️.rs"]
mod colmap_views;
pub use colmap_views::*;

#[path = "🏃️run-job/🦀️.rs"]
mod run_job;
pub use run_job::*;

#[path = "🔍️revalidate-job/🦀️.rs"]
mod revalidate_job;
pub use revalidate_job::*;

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
