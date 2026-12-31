//! 🎛️ Vocabulary of the reconstruction engine: the engine parameters, the stage, status and observation enums and the reconstruction frame helpers. See [`super`].

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_dense::editor::remodeling::engine::dense as remodeling_dense;
use semio_s_artifact_remodel_remodeling_feature::editor::remodeling::engine::feature as remodeling_feature;
use semio_s_artifact_remodel_remodeling_motion::editor::remodeling::engine::motion::MotionConfig;
use semio_s_artifact_remodel_remodeling_reconstruction_ingest::editor::remodeling::engine::frame_ingest::IngestParams;

// #region 🔖️Params
/// 🎛️ Every knob the staged pipeline needs, bundled with sane defaults: ingestion policy, the assumed
/// fallback focal-length ratio for uncalibrated frames, feature/matching/SfM/dense/mesh sub-configs (reusing each domain crate's own config type
/// directly rather than re-declaring their fields), and toggles for the optional motion/geo analyses.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct EngineParams {
    pub ingest: IngestParams,
    pub assumed_focal_ratio: f64,
    /// 🌀️ Fallback distortion for frames without an explicit capture calibration.
    pub distortion: remodeling_camera::Distortion,
    /// 🧭️ Which bounded detector scores keypoints; every policy is described by rBRIEF.
    pub detector: remodeling_feature::BoundedDetector,
    /// 🧭️ Upright (unsteered) descriptors instead of intensity-centroid steering; see
    /// [`remodeling_feature::BoundedDetectionPreparation`]'s `upright`. Off by default: on the orbit
    /// fixture steering pairs 83 of 91 accepted matches correctly at a 10° step against 56 of 67
    /// upright.
    pub upright_descriptors: bool,
    pub target_feature_count: usize,
    pub match_ratio: f32,
    pub match_mutual: bool,
    pub sequential_window: usize,
    /// 🕸️ Pairs a picture of a large capture brings into matching.
    pub max_pairs_per_frame: usize,
    /// 🔁️ Whether alike pictures far apart in capture order are matched.
    pub loop_closure: bool,
    pub sfm: semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::SfmConfig,
    pub dense: remodeling_dense::PatchMatchConfig,
    pub dense_source_views: usize,
    pub max_registered_cameras: usize,
    /// 👁️ Most views that get a depth map; `0` takes [`DENSE_VIEWS_MAX`].
    pub max_dense_cameras: usize,
    /// ☁️ Most points the fused cloud keeps.
    pub dense_max_points: usize,
    pub tsdf_voxel_size: f64,
    pub tsdf_truncation: f64,
    pub mesh: semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshParams,
    pub texture_enabled: bool,
    /// 🏃️ The motion stage's settings; absent skips the stage.
    pub motion: Option<MotionConfig>,
    pub geo_enabled: bool,
    pub geo_cell_size: f64,
}

impl Default for EngineParams {
    fn default() -> Self {
        Self {
            ingest: IngestParams::default(),
            assumed_focal_ratio: 0.8,
            distortion: remodeling_camera::Distortion::None,
            detector: remodeling_feature::BoundedDetector::ORB,
            upright_descriptors: false,
            target_feature_count: 500,
            match_ratio: 0.8,
            match_mutual: true,
            sequential_window: 2,
            max_pairs_per_frame: 16,
            loop_closure: true,
            sfm: semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::SfmConfig::default(),
            dense: remodeling_dense::PatchMatchConfig::default(),
            dense_source_views: 4,
            max_registered_cameras: 0,
            max_dense_cameras: 0,
            dense_max_points: 100_000,
            tsdf_voxel_size: 0.05,
            tsdf_truncation: 0.15,
            mesh: semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshParams::default(),
            texture_enabled: true,
            motion: None,
            geo_enabled: false,
            geo_cell_size: 0.5,
        }
    }
}

/// 📷️ Default pinhole intrinsics assumed for uncalibrated input: `fx = fy = focal_ratio *
/// max(width, height)` with the principal point at the image centre, in the engine's pixel-centre coordinates.
pub fn default_intrinsics(width: u32, height: u32, focal_ratio: f64, distortion: remodeling_camera::Distortion) -> remodeling_camera::Intrinsics {
    let f = focal_ratio * f64::from(width.max(height));
    remodeling_camera::Intrinsics { fx: f, fy: f, cx: f64::from(width) / 2.0, cy: f64::from(height) / 2.0, skew: 0.0, distortion }.in_pixel_centres()
}
// #endregion 🔖️Params

// #region 🔖️Pipeline
/// 🚦️ Named stage of the cooperative reconstruction state machine — mirrors the stage *names* the
/// not-yet-rewritten `remodeling_document::ReconstructionStage` plans to expose, without depending on that
/// crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum EngineStage {
    Idle,
    ExtractingFeatures,
    MatchingFeatures,
    EstimatingPoses,
    BundleAdjusting,
    TrackingMotion,
    DenseStereo,
    FusingVolume,
    ExtractingSurface,
    CleaningMesh,
    Texturing,
    Done,
    Failed,
}

/// 🧠️ Free memory every unit of work asks for first.
pub const MEMORY_HEADROOM_BYTES: usize = 8 << 20;

/// 🧠️ Working memory of one frame's feature pyramid per pixel.
pub const FEATURE_BYTES_PER_PIXEL: usize = 24;

/// 🧠️ Working memory of matching, pose estimation, bundle adjustment or motion tracking.
pub const SPARSE_STAGE_BYTES: usize = 32 << 20;

/// 🧠️ Bytes a kept depth map holds per pixel.
pub const DEPTH_MAP_BYTES_PER_PIXEL: usize = 8;

/// 🧠️ Working memory of the depth search of one view per pixel.
pub const DENSE_VIEW_BYTES_PER_PIXEL: usize = 96;

/// 🧠️ Working memory of fusion per point the cloud may keep.
pub const FUSED_POINT_BYTES: usize = 48;

/// 🧠️ Working memory of surface extraction or cleaning.
pub const SURFACE_STAGE_BYTES: usize = 64 << 20;

/// 🧠️ Working memory of texturing: the reduced views and the atlas.
pub const TEXTURING_STAGE_BYTES: usize = 96 << 20;

/// 🧠️ Whether the allocator grants `bytes` in one piece right now. The piece is given back at once.
pub fn allocatable(bytes: usize) -> bool {
    let mut probe: Vec<u8> = Vec::new();
    let granted = probe.try_reserve_exact(bytes).is_ok();
    std::hint::black_box(probe.as_ptr());
    granted
}

pub use remodeling_dense::DEPTH_TASK;

/// 🧵️ Workers beside the engine that each turn an [`remodeling_dense::encode_depth_task`] task into its answer.
pub trait DepthHelpers {
    /// 🔢️ Tasks that may be outstanding at once; `0` computes everything in the engine.
    fn capacity(&self) -> usize;
    /// 📤️ Hands `task` over and answers its ticket; `None` leaves it to the engine.
    fn submit(&mut self, task: &[u8]) -> Option<u64>;
    /// 📥️ `None` while `ticket` runs, then its answer once; an empty answer is a failed task.
    fn poll(&mut self, ticket: u64) -> Option<Vec<u8>>;
}

/// 🚫️ No helpers.
pub struct NoDepthHelpers;

impl DepthHelpers for NoDepthHelpers {
    fn capacity(&self) -> usize {
        0
    }

    fn submit(&mut self, _task: &[u8]) -> Option<u64> {
        None
    }

    fn poll(&mut self, _ticket: u64) -> Option<Vec<u8>> {
        Some(Vec::new())
    }
}

/// 📡️ What [`ReconstructionEngine::advance`] returns: still working (with the current stage and a coarse
/// `[0, 1]` progress estimate), finished, or failed with a human-readable reason.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineStatus {
    Working { stage: EngineStage, progress: f32 },
    Done,
    Failed(String),
}

/// 🔭️ One decision the pipeline took while observed ([`ReconstructionEngine::observe`]): every feature set,
/// match candidate verdict, pair, camera registration, triangulated or pruned point, depth map, fused cloud
/// and extracted mesh. A run job turns each into a visible trace record or step.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum EngineObservation {
    FeaturesExtracted { frame: usize, keypoints: usize },
    MatchAccepted { frame_a: usize, frame_b: usize, query: u32, candidate: u32, distance: u32 },
    MatchRatioRejected { frame_a: usize, frame_b: usize, query: u32, best: u32, second: u32 },
    MatchCrossCheckRejected { frame_a: usize, frame_b: usize, query: u32, candidate: u32 },
    PairMatched { frame_a: usize, frame_b: usize, matches: usize },
    /// 🧭️ Matches of a pair the geometric verification dropped as inconsistent with its best
    /// essential matrix.
    PairGeometryRejected { frame_a: usize, frame_b: usize, dropped: usize },
    TracksBuilt { tracks: usize },
    CameraRegistered { frame: usize, pose: remodeling_camera::CameraPose },
    CameraRejected { frame: usize },
    /// 🌱️ No seed pair could be solved: the capture has no registrable two-view geometry.
    SeedPairFailed { detail: String },
    PointTriangulated { track: usize, point: [f64; 3] },
    PointPruned { track: usize, point: [f64; 3] },
    /// 🧭️ The sparse reconstruction moved into the frame every later stage and the published result are in.
    FrameNormalized,
    DepthMapEstimated { view: usize, samples: usize },
    DenseCloudFused { points: usize },
    /// ☁️ The fused cloud keeps only `kept` of the `consistent` points.
    DenseCloudThinned { kept: usize, consistent: usize },
    /// 👁️ Only `views` of the `cameras` placed get a depth map.
    DenseViewsChosen { views: usize, cameras: usize },
    MeshExtracted { vertices: usize, triangles: usize },
    /// 🧊️ The surface lattice chosen for this reconstruction: voxels across the object, and the voxels
    /// across it the document's voxel size asked for.
    LatticeChosen { cells: u32, requested_cells: u32 },
    /// 🧠️ The frame count lowered the keypoints each frame keeps below the document's target.
    FeaturesCapped { per_frame: usize, requested: usize },
    /// 🎞️ The motion stage finished a frame with `tracks` points alive in it.
    MotionFrameTracked { frame: usize, tracks: usize },
    /// 🛤️ The motion stage classified its tracks.
    MotionTracksClassified { tracks: usize, moving: usize },
    /// 📉️ A global bundle adjustment `pass` finished an iteration at this robust reprojection error.
    BundleIteration { pass: usize, iteration: usize, error_px: f64 },
}

/// 🔢️ Ordinal of a non-terminal stage in the fixed pipeline, for [`ReconstructionEngine::progress`]. The optional
/// motion stage shares bundle adjustment's ordinal, so the coarse progress of a run without it is unaffected.
pub fn stage_ordinal(stage: EngineStage) -> usize {
    match stage {
        EngineStage::Idle => 0,
        EngineStage::ExtractingFeatures => 1,
        EngineStage::MatchingFeatures => 2,
        EngineStage::EstimatingPoses => 3,
        EngineStage::BundleAdjusting | EngineStage::TrackingMotion => 4,
        EngineStage::DenseStereo => 5,
        EngineStage::FusingVolume => 6,
        EngineStage::ExtractingSurface => 7,
        EngineStage::CleaningMesh => 8,
        EngineStage::Texturing => 9,
        EngineStage::Done | EngineStage::Failed => 10,
    }
}

/// 🗺️ Maps `crate::editor::remodeling::engine::mesh::mesh_pipeline_step`'s internal stage name to the engine-level stage it falls
/// under, so driving the mesh pipeline (Amendment: engine delegates meshing directly to
/// `crate::editor::remodeling::engine::mesh::mesh_pipeline_step`) still reports through the coarser [`EngineStage`] vocabulary.
pub fn mesh_stage_to_engine_stage(name: &str) -> EngineStage {
    match name {
        "marching_cubes" => EngineStage::ExtractingSurface,
        "unwrap" | "texture_bake" | "interchange" => EngineStage::Texturing,
        _ => EngineStage::CleaningMesh,
    }
}

/// 🏘️ Up to `k` other camera slot indices nearest to `ci` (by registration-order distance, which tracks
/// frame order for an [`crate::editor::remodeling::engine::sfm::IncrementalSfm`] reconstruction), sorted ascending for determinism —
/// the source-view selection for [`remodeling_dense::patchmatch_mvs`]/TSDF fusion.
pub fn neighbor_camera_indices(ci: usize, n: usize, k: usize) -> Vec<usize> {
    let mut idxs = Vec::with_capacity(k.min(n.saturating_sub(1)));
    let mut distance = 1;
    while idxs.len() < k && (ci >= distance || ci.saturating_add(distance) < n) {
        if ci >= distance {
            idxs.push(ci - distance);
        }
        if idxs.len() < k && ci + distance < n {
            idxs.push(ci + distance);
        }
        distance += 1;
    }
    idxs.sort_unstable();
    idxs
}

/// 👁️ Most views that get a depth map in one run.
pub const DENSE_VIEWS_MAX: usize = 150;

/// 👁️ Dense views every sparse point should be seen by.
const DENSE_VIEWS_PER_POINT: u8 = 3;

/// 📐️ Views closer together than this share of the scene depth, looking the same way, give the same depth map.
const DUPLICATE_BASELINE_SHARE: f64 = 0.01;

/// 📐️ Cosine of the angle below which two viewing directions count as the same.
const DUPLICATE_VIEW_COSINE: f64 = 0.996;

/// 👁️ The registered views that get a depth map, in order: every one but near-duplicates, and above `max` those that let the
/// most points be seen by [`DENSE_VIEWS_PER_POINT`] views, the rest of the room spread evenly. `seen` holds the points each
/// view observes, `centres` and `axes` where each view stands and looks, `depth` the typical scene depth.
pub fn dense_view_indices(centres: &[[f64; 3]], axes: &[[f64; 3]], seen: &[Vec<usize>], points: usize, depth: f64, max: usize) -> Vec<usize> {
    let mut distinct: Vec<usize> = Vec::with_capacity(centres.len());
    for view in 0..centres.len() {
        let duplicate = distinct.iter().any(|&other| {
            let apart = (0..3).map(|axis| (centres[view][axis] - centres[other][axis]).powi(2)).sum::<f64>().sqrt();
            apart < DUPLICATE_BASELINE_SHARE * depth && (0..3).map(|axis| axes[view][axis] * axes[other][axis]).sum::<f64>() > DUPLICATE_VIEW_COSINE
        });
        if !duplicate {
            distinct.push(view);
        }
    }
    if distinct.len() <= max {
        return distinct;
    }
    let mut wanted = vec![DENSE_VIEWS_PER_POINT; points];
    let mut chosen = vec![false; centres.len()];
    let mut taken = 0;
    while taken < max {
        let gain = |view: usize| seen[view].iter().filter(|&&point| wanted[point] > 0).count();
        let Some((best, _)) = distinct.iter().filter(|&&view| !chosen[view]).map(|&view| (view, gain(view))).filter(|&(_, gain)| gain > 0).max_by_key(|&(view, gain)| (gain, std::cmp::Reverse(view))) else { break };
        chosen[best] = true;
        taken += 1;
        seen[best].iter().for_each(|&point| wanted[point] = wanted[point].saturating_sub(1));
    }
    let rest: Vec<usize> = distinct.iter().copied().filter(|&view| !chosen[view]).collect();
    let room = max - taken;
    (0..room).for_each(|slot| chosen[rest[slot * rest.len() / room]] = true);
    distinct.retain(|&view| chosen[view]);
    distinct
}

/// 🎥️ Least cosine between the viewing axes of a view and a source view that looks at the same side of the scene.
const SOURCE_AXIS_COSINE: f64 = 0.5;

/// 🎥️ Up to `k` source views of the dense view `ci`, sorted ascending: the nearest places at least `min_baseline` away
/// that look the same way, else the nearest others. Places decide and not the order of the capture, which says
/// nothing about what two pictures share.
pub fn source_camera_indices(ci: usize, centres: &[[f64; 3]], axes: &[[f64; 3]], min_baseline: f64, k: usize) -> Vec<usize> {
    let distance = |other: usize| (0..3).map(|axis| (centres[other][axis] - centres[ci][axis]).powi(2)).sum::<f64>().sqrt();
    let turned = |other: usize| (0..3).map(|axis| axes[other][axis] * axes[ci][axis]).sum::<f64>() < SOURCE_AXIS_COSINE;
    let mut ranked: Vec<(bool, f64, usize, usize)> = (0..centres.len()).filter(|&other| other != ci && distance(other) >= min_baseline).map(|other| (turned(other), distance(other), other.abs_diff(ci), other)).collect();
    ranked.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
    let mut idxs: Vec<usize> = ranked.into_iter().take(k).map(|entry| entry.3).collect();
    idxs.sort_unstable();
    if idxs.is_empty() {
        return neighbor_camera_indices(ci, centres.len(), k);
    }
    idxs
}

/// 📐️ Least distance between a dense view and a source view, as a share of the view's scene depth.
pub const MIN_SOURCE_BASELINE_SHARE: f64 = 0.01;

/// 🌫️ The PatchMatch depth search of one view: the 5th to 95th percentile of the depths of the sparse
/// points it observes, widened by a margin in inverse depth. A view observing fewer than
/// [`MIN_VIEW_POINTS`] takes the whole cloud's depths, and only a cloud that says nothing the
/// configured range.
pub fn sparse_depth_range(points: &[[f64; 3]], observations: &[(usize, usize, [f64; 2])], camera: usize, pose: &remodeling_camera::CameraPose, configured: &remodeling_dense::PatchMatchConfig) -> (f32, f32) {
    const NEAR_FACTOR: f64 = 0.7;
    const FAR_FACTOR: f64 = 1.4;
    const MIN_VIEW_POINTS: usize = 8;
    let depth = |point: [f64; 3]| Some(pose.0.act(point)[2]).filter(|depth| depth.is_finite() && *depth > 0.0);
    let mut depths: Vec<f64> = observations.iter().filter(|observation| observation.0 == camera).filter_map(|observation| depth(*points.get(observation.1)?)).collect();
    if depths.len() < MIN_VIEW_POINTS {
        depths = points.iter().filter_map(|&point| depth(point)).collect();
    }
    if depths.len() < 2 {
        return (configured.depth_min, configured.depth_max);
    }
    depths.sort_by(f64::total_cmp);
    let trim = depths.len() / 20;
    ((depths[trim] * NEAR_FACTOR) as f32, (depths[depths.len() - 1 - trim] * FAR_FACTOR) as f32)
}

/// 🧭️ Moves the sparse reconstruction into the frame every later stage and the published result
/// assume: the centroid of the points near the median at the origin and their RMS radius at one unit, so far
/// mistriangulations do not shrink the object. A monocular
/// reconstruction's gauge is whatever the seed pair's unit baseline made it — on the orbit fixture
/// the scene came out ~9.5 units wide, twelve units from the origin — so without this the
/// document's millimetre voxel size (sized for a metre-scale scene) met a lattice of thirty-two
/// cells that covered a third of the object, and the result mesh sat far outside the view the
/// placeholder occupied. Cameras follow the same similarity: `t' = s (R c + t)`, so depths scale
/// with the points and the dense stage's sparse-derived depth ranges stay consistent.
pub fn normalize_reconstruction_frame(reconstruction: &mut semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction) {
    const MIN_POINTS: usize = 4;
    const OUTLIER_MEDIAN_RADII: f64 = 3.0;
    if reconstruction.points.len() < MIN_POINTS {
        return;
    }
    let median = |mut values: Vec<f64>| {
        let middle = values.len() / 2;
        *values.select_nth_unstable_by(middle, f64::total_cmp).1
    };
    let centre: [f64; 3] = std::array::from_fn(|axis| median(reconstruction.points.iter().map(|point| point[axis]).collect()));
    let radius = |point: &[f64; 3]| (0..3).map(|axis| (point[axis] - centre[axis]).powi(2)).sum::<f64>().sqrt();
    let reach = OUTLIER_MEDIAN_RADII * median(reconstruction.points.iter().map(radius).collect());
    let inliers: Vec<&[f64; 3]> = reconstruction.points.iter().filter(|point| radius(point) <= reach).collect();
    let count = inliers.len() as f64;
    let centroid: [f64; 3] = std::array::from_fn(|axis| inliers.iter().map(|point| point[axis]).sum::<f64>() / count);
    let rms = (inliers.iter().map(|point| (0..3).map(|axis| (point[axis] - centroid[axis]).powi(2)).sum::<f64>()).sum::<f64>() / count).sqrt();
    if !rms.is_finite() || rms < 1e-9 {
        return;
    }
    let scale = 1.0 / rms;
    for point in &mut reconstruction.points {
        *point = [(point[0] - centroid[0]) * scale, (point[1] - centroid[1]) * scale, (point[2] - centroid[2]) * scale];
    }
    for (_, pose) in &mut reconstruction.cameras {
        let rotated = pose.0.r.act(centroid);
        pose.0.t = [(rotated[0] + pose.0.t[0]) * scale, (rotated[1] + pose.0.t[1]) * scale, (rotated[2] + pose.0.t[2]) * scale];
    }
}

/// 🌫️ Points the preview of a running dense stage holds at most.
pub const DENSE_PREVIEW_MAX: usize = 8_192;

/// 🧊️ Finest lattice along the object's longest axis; with its padding it stays within
/// [`MAX_LATTICE_CELLS_PER_AXIS`].
pub const MAX_OBJECT_CELLS: f64 = 128.0;

/// 🧊️ Coarsest lattice along the object's longest axis.
pub const MIN_OBJECT_CELLS: f64 = 24.0;

const MAX_LATTICE_CELLS_PER_AXIS: i32 = 200;

/// 🎥️ One camera for the region of interest: its centre, its unit viewing axis and the tangent of half its view angle
/// across the shorter image side.
pub type ViewCone = ([f64; 3], [f64; 3], f64);

/// 🎯️ Least determinant of the mean of `I - d dᵀ` over the viewing axes `d` at which they meet in one place: below
/// it they are nearly parallel (a wall, a walk forward).
const CONVERGENCE_MINIMUM_DETERMINANT: f64 = 0.03;

/// 🎯️ Least share of the cameras that have the meeting place in front of them; outward-looking captures have not.
const CONVERGENCE_VIEWS_IN_FRONT: f64 = 0.8;

/// 🎯️ Fewest sparse points the sphere around the meeting place has to hold to stand for the region.
const REGION_MINIMUM_POINTS: usize = 8;

/// 🎯️ The point closest to all viewing axes, `None` when the cameras do not look at one common place.
fn convergence_point(views: &[ViewCone]) -> Option<[f64; 3]> {
    let determinant = |m: &[[f64; 3]; 3]| m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if views.len() < 3 {
        return None;
    }
    let (mut matrix, mut right) = ([[0.0; 3]; 3], [0.0; 3]);
    for (centre, axis, _) in views {
        for row in 0..3 {
            for column in 0..3 {
                let value = (f64::from(u8::from(row == column)) - axis[row] * axis[column]) / views.len() as f64;
                matrix[row][column] += value;
                right[row] += value * centre[column];
            }
        }
    }
    let whole = determinant(&matrix);
    if whole < CONVERGENCE_MINIMUM_DETERMINANT {
        return None;
    }
    let point: [f64; 3] = std::array::from_fn(|column| {
        let mut replaced = matrix;
        for row in 0..3 {
            replaced[row][column] = right[row];
        }
        determinant(&replaced) / whole
    });
    let ahead = views.iter().filter(|(centre, axis, _)| (0..3).map(|k| (point[k] - centre[k]) * axis[k]).sum::<f64>() > 0.0).count();
    (ahead as f64 >= CONVERGENCE_VIEWS_IN_FRONT * views.len() as f64).then_some(point)
}

/// 📦️ The box of what the capture is about. Cameras looking at one common place keep the points within the sphere that
/// fills half a picture at the median distance from that place, so far background stays out and a table is cut at a
/// straight face; otherwise all points count. Each axis spans the 2nd to 98th percentile of the points weighted by
/// their observations.
pub fn region_of_interest(points: &[[f64; 3]], observations: &[u32], views: &[ViewCone]) -> Option<([f64; 3], [f64; 3])> {
    if points.is_empty() {
        return None;
    }
    let distance = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
    let mut chosen: Vec<usize> = (0..points.len()).collect();
    if let Some(focus) = convergence_point(views) {
        let mut radii: Vec<f64> = views.iter().map(|&(centre, _, half_tangent)| distance(centre, focus) * half_tangent).collect();
        radii.sort_by(f64::total_cmp);
        let radius = radii[radii.len() / 2];
        let near: Vec<usize> = (0..points.len()).filter(|&index| distance(points[index], focus) <= radius).collect();
        if near.len() >= REGION_MINIMUM_POINTS {
            chosen = near;
        }
    }
    let weight = |index: usize| u64::from(observations.get(index).copied().unwrap_or(1).max(1));
    let trim = chosen.iter().map(|&index| weight(index)).sum::<u64>() / 50;
    let (mut low, mut high) = ([0.0; 3], [0.0; 3]);
    for axis in 0..3 {
        chosen.sort_by(|&a, &b| points[a][axis].total_cmp(&points[b][axis]));
        let past_trim = |sum: &mut u64, index: &usize| {
            *sum += weight(*index);
            *sum > trim
        };
        let mut sum = 0;
        low[axis] = chosen.iter().find(|&index| past_trim(&mut sum, index)).map_or(0.0, |&index| points[index][axis]);
        sum = 0;
        high[axis] = chosen.iter().rev().find(|&index| past_trim(&mut sum, index)).map_or(0.0, |&index| points[index][axis]);
    }
    Some((low, high))
}

pub fn compute_voxel_bounds_from_extrema(lo: [f64; 3], hi: [f64; 3], voxel_size: f64) -> ([i32; 3], [i32; 3]) {
    if !lo.iter().all(|value| value.is_finite()) || !hi.iter().all(|value| value.is_finite()) || voxel_size <= 0.0 {
        return ([-4; 3], [4; 3]);
    }
    let mut minimum = [0; 3];
    let mut maximum = [0; 3];
    for axis in 0..3 {
        let span = (hi[axis] - lo[axis]).max(voxel_size);
        let padding = span * 0.2;
        let raw_minimum = ((lo[axis] - padding) / voxel_size).floor() as i32 - 2;
        let raw_maximum = ((hi[axis] + padding) / voxel_size).ceil() as i32 + 2;
        let center = (raw_minimum + raw_maximum) / 2;
        let half = ((raw_maximum - raw_minimum) / 2).clamp(4, MAX_LATTICE_CELLS_PER_AXIS / 2);
        minimum[axis] = center - half;
        maximum[axis] = center + half;
    }
    (minimum, maximum)
}
// #endregion 🔖️Pipeline

/// 🔎️ Long edge of the images dense stereo matches and of the depth maps it keeps.
const DENSE_LONG_EDGE_PX: u32 = 640;

/// 🧠️ Most pixels all depth maps of a run hold together, at 8 bytes each.
const DENSE_DEPTH_PIXELS_MAX: usize = 14_000_000;

/// 🔎️ Integer factor by which dense stereo reduces a `width`×`height` frame when `views` frames get a depth map: down to
/// [`DENSE_LONG_EDGE_PX`], and further until all depth maps fit [`DENSE_DEPTH_PIXELS_MAX`].
pub fn dense_factor(width: u32, height: u32, views: usize) -> u32 {
    let edge = width.max(height).div_ceil(DENSE_LONG_EDGE_PX).max(1);
    let pixels = |factor: u32| (width / factor) as usize * (height / factor) as usize * views;
    (edge..width.min(height).max(edge)).find(|&factor| pixels(factor) <= DENSE_DEPTH_PIXELS_MAX).unwrap_or(edge)
}

/// 🌫️ Appends at most `share` world points of `map`, taken evenly from the pixels at least as confident as the average one. It
/// looks at about four pixels per point, so its cost does not grow with the map.
pub fn sample_depth_map(map: &remodeling_dense::DepthMap, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), share: usize, into: &mut Vec<[f64; 3]>) {
    let stride = (map.depth.len() / share.max(1).saturating_mul(4)) | 1;
    let seen = || (0..map.depth.len()).step_by(stride).filter(|&index| map.depth[index] > 0.0);
    let (count, sum) = seen().fold((0u64, 0u64), |(count, sum), index| (count + 1, sum + u64::from(map.confidence[index])));
    if count == 0 || share == 0 {
        return;
    }
    let confident = |index: &usize| u64::from(map.confidence[*index]) * count >= sum;
    let total = seen().filter(confident).count();
    let world = camera.0 .0.inverse();
    let chosen = seen().filter(confident).step_by(total.div_ceil(share).max(1));
    into.extend(chosen.map(|index| {
        let (x, y) = (index % map.width as usize, index / map.width as usize);
        let ray = camera.1.unproject_ray([x as f64, y as f64]);
        let depth = f64::from(map.depth[index]) / ray[2];
        world.act([ray[0] * depth, ray[1] * depth, ray[2] * depth])
    }));
}


#[cfg(test)]
#[path = "../🧪️tests/🔬️dense-views/🦀️.rs"]
mod dense_view_tests;

#[cfg(test)]
#[path = "../🧪️tests/🔬️scene-scale/🦀️.rs"]
mod scene_scale_tests;

#[cfg(test)]
#[path = "../🧪️tests/🔬️region/🦀️.rs"]
mod region_tests;
