//! ⚙️ Reconstruction engine: cooperative staged pipeline turning decoded frames into textured meshes,
//! previews and quality reports. Ties every sibling domain topic file together into the actual
//! video-in → watertight-mesh-out pipeline, self-contained (it never reaches back up at the artifact's
//! document types — the app-level translation layer in `🦀️.rs` does that in both directions).

// 🔗️ Sibling engine topic files, aliased to their pre-merge crate names so every path in
// this file is byte-identical to the crate it was moved from (see 🦀️.rs for the wiring).
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_dense::editor::remodeling::engine::dense as remodeling_dense;
use semio_s_artifact_remodel_remodeling_feature::editor::remodeling::engine::feature as remodeling_feature;
use semio_s_artifact_remodel_remodeling_geo::editor::remodeling::engine::geo as remodeling_geo;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_motion::editor::remodeling::engine::motion as remodeling_motion;
pub use remodeling_motion::{MotionConfig, MotionTrack};

#[path = "📥️frame-ingest/🦀️.rs"]
mod frame_ingest;
pub use frame_ingest::*;

#[path = "🎛️engine-vocabulary/🦀️.rs"]
mod engine_vocabulary;
pub use engine_vocabulary::*;

#[path = "🏗️engine-core/🦀️.rs"]
mod engine_core;
pub use engine_core::*;

#[path = "🔬️sparse-stages/🦀️.rs"]
mod sparse_stages;
pub use sparse_stages::{BundleProgress, FeaturePreparation, PairMatchPreparation, StreamLens, TrackPreparation};
use sparse_stages::*;
#[cfg(any(test, feature = "testkit"))]
pub use sparse_stages::append_luma_slice;

#[path = "🧊️dense-and-meshing-stages/🦀️.rs"]
mod dense_and_meshing_stages;
pub use dense_and_meshing_stages::{DenseStereoPreparation, MeshingPreparation};
use dense_and_meshing_stages::*;

#[path = "🏃️motion-stage/🦀️.rs"]
mod motion_stage;

#[path = "🎯️track-alignment-stage/🦀️.rs"]
mod track_alignment_stage;
pub use track_alignment_stage::TrackAlignmentPreparation;

#[path = "👁️preview-and-products/🦀️.rs"]
mod preview_and_products;
pub use preview_and_products::*;

// #region 🔖️Preview

#[cfg(test)]
#[path = "🧪️tests/🔬️terminal-sparse-chunk/🦀️.rs"]
mod terminal_sparse_chunk_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️scale/🦀️.rs"]
mod scale_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️exact-surface/🦀️.rs"]
mod exact_surface_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️keypoint-coordinates/🦀️.rs"]
mod keypoint_coordinate_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️scene-scale/🦀️.rs"]
mod scene_scale_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️pair-selection/🦀️.rs"]
mod pair_selection_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️dense-views/🦀️.rs"]
mod dense_view_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️memory-shortage/🦀️.rs"]
mod memory_shortage_tests;

// #endregion 🔖️Preview

// #region 🔖️Tests

// #endregion 🔖️Tests
