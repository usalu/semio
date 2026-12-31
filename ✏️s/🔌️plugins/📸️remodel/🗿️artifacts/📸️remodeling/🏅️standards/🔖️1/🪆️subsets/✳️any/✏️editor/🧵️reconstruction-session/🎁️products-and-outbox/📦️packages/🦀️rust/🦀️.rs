//! 🎁️ Bounded reconstruction products and publication.

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod remodeling {
        #[path = "."]
        pub mod reconstruction_session_products {
            use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
            use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{PointQualityEncoding, POINT_QUALITY_ASSET_ID, INSPECTION_MIME};
            use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::{stream_camera_id, LensEstimates, RadialEstimate, StreamLensEstimate, LENS_ESTIMATES_ASSET_ID, LENS_ESTIMATES_MIME};
            use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::{MotionPath, MotionPathSample, MotionPaths, MOTION_PATHS_ASSET_ID, MOTION_PATHS_MIME};
            use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{MotionTrack, StreamLens};
            use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::FrameCapture;
            use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::ReconstructionEngine;
            use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::TerminalGeoPreparation;
            use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::camera_pose_components;
            use semio_s_artifact_remodel_remodeling_geo::editor::remodeling::engine::geo as remodeling_geo;
            use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
            use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::watertight_snapshot;
            use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::RasterPngPreparation;
            use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::RasterPngProgress;
            use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::{FRAMES_RECORDED, FRAME_UNPLACED};
            use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content;
            use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::commit_reconstruction;
            use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_tracks::replace_tracks;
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
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoProducts;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MotionTrackSummary, TrackClass};
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Float32Buffer;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QcReportSnapshot;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentDigest;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentKind;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingMesh;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SparseCloud;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME};
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::WatertightReportSnapshot;
            use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DURABLE_CHUNK_RAW_BYTES;
            use semio_framework_job::{JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
            use semio_framework_value::{retained_clone::{RetainedCloneProgress, RetainedCloneStep}, ValueError};
            use std::collections::{BTreeSet, VecDeque};
            use semio_s_artifact_remodel_remodeling_session_contract::editor::remodeling::reconstruction_session_contract::*;
            #[path = "../../🦀️.rs"]
            mod products;
            pub use products::*;
            #[path = "../../📊️frame-index-admission.rs"]
            mod frame_index_admission;
            pub use frame_index_admission::FrameIndexAdmission;
            #[cfg(test)]
            #[path = "../../🧪️tests/📊️frame-index-admission/🦀️.rs"]
            mod frame_index_admission_tests;
            #[path = "../../📇️capture-copy-source.rs"]
            mod capture_copy_source;
            pub use capture_copy_source::CaptureCopy;
            #[path = "../../📷️capture-warning.rs"]
            mod capture_warning;
            pub use capture_warning::{CaptureWarning, CaptureWarningKind};
            #[cfg(test)]
            #[path = "../../🧪️tests/📷️capture-warning/🦀️.rs"]
            mod capture_warning_tests;
            #[cfg(test)]
            #[path = "../../🧪️tests/📇️capture-copy/🦀️.rs"]
            mod capture_copy_tests;
        }
    }
}
