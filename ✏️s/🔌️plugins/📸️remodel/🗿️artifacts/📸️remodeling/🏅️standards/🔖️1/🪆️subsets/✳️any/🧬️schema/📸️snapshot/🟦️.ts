import {binary32,binary64,parseBinary32,parseBinary64,type Binary32,type Binary64} from "@semio-tech/framework/value/ieee754";
/** 🧬️ Remodeling snapshot schema — TypeScript twin of `📸️snapshot/🦀️.rs`.
 *
 *  Field names are declared once in Rust `snake_case`; the JSON key is serde's `camelCase`
 *  rename of it and the `.dsl.semio` key is its `kebab-case` rename, both derived here rather
 *  than transcribed, so a rename cannot silently desynchronise the two wire forms.
 *  The record specs below are the runtime half of these types: they drive decoding
 *  (unknown-key and missing-key rejection), encoding order and every default. */

//#region 🔖️Enums
export type MediaKind = "image-sequence" | "video";
export type VideoCodec = "avc" | "hevc" | "vp9" | "av1" | "mjpeg" | "unknown";
export type FeatureDetector = "orb" | "akaze" | "harris";
export type MatcherKind = "brute-force" | "kd-tree";
export type RobustLossKind = "l2" | "huber" | "cauchy";
export type DenseResolution = "low" | "medium" | "high";
export type MeshSource = "placeholder" | "reconstructed" | "imported";
export type TrackClass = "static" | "moving";
export type RemodelingContentKind = "sparse" | "mesh" | "image";

export const MEDIA_KINDS: readonly MediaKind[] = ["image-sequence", "video"];
export const VIDEO_CODECS: readonly VideoCodec[] = ["avc", "hevc", "vp9", "av1", "mjpeg", "unknown"];
export const FEATURE_DETECTORS: readonly FeatureDetector[] = ["orb", "akaze", "harris"];
export const MATCHER_KINDS: readonly MatcherKind[] = ["brute-force", "kd-tree"];
export const ROBUST_LOSS_KINDS: readonly RobustLossKind[] = ["l2", "huber", "cauchy"];
export const DENSE_RESOLUTIONS: readonly DenseResolution[] = ["low", "medium", "high"];
export const MESH_SOURCES: readonly MeshSource[] = ["placeholder", "reconstructed", "imported"];
export const TRACK_CLASSES: readonly TrackClass[] = ["static", "moving"];
export const REMODELING_CONTENT_KINDS: readonly RemodelingContentKind[] = ["sparse", "mesh", "image"];
//#endregion 🔖️Enums

//#region 🔖️Domain
export type Vec2 = [Binary32, Binary32];
export type Vec3 = [Binary32, Binary32, Binary32];
export type Vec4 = [Binary32, Binary32, Binary32, Binary32];
export type Vec5 = [Binary32, Binary32, Binary32, Binary32, Binary32];

/** 🧩️ Compact `store::os_io::ArtifactRef` dialect triple. */
export interface ArtifactDialect {
  artifactKind: string;
  standard: string;
  subset: string;
}

export interface ArtifactRef {
  artifactId: string;
  dialect: ArtifactDialect;
}

/** 🪆 `store::os_store::artifact_child::ArtifactChild<S>` handle — identity plus the composed child it addresses. */
export interface ArtifactChild {
  childId: string;
  target: ArtifactRef;
}

export type RemodelingAssetChild = ArtifactChild;
export type RemodelingMeshChild = ArtifactChild;

/** 🧱️ One durable reusable mesh definition. */
export interface RemodelingComponent { id: string; name: string; mesh: RemodelingMeshChild }
/** 📍️ One component occurrence in reconstruction coordinates. */
export interface RemodelingComponentInstance { id: string; componentId: string; translation: [Binary64, Binary64, Binary64]; rotationWxyz: [Binary64, Binary64, Binary64, Binary64]; scale: [Binary64, Binary64, Binary64] }
/** 🏘️ Reusable definitions and their named placements. */
export interface RemodelingComponentAssembly { schema: string; components: RemodelingComponent[]; instances: RemodelingComponentInstance[] }

export interface ImageAsset {
  mime: string;
  data: string;
  width: number;
  height: number;
}

export interface RemodelingDurableArtifact {
  kind: string;
  mime: string | null;
  width: number;
  height: number;
  chunks: ByteBuffer[];
}

export type RemodelingDurableArtifactStore = Record<string, RemodelingDurableArtifact>;

export interface VideoSource {
  name: string;
  container: string;
  codec: VideoCodec;
  durationMs: Binary64;
  frameCount: number;
  width: number;
  height: number;
}

export interface FrameRef {
  index: number;
  timestampMs: Binary64;
  assetId: string;
}

export interface MediaStream {
  id: string;
  name: string;
  kind: MediaKind;
  cameraId: string | null;
  syncOffsetMs: Binary64;
  fpsHint: Binary64;
  frames: FrameRef[];
  source: VideoSource | null;
}

export interface CameraCalibration {
  id: string;
  label: string;
  model: string;
  fx: Binary64;
  fy: Binary64;
  cx: Binary64;
  cy: Binary64;
  skew: Binary64;
  distortion: Vec5;
  rmsReprojectionPx: Binary32 | null;
  locked: boolean;
}

export interface RigExtrinsic {
  cameraId: string;
  rotationWxyz: Vec4;
  translationM: Vec3;
}

export interface CalibrationState {
  cameras: CameraCalibration[];
  rig: RigExtrinsic[];
}

export interface GcpObservation {
  streamId: string;
  frameIndex: number;
  pixel: Vec2;
}

export interface GroundControlPoint {
  id: string;
  name: string;
  worldPosition: [Binary64, Binary64, Binary64];
  observations: GcpObservation[];
}

export interface IngestParams {
  frameSampleStride: number;
  maxFrames: number;
  downscaleLongEdgePx: number;
  minSharpness: Binary32;
}

export interface FeatureParams {
  detector: FeatureDetector;
  targetCount: number;
  octaves: number;
  edgeThreshold: Binary32;
}

export interface MatchParams {
  matcher: MatcherKind;
  ratioTest: Binary32;
  crossCheck: boolean;
  sequentialWindow: number;
  maxPairsPerFrame: number;
  loopClosure: boolean;
}

export interface SfmParams {
  ransacIterations: number;
  ransacThresholdPx: Binary32;
  minTrackLength: number;
  baMaxIterations: number;
  robustLoss: RobustLossKind;
  huberDeltaPx: Binary32;
}

export interface DenseParams {
  resolution: DenseResolution;
  windowRadiusPx: number;
  minViewConsistency: number;
  confidenceThreshold: Binary32;
  maxPoints: number;
}

export interface MeshParams {
  tsdfVoxelSizeMm: Binary32;
  tsdfTruncationMm: Binary32;
  decimateTargetTriangles: number;
  smoothingIterations: number;
  textureEnabled: boolean;
  textureSize: number;
  guaranteeWatertight: boolean;
  holeFillMaxBoundaryVerts: number;
  selfIntersectionCheck: boolean;
}

export interface MotionParams {
  enabled: boolean;
  maxTracks: number;
  trackWindowPx: number;
  minTrackQuality: Binary32;
  minTrackLengthFrames: number;
}

export interface GeoParams {
  enabled: boolean;
  originLon: Binary64 | null;
  originLat: Binary64 | null;
  originAlt: Binary64 | null;
  gsdM: Binary32;
  dsmCellM: Binary32;
  dtmFilterRadiusM: Binary32;
  orthoMaxPx: number;
}

export interface ReconstructionParams {
  ingest: IngestParams;
  feature: FeatureParams;
  matching: MatchParams;
  sfm: SfmParams;
  dense: DenseParams;
  mesh: MeshParams;
  motion: MotionParams;
  geo: GeoParams;
}

export interface CameraCapture {
  streamId: string;
  frameIndex: number;
  assetId: string;
}

export interface CameraPosePreview {
  cameraId: string;
  rotationWxyz: Vec4;
  translation: Vec3;
  capture?: CameraCapture | null;
}

export interface WatertightReportSnapshot {
  vertexCount: number;
  triangleCount: number;
  boundaryEdgeCount: number;
  boundaryLoopCount: number;
  nonManifoldEdgeCount: number;
  nonManifoldVertexCount: number;
  connectedComponents: number;
  consistentlyOriented: boolean;
  eulerCharacteristic: bigint;
  genus: bigint | null;
  signedVolume: Binary64;
  selfIntersectionPairs: number | null;
  closedFallbackUsed: boolean;
  isClosed: boolean;
  isTwoManifold: boolean;
  isWatertight: boolean;
  filledAreaShare?: Binary32 | null;
}

export interface RemodelingMesh {
  mesh: RemodelingMeshChild;
  source: MeshSource;
  textureAssetId: string | null;
  watertight: WatertightReportSnapshot | null;
}

export type Float32Buffer = { readonly kind: "inline"; readonly values: readonly Binary32[] } | { readonly kind: "content"; readonly contentId: string; readonly chunkCount: bigint };
export type ByteBuffer = Uint8Array;
export interface SparseCloud {
  points: Float32Buffer;
  colors: ByteBuffer | null;
}

export interface DenseCloud {
  positions: Float32Buffer;
  colors: ByteBuffer | null;
  confidence: Float32Buffer | null;
  classification: ByteBuffer | null;
}

export interface CameraTrajectory {
  poses: CameraPosePreview[];
}

export interface MotionTrackSummary {
  id: string;
  length: number;
  class: TrackClass;
  meanSpeed: Binary32;
}

export interface GeoProducts {
  dsmAssetId: string | null;
  dtmAssetId: string | null;
  orthoAssetId: string | null;
}

export interface QcReportSnapshot {
  reprojectionRmsPx: Binary64;
  gcpCheckpointRmse: Binary64 | null;
  watertight: WatertightReportSnapshot | null;
  meanTrackLength: Binary32;
  registeredFrameRatio: Binary32;
  denseCoverageRatio: Binary32;
  warnings: string[];
}

export interface ReconstructionResults {
  sparse: SparseCloud | null;
  dense: DenseCloud | null;
  mesh: RemodelingMesh;
  trajectory: CameraTrajectory | null;
  tracks: MotionTrackSummary[];
  geo: GeoProducts | null;
  qc: QcReportSnapshot | null;
}

/** 🎯️ A camera pose given with the capture, camera-to-world, camera axes x right, y down, z forward. */
export interface CameraPose {
  position: [Binary64, Binary64, Binary64];
  rotationWxyz: [Binary64, Binary64, Binary64, Binary64] | null;
  positionFixed: boolean;
  rotationFixed: boolean;
  positionSigmaM: Binary64 | null;
  rotationSigmaDeg: Binary64 | null;
}

/** 🛰️ A WGS 84 position and camera heading read from the picture or video. */
export interface GeoFix {
  latitudeDeg: Binary64;
  longitudeDeg: Binary64;
  altitudeM: Binary64 | null;
  horizontalSigmaM: Binary64 | null;
  verticalSigmaM: Binary64 | null;
  yawDeg: Binary64 | null;
  pitchDeg: Binary64 | null;
  rollDeg: Binary64 | null;
}

/** 🥽️ Depth along the optical axis as a 16-bit gray PNG asset: metres = value × metresPerUnit, 0 = unknown. */
export interface DepthReference {
  assetId: string;
  width: number;
  height: number;
  metresPerUnit: Binary64;
  confidenceAssetId: string | null;
}

/** 🎭️ An 8-bit gray PNG asset over the field of view of the picture: 0 = ignore. */
export interface MaskReference {
  assetId: string;
  width: number;
  height: number;
}

/** 🗂️ Everything a capture states about the frame that shows `assetId`. */
export interface FramePrior {
  assetId: string;
  fileName: string;
  capturedAtMs: Binary64 | null;
  pose: CameraPose | null;
  geo: GeoFix | null;
  depth: DepthReference | null;
  mask: MaskReference | null;
}

/** 📍️ Maps a reconstruction point p to scale * R * p + translation in metres. */
export interface Placement {
  scale: Binary64;
  rotationWxyz: [Binary64, Binary64, Binary64, Binary64];
  translation: [Binary64, Binary64, Binary64];
}

/** 📦️ An oriented box in reconstruction coordinates, before the placement: changing the placement leaves these values unchanged,
 *  so the box moves with the model; a world corner is scale * R_p * (center + R_r * (±hx, ±hy, ±hz)) + translation. */
export interface RegionBox {
  center: [Binary64, Binary64, Binary64];
  rotationWxyz: [Binary64, Binary64, Binary64, Binary64];
  halfExtents: [Binary64, Binary64, Binary64];
}

export interface ThumbnailBlob {
  contentId: string;
  mime: "image/png" | "image/jpeg";
  width: number;
  height: number;
  byteLength: number;
  leafCount: number;
}

export type ThumbnailBinding = {
  sourceContentId: string;
  recipe: string;
} & ({ blob: ThumbnailBlob; failure: null } | { blob: null; failure: string });

export interface RemodelingSnapshot {
  schema: string;
  id: string;
  streams: MediaStream[];
  assets: Record<string, RemodelingAssetChild>;
  durableArtifacts: RemodelingDurableArtifactStore;
  calibration: CalibrationState;
  params: ReconstructionParams;
  gcps: GroundControlPoint[];
  results: ReconstructionResults;
  framePriors: FramePrior[];
  placement: Placement;
  region: RegionBox | null;
  thumbnailBindings: Record<string, ThumbnailBinding>;
  componentAssembly: RemodelingComponentAssembly | null;
}
//#endregion 🔖️Domain

//#region 🔖️Spec
export type ValueSpec =
  | { k: "bytes" }
  | { k: "floatBuffer" }
  | { k: "u64" }
  | { k: "text" }
  | { k: "bool" }
  | { k: "uint" }
  | { k: "int" }
  | { k: "f64" }
  | { k: "f32" }
  | { k: "enum"; of: readonly string[] }
  | { k: "tuple"; len: number; w: 32 | 64 }
  | { k: "list"; of: ValueSpec }
  | { k: "map"; of: ValueSpec }
  | { k: "rec"; of: () => RecordSpec }
  | { k: "opt"; of: ValueSpec }
  | { k: "tagged"; tag: string; variants: readonly TaggedVariant[] };

/** 🏷️ One variant of an internally tagged union: the wire object is `{ [tag]: name, ...fields }`. */
export interface TaggedVariant {
  name: string;
  spec: () => RecordSpec;
}

export interface FieldSpec {
  /** 🐍 Rust `snake_case` name — the single source both wire renames derive from. */
  name: string;
  spec: ValueSpec;
  dflt: () => unknown;
  /** 🔣 `#[serde(default)]` on this field alone (the container itself is not `default`). */
  jsonOptional?: boolean;
  /** 🫥 `#[serde(skip_serializing_if = "Option::is_none")]` — the key is absent while the value is `null`. */
  omittedWhenNone?: boolean;
  /** 🕳️ `#[value(skip_serializing_if)]` for a default value — the key is absent while the value equals the default. */
  omittedWhenDefault?: boolean;
  /** 🗣️ DSL key when the record's own `DslField` impl does not use the kebab rename. */
  dslKey?: string;
}

export interface RecordSpec {
  title: string;
  /** 🔣 `#[serde(rename_all = "camelCase", default)]` — every key may be absent. */
  serdeDefault: boolean;
  fields: FieldSpec[];
}

/** 🐫 serde `rename_all = "camelCase"` over a Rust `snake_case` identifier. */
export const camelOf = (snake: string): string => snake.split("_").map((part, index) => (index === 0 ? part : part.charAt(0).toUpperCase() + part.slice(1))).join("");

/** 🍢 `dsl` `kebab-case` rename over a Rust `snake_case` identifier. */
export const kebabOf = (snake: string): string => snake.replace(/_/g, "-");

const f = (name: string, spec: ValueSpec, dflt: () => unknown, extra: Partial<FieldSpec> = {}): FieldSpec => ({ name, spec, dflt: () => canonicalDefault(dflt(), spec), ...extra });
const text = { k: "text" } as const;
const bool = { k: "bool" } as const;
const uint = { k: "uint" } as const;
const int = { k: "int" } as const;
const f64 = { k: "f64" } as const;
const f32 = { k: "f32" } as const;
const opt = (of: ValueSpec): ValueSpec => ({ k: "opt", of });
const list = (of: ValueSpec): ValueSpec => ({ k: "list", of });
const map = (of: ValueSpec): ValueSpec => ({ k: "map", of });
const rec = (of: () => RecordSpec): ValueSpec => ({ k: "rec", of });
const tuple = (len: number, w: 32 | 64 = 64): ValueSpec => ({ k: "tuple", len, w });
const zeros = (len: number): number[] => Array.from({ length: len }, () => 0);
const identityQuat = (): number[] => [1, 0, 0, 0];

export const ARTIFACT_DIALECT_SPEC: RecordSpec = {
  title: "ArtifactDialect",
  serdeDefault: false,
  fields: [f("artifact_kind", text, () => ""), f("standard", text, () => ""), f("subset", text, () => "")],
};

export const ARTIFACT_REF_SPEC: RecordSpec = {
  title: "ArtifactRef",
  serdeDefault: false,
  fields: [f("artifact_id", text, () => ""), f("dialect", rec(() => ARTIFACT_DIALECT_SPEC), () => defaultsOf(ARTIFACT_DIALECT_SPEC))],
};

export const ARTIFACT_CHILD_SPEC: RecordSpec = {
  title: "ArtifactChild",
  serdeDefault: false,
  fields: [f("child_id", text, () => "", { dslKey: "child_id" }), f("target", rec(() => ARTIFACT_REF_SPEC), () => defaultsOf(ARTIFACT_REF_SPEC), { dslKey: "target" })],
};

export const REMODELING_COMPONENT_SPEC: RecordSpec = { title: "RemodelingComponent", serdeDefault: false, fields: [f("id", text, () => ""), f("name", text, () => ""), f("mesh", rec(() => ARTIFACT_CHILD_SPEC), () => emptyRemodelingMeshHandle())] };
export const REMODELING_COMPONENT_INSTANCE_SPEC: RecordSpec = { title: "RemodelingComponentInstance", serdeDefault: false, fields: [f("id", text, () => ""), f("component_id", text, () => ""), f("translation", tuple(3), () => zeros(3)), f("rotation_wxyz", tuple(4), identityQuat), f("scale", tuple(3), () => [1, 1, 1])] };
export const REMODELING_COMPONENT_ASSEMBLY_SPEC: RecordSpec = { title: "RemodelingComponentAssembly", serdeDefault: false, fields: [f("schema", text, () => "remodeling.reusable-assembly.v1"), f("components", list(rec(() => REMODELING_COMPONENT_SPEC)), () => []), f("instances", list(rec(() => REMODELING_COMPONENT_INSTANCE_SPEC)), () => [])] };

export const IMAGE_ASSET_SPEC: RecordSpec = {
  title: "ImageAsset",
  serdeDefault: false,
  fields: [f("mime", text, () => ""), f("data", text, () => ""), f("width", uint, () => 0), f("height", uint, () => 0)],
};

export const DURABLE_ARTIFACT_SPEC: RecordSpec = {
  title: "RemodelingDurableArtifact",
  serdeDefault: true,
  fields: [f("kind", text, () => ""), f("mime", opt(text), () => null), f("width", uint, () => 0), f("height", uint, () => 0), f("chunks", list({k:"bytes"}), () => [])],
};

export const THUMBNAIL_BLOB_SPEC: RecordSpec = {
  title: "ThumbnailBlob",
  serdeDefault: false,
  fields: [
    f("content_id", text, () => ""), f("mime", text, () => ""),
    f("width", uint, () => 0), f("height", uint, () => 0),
    f("byte_length", uint, () => 0), f("leaf_count", uint, () => 0),
  ],
};

export const THUMBNAIL_BINDING_SPEC: RecordSpec = {
  title: "ThumbnailBinding",
  serdeDefault: false,
  fields: [
    f("source_content_id", text, () => ""), f("recipe", text, () => ""),
    f("blob", opt(rec(() => THUMBNAIL_BLOB_SPEC)), () => null), f("failure", opt(text), () => null),
  ],
};

export const VIDEO_SOURCE_SPEC: RecordSpec = {
  title: "VideoSource",
  serdeDefault: true,
  fields: [
    f("name", text, () => ""),
    f("container", text, () => ""),
    f("codec", { k: "enum", of: VIDEO_CODECS }, () => "unknown"),
    f("duration_ms", f64, () => 0),
    f("frame_count", uint, () => 0),
    f("width", uint, () => 0),
    f("height", uint, () => 0),
  ],
};

export const FRAME_REF_SPEC: RecordSpec = {
  title: "FrameRef",
  serdeDefault: false,
  fields: [f("index", uint, () => 0), f("timestamp_ms", f64, () => 0), f("asset_id", text, () => "")],
};

export const MEDIA_STREAM_SPEC: RecordSpec = {
  title: "MediaStream",
  serdeDefault: true,
  fields: [
    f("id", text, () => ""),
    f("name", text, () => ""),
    f("kind", { k: "enum", of: MEDIA_KINDS }, () => "image-sequence"),
    f("camera_id", opt(text), () => null),
    f("sync_offset_ms", f64, () => 0),
    f("fps_hint", f64, () => 0),
    f("frames", list(rec(() => FRAME_REF_SPEC)), () => []),
    f("source", opt(rec(() => VIDEO_SOURCE_SPEC)), () => null),
  ],
};

export const CAMERA_CALIBRATION_SPEC: RecordSpec = {
  title: "CameraCalibration",
  serdeDefault: true,
  fields: [
    f("id", text, () => ""),
    f("label", text, () => ""),
    f("model", text, () => ""),
    f("fx", f64, () => 0),
    f("fy", f64, () => 0),
    f("cx", f64, () => 0),
    f("cy", f64, () => 0),
    f("skew", f64, () => 0),
    f("distortion", tuple(5, 32), () => zeros(5)),
    f("rms_reprojection_px", opt(f32), () => null),
    f("locked", bool, () => false),
  ],
};

export const RIG_EXTRINSIC_SPEC: RecordSpec = {
  title: "RigExtrinsic",
  serdeDefault: true,
  fields: [f("camera_id", text, () => ""), f("rotation_wxyz", tuple(4, 32), identityQuat), f("translation_m", tuple(3, 32), () => zeros(3))],
};

export const CALIBRATION_STATE_SPEC: RecordSpec = {
  title: "CalibrationState",
  serdeDefault: true,
  fields: [f("cameras", list(rec(() => CAMERA_CALIBRATION_SPEC)), () => []), f("rig", list(rec(() => RIG_EXTRINSIC_SPEC)), () => [])],
};

export const GCP_OBSERVATION_SPEC: RecordSpec = {
  title: "GcpObservation",
  serdeDefault: false,
  fields: [f("stream_id", text, () => ""), f("frame_index", uint, () => 0), f("pixel", tuple(2, 32), () => zeros(2))],
};

export const GROUND_CONTROL_POINT_SPEC: RecordSpec = {
  title: "GroundControlPoint",
  serdeDefault: true,
  fields: [f("id", text, () => ""), f("name", text, () => ""), f("world_position", tuple(3), () => zeros(3)), f("observations", list(rec(() => GCP_OBSERVATION_SPEC)), () => [])],
};

export const INGEST_PARAMS_SPEC: RecordSpec = {
  title: "IngestParams",
  serdeDefault: true,
  fields: [f("frame_sample_stride", uint, () => 5), f("max_frames", uint, () => 200), f("downscale_long_edge_px", uint, () => 1600), f("min_sharpness", f32, () => Math.fround(0.3))],
};

export const FEATURE_PARAMS_SPEC: RecordSpec = {
  title: "FeatureParams",
  serdeDefault: true,
  fields: [f("detector", { k: "enum", of: FEATURE_DETECTORS }, () => "orb"), f("target_count", uint, () => 4000), f("octaves", uint, () => 4), f("edge_threshold", f32, () => 10)],
};

export const MATCH_PARAMS_SPEC: RecordSpec = {
  title: "MatchParams",
  serdeDefault: true,
  fields: [
    f("matcher", { k: "enum", of: MATCHER_KINDS }, () => "brute-force"),
    f("ratio_test", f32, () => Math.fround(0.8)),
    f("cross_check", bool, () => true),
    f("sequential_window", uint, () => 8),
    f("max_pairs_per_frame", uint, () => 16),
    f("loop_closure", bool, () => true),
  ],
};

export const SFM_PARAMS_SPEC: RecordSpec = {
  title: "SfmParams",
  serdeDefault: true,
  fields: [
    f("ransac_iterations", uint, () => 1000),
    f("ransac_threshold_px", f32, () => 2),
    f("min_track_length", uint, () => 3),
    f("ba_max_iterations", uint, () => 50),
    f("robust_loss", { k: "enum", of: ROBUST_LOSS_KINDS }, () => "huber"),
    f("huber_delta_px", f32, () => 1.5),
  ],
};

export const DENSE_PARAMS_SPEC: RecordSpec = {
  title: "DenseParams",
  serdeDefault: true,
  fields: [
    f("resolution", { k: "enum", of: DENSE_RESOLUTIONS }, () => "medium"),
    f("window_radius_px", uint, () => 3),
    f("min_view_consistency", uint, () => 3),
    f("confidence_threshold", f32, () => 0.5),
    f("max_points", uint, () => 100000),
  ],
};

export const MESH_PARAMS_SPEC: RecordSpec = {
  title: "MeshParams",
  serdeDefault: true,
  fields: [
    f("tsdf_voxel_size_mm", f32, () => 5),
    f("tsdf_truncation_mm", f32, () => 20),
    f("decimate_target_triangles", uint, () => 200000),
    f("smoothing_iterations", uint, () => 2),
    f("texture_enabled", bool, () => true),
    f("texture_size", uint, () => 2048),
    f("guarantee_watertight", bool, () => true),
    f("hole_fill_max_boundary_verts", uint, () => 512),
    f("self_intersection_check", bool, () => false),
  ],
};

export const MOTION_PARAMS_SPEC: RecordSpec = {
  title: "MotionParams",
  serdeDefault: true,
  fields: [f("enabled", bool, () => false), f("max_tracks", uint, () => 64), f("track_window_px", uint, () => 21), f("min_track_quality", f32, () => Math.fround(0.3)), f("min_track_length_frames", uint, () => 5)],
};

export const GEO_PARAMS_SPEC: RecordSpec = {
  title: "GeoParams",
  serdeDefault: true,
  fields: [
    f("enabled", bool, () => false),
    f("origin_lon", opt(f64), () => null),
    f("origin_lat", opt(f64), () => null),
    f("origin_alt", opt(f64), () => null),
    f("gsd_m", f32, () => Math.fround(0.05)),
    f("dsm_cell_m", f32, () => Math.fround(0.1)),
    f("dtm_filter_radius_m", f32, () => 2),
    f("ortho_max_px", uint, () => 4096),
  ],
};

export const RECONSTRUCTION_PARAMS_SPEC: RecordSpec = {
  title: "ReconstructionParams",
  serdeDefault: true,
  fields: [
    f("ingest", rec(() => INGEST_PARAMS_SPEC), () => defaultsOf(INGEST_PARAMS_SPEC)),
    f("feature", rec(() => FEATURE_PARAMS_SPEC), () => defaultsOf(FEATURE_PARAMS_SPEC)),
    f("matching", rec(() => MATCH_PARAMS_SPEC), () => defaultsOf(MATCH_PARAMS_SPEC)),
    f("sfm", rec(() => SFM_PARAMS_SPEC), () => defaultsOf(SFM_PARAMS_SPEC)),
    f("dense", rec(() => DENSE_PARAMS_SPEC), () => defaultsOf(DENSE_PARAMS_SPEC)),
    f("mesh", rec(() => MESH_PARAMS_SPEC), () => defaultsOf(MESH_PARAMS_SPEC)),
    f("motion", rec(() => MOTION_PARAMS_SPEC), () => defaultsOf(MOTION_PARAMS_SPEC)),
    f("geo", rec(() => GEO_PARAMS_SPEC), () => defaultsOf(GEO_PARAMS_SPEC)),
  ],
};

export const CAMERA_CAPTURE_SPEC: RecordSpec = {
  title: "CameraCapture",
  serdeDefault: false,
  fields: [f("stream_id", text, () => ""), f("frame_index", uint, () => 0), f("asset_id", text, () => "")],
};

export const CAMERA_POSE_PREVIEW_SPEC: RecordSpec = {
  title: "CameraPosePreview",
  serdeDefault: false,
  fields: [f("camera_id", text, () => ""), f("rotation_wxyz", tuple(4, 32), identityQuat), f("translation", tuple(3, 32), () => zeros(3)), f("capture", opt(rec(() => CAMERA_CAPTURE_SPEC)), () => null, { jsonOptional: true, omittedWhenNone: true })],
};

export const WATERTIGHT_REPORT_SPEC: RecordSpec = {
  title: "WatertightReportSnapshot",
  serdeDefault: true,
  fields: [
    f("vertex_count", uint, () => 0),
    f("triangle_count", uint, () => 0),
    f("boundary_edge_count", uint, () => 0),
    f("boundary_loop_count", uint, () => 0),
    f("non_manifold_edge_count", uint, () => 0),
    f("non_manifold_vertex_count", uint, () => 0),
    f("connected_components", uint, () => 0),
    f("consistently_oriented", bool, () => false),
    f("euler_characteristic", int, () => 0),
    f("genus", opt(int), () => null),
    f("signed_volume", f64, () => 0),
    f("self_intersection_pairs", opt(uint), () => null),
    f("closed_fallback_used", bool, () => false),
    f("is_closed", bool, () => false),
    f("is_two_manifold", bool, () => false),
    f("is_watertight", bool, () => false),
    f("filled_area_share", opt(f32), () => null, { omittedWhenNone: true }),
  ],
};

/** 🧊️ `empty_remodeling_mesh_handle()` — the stable payload-free child handle. */
export const emptyRemodelingMeshHandle = (): RemodelingMeshChild => remodelingMeshHandle("remodeling-mesh-constant-empty", "remodeling-mesh-constant:empty");

/** 📦️ `placeholder_remodeling_mesh_handle()` — the stable bounded placeholder child handle. */
export const placeholderRemodelingMeshHandle = (): RemodelingMeshChild => remodelingMeshHandle("remodeling-mesh-constant-box", "remodeling-mesh-constant:box");

/** 🧵 `mesh_child_handle` — every mesh child addresses the `s.stdio.semio@v1/mesh` dialect. */
export const remodelingMeshHandle = (childId: string, artifactId: string): RemodelingMeshChild => ({
  childId,
  target: { artifactId, dialect: { artifactKind: "s.stdio.semio", standard: "v1", subset: "mesh" } },
});

export const REMODELING_MESH_SPEC: RecordSpec = {
  title: "RemodelingMesh",
  serdeDefault: true,
  fields: [
    f("mesh", rec(() => ARTIFACT_CHILD_SPEC), emptyRemodelingMeshHandle),
    f("source", { k: "enum", of: MESH_SOURCES }, () => "placeholder"),
    f("texture_asset_id", opt(text), () => null),
    f("watertight", opt(rec(() => WATERTIGHT_REPORT_SPEC)), () => null),
  ],
};

export const SPARSE_CLOUD_SPEC: RecordSpec = {
  title: "SparseCloud",
  serdeDefault: true,
  fields: [f("points", {k:"floatBuffer"}, () => ({kind:"inline",values:[]})), f("colors", opt({k:"bytes"}), () => null)],
};

export const DENSE_CLOUD_SPEC: RecordSpec = {
  title: "DenseCloud",
  serdeDefault: true,
  fields: [f("positions", {k:"floatBuffer"}, () => ({kind:"inline",values:[]})), f("colors", opt({k:"bytes"}), () => null), f("confidence", opt({k:"floatBuffer"}), () => null), f("classification", opt({k:"bytes"}), () => null)],
};

export const CAMERA_TRAJECTORY_SPEC: RecordSpec = {
  title: "CameraTrajectory",
  serdeDefault: true,
  fields: [f("poses", list(rec(() => CAMERA_POSE_PREVIEW_SPEC)), () => [])],
};

export const MOTION_TRACK_SUMMARY_SPEC: RecordSpec = {
  title: "MotionTrackSummary",
  serdeDefault: true,
  fields: [f("id", text, () => ""), f("length", uint, () => 0), f("class", { k: "enum", of: TRACK_CLASSES }, () => "static"), f("mean_speed", f32, () => 0)],
};

export const GEO_PRODUCTS_SPEC: RecordSpec = {
  title: "GeoProducts",
  serdeDefault: true,
  fields: [f("dsm_asset_id", opt(text), () => null), f("dtm_asset_id", opt(text), () => null), f("ortho_asset_id", opt(text), () => null)],
};

export const QC_REPORT_SPEC: RecordSpec = {
  title: "QcReportSnapshot",
  serdeDefault: true,
  fields: [
    f("reprojection_rms_px", f64, () => 0),
    f("gcp_checkpoint_rmse", opt(f64), () => null),
    f("watertight", opt(rec(() => WATERTIGHT_REPORT_SPEC)), () => null),
    f("mean_track_length", f32, () => 0),
    f("registered_frame_ratio", f32, () => 0),
    f("dense_coverage_ratio", f32, () => 0),
    f("warnings", list(text), () => []),
  ],
};

export const RECONSTRUCTION_RESULTS_SPEC: RecordSpec = {
  title: "ReconstructionResults",
  serdeDefault: true,
  fields: [
    f("sparse", opt(rec(() => SPARSE_CLOUD_SPEC)), () => null),
    f("dense", opt(rec(() => DENSE_CLOUD_SPEC)), () => null),
    f("mesh", rec(() => REMODELING_MESH_SPEC), () => defaultsOf(REMODELING_MESH_SPEC)),
    f("trajectory", opt(rec(() => CAMERA_TRAJECTORY_SPEC)), () => null),
    f("tracks", list(rec(() => MOTION_TRACK_SUMMARY_SPEC)), () => []),
    f("geo", opt(rec(() => GEO_PRODUCTS_SPEC)), () => null),
    f("qc", opt(rec(() => QC_REPORT_SPEC)), () => null),
  ],
};

export const CAMERA_POSE_SPEC: RecordSpec = {
  title: "CameraPose",
  serdeDefault: true,
  fields: [f("position", tuple(3), () => zeros(3)), f("rotation_wxyz", opt(tuple(4)), () => null), f("position_fixed", bool, () => false), f("rotation_fixed", bool, () => false), f("position_sigma_m", opt(f64), () => null), f("rotation_sigma_deg", opt(f64), () => null)],
};

export const GEO_FIX_SPEC: RecordSpec = {
  title: "GeoFix",
  serdeDefault: true,
  fields: [f("latitude_deg", f64, () => 0), f("longitude_deg", f64, () => 0), f("altitude_m", opt(f64), () => null), f("horizontal_sigma_m", opt(f64), () => null), f("vertical_sigma_m", opt(f64), () => null), f("yaw_deg", opt(f64), () => null), f("pitch_deg", opt(f64), () => null), f("roll_deg", opt(f64), () => null)],
};

export const DEPTH_REFERENCE_SPEC: RecordSpec = {
  title: "DepthReference",
  serdeDefault: true,
  fields: [f("asset_id", text, () => ""), f("width", uint, () => 0), f("height", uint, () => 0), f("metres_per_unit", f64, () => 0), f("confidence_asset_id", opt(text), () => null)],
};

export const MASK_REFERENCE_SPEC: RecordSpec = {
  title: "MaskReference",
  serdeDefault: true,
  fields: [f("asset_id", text, () => ""), f("width", uint, () => 0), f("height", uint, () => 0)],
};

export const FRAME_PRIOR_SPEC: RecordSpec = {
  title: "FramePrior",
  serdeDefault: true,
  fields: [
    f("asset_id", text, () => ""),
    f("file_name", text, () => ""),
    f("captured_at_ms", opt(f64), () => null),
    f("pose", opt(rec(() => CAMERA_POSE_SPEC)), () => null),
    f("geo", opt(rec(() => GEO_FIX_SPEC)), () => null),
    f("depth", opt(rec(() => DEPTH_REFERENCE_SPEC)), () => null),
    f("mask", opt(rec(() => MASK_REFERENCE_SPEC)), () => null),
  ],
};

export const PLACEMENT_SPEC: RecordSpec = {
  title: "Placement",
  serdeDefault: true,
  fields: [f("scale", f64, () => 1), f("rotation_wxyz", tuple(4), identityQuat), f("translation", tuple(3), () => zeros(3))],
};

export const REGION_BOX_SPEC: RecordSpec = {
  title: "RegionBox",
  serdeDefault: true,
  fields: [f("center", tuple(3), () => zeros(3)), f("rotation_wxyz", tuple(4), () => zeros(4)), f("half_extents", tuple(3), () => zeros(3))],
};

export const REMODELING_DOCUMENT_SCHEMA = "remodeling.scene";

export const REMODELING_SNAPSHOT_SPEC: RecordSpec = {
  title: "RemodelingSnapshot",
  serdeDefault: false,
  fields: [
    f("schema", text, () => REMODELING_DOCUMENT_SCHEMA),
    f("id", text, () => "remodeling"),
    f("streams", list(rec(() => MEDIA_STREAM_SPEC)), () => [], { jsonOptional: true }),
    f("assets", map(rec(() => ARTIFACT_CHILD_SPEC)), () => ({}), { jsonOptional: true }),
    f("durable_artifacts", map(rec(() => DURABLE_ARTIFACT_SPEC)), () => ({}), { jsonOptional: true }),
    f("calibration", rec(() => CALIBRATION_STATE_SPEC), () => defaultsOf(CALIBRATION_STATE_SPEC), { jsonOptional: true }),
    f("params", rec(() => RECONSTRUCTION_PARAMS_SPEC), () => defaultsOf(RECONSTRUCTION_PARAMS_SPEC), { jsonOptional: true }),
    f("gcps", list(rec(() => GROUND_CONTROL_POINT_SPEC)), () => [], { jsonOptional: true }),
    f("results", rec(() => RECONSTRUCTION_RESULTS_SPEC), () => defaultsOf(RECONSTRUCTION_RESULTS_SPEC), { jsonOptional: true }),
    f("frame_priors", list(rec(() => FRAME_PRIOR_SPEC)), () => [], { jsonOptional: true, omittedWhenDefault: true }),
    f("placement", rec(() => PLACEMENT_SPEC), () => defaultsOf(PLACEMENT_SPEC), { jsonOptional: true, omittedWhenDefault: true }),
    f("region", opt(rec(() => REGION_BOX_SPEC)), () => null, { jsonOptional: true, omittedWhenDefault: true }),
    f("thumbnail_bindings", map(rec(() => THUMBNAIL_BINDING_SPEC)), () => ({}), { jsonOptional: true, omittedWhenDefault: true }),
    f("component_assembly", opt(rec(() => REMODELING_COMPONENT_ASSEMBLY_SPEC)), () => null, { jsonOptional: true, omittedWhenNone: true }),
  ],
};
//#endregion 🔖️Spec

//#region 🔖️Defaults
/** 🧱 `Default::default()` for one record, keyed the way its JSON is keyed. */
export function defaultsOf(spec: RecordSpec): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const field of spec.fields) out[camelOf(field.name)] = field.dflt();
  return out;
}

/** 📸️ `RemodelingSnapshot::default()`. */
export const defaultRemodelingSnapshot = (): RemodelingSnapshot => defaultsOf(REMODELING_SNAPSHOT_SPEC) as unknown as RemodelingSnapshot;

/** 🎬️ `default_remodeling_scene()` — the default snapshot with its placeholder mesh handle. */
export function defaultRemodelingScene(): RemodelingSnapshot {
  const scene = defaultRemodelingSnapshot();
  scene.results.mesh = { mesh: placeholderRemodelingMeshHandle(), source: "placeholder", textureAssetId: null, watertight: null };
  return scene;
}
//#endregion 🔖️Defaults

//#region 🔖️Codec
/** 🚫 A codec refusal carrying the JSON pointer of the value that caused it. */
export class RemodelingCodecError extends Error {
  readonly path: string;
  constructor(
    path: string,
    message: string,
  ) {
    super(`${path || "$"}: ${message}`);
    this.path = path;
    this.name = "RemodelingCodecError";
  }
}

const fail = (path: string, message: string): never => {
  throw new RemodelingCodecError(path, message);
};

const isPlainObject = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);

const finiteNumber = (value: unknown, path: string): number => (typeof value === "number" && Number.isFinite(value) ? value : (fail(path, `expected a finite number, got ${JSON.stringify(value)}`) as never));

const wholeNumber = (value: unknown, path: string, signed: boolean): number => {
  const number = finiteNumber(value, path);
  if (!Number.isSafeInteger(number) || (!signed && number > 4294967295)) fail(path, "integer width exceeded");
  if (!Number.isInteger(number)) fail(path, `expected an integer, got ${number}`);
  if (!signed && number < 0) fail(path, `expected an unsigned integer, got ${number}`);
  return number;
};

function canonicalDefault(value:unknown,spec:ValueSpec):unknown {
 if(value===null)return null;
 if(spec.k==="f64")return binary64(value as number);
 if(spec.k==="f32")return binary32(value as number);
 if(spec.k==="int"||spec.k==="u64")return BigInt(value as number);
 if(spec.k==="tuple")return(value as number[]).map(v=>spec.w===32?binary32(v):binary64(v));
 return value;
}
//#endregion 🔖️Codec

/** 🛂️ Validate only the complete canonical typed snapshot. */
/** 📖️ Decodes the canonical assembly value; durable references need owner validation. */
export function parseRemodelingComponentAssembly(value: unknown, at = "$"): RemodelingComponentAssembly {
  return decodeRecord(value, REMODELING_COMPONENT_ASSEMBLY_SPEC, at) as unknown as RemodelingComponentAssembly;
}

export function parseRemodelingSnapshot(value: unknown, at = "$"): RemodelingSnapshot {
  const snapshot = decodeRecord(value, REMODELING_SNAPSHOT_SPEC, at) as unknown as RemodelingSnapshot;
  validateThumbnailBindings(snapshot.thumbnailBindings, `${at}.thumbnailBindings`);
  return snapshot;
}

/** 🖼️ Checks a decoded thumbnail map's identities and encoded size bounds. */
export function validateThumbnailBindings(bindings: RemodelingSnapshot["thumbnailBindings"], at = "$.thumbnailBindings"): void {
  const identifier = (word: string, maximum: number) => word.length > 0 && word.length <= maximum && !/[^A-Za-z0-9._:-]/u.test(word);
  for (const [key, { sourceContentId, recipe, blob, failure }] of Object.entries(bindings)) {
    const path = `${at}.${key}`;
    if (!identifier(sourceContentId, 160) || !identifier(recipe, 80) || key !== `${sourceContentId.length}:${sourceContentId}${recipe}`) {
      fail(path, "invalid source and recipe key");
    }
    if (blob === null ? failure === null || !identifier(failure, 80) : failure !== null) {
      fail(path, "expected exactly one thumbnail result");
    }
    if (blob !== null && (
      !identifier(blob.contentId, 160) || (blob.mime !== "image/png" && blob.mime !== "image/jpeg") ||
      blob.width < 1 || blob.width > 256 || blob.height < 1 || blob.height > 256 ||
      blob.leafCount < 1 || blob.leafCount > 16 || blob.byteLength < blob.leafCount || blob.byteLength > blob.leafCount * 4096
    )) fail(path, "invalid thumbnail content descriptor");
  }
}

/** 🛂️ Canonical owned value admission without physical coercion. */
function exactFloat(value:unknown,width:32|64,path:string):Binary32|Binary64 {
  if(!isPlainObject(value)||Object.keys(value).length!==1||!Object.hasOwn(value,"bits"))return fail(path,"expected one exact IEEE word");
  try{return width===32?parseBinary32(value):parseBinary64(value)}catch{return fail(path,"expected a canonical IEEE word")}
}
function exactInteger(value:unknown,signed:boolean,path:string):bigint {
 let word:bigint;
 if(typeof value==="bigint")word=value;else return fail(path,"expected owned bigint");
 return word>=(signed?-9223372036854775808n:0n)&&word<=(signed?9223372036854775807n:18446744073709551615n)?word:fail(path,"integer width exceeded");
}
export function decodeValue(value:unknown,spec:ValueSpec,path:string):unknown {
 switch(spec.k){
 case "text":return typeof value==="string"?value:fail(path,"expected TEXT");
 case "bool":return typeof value==="boolean"?value:fail(path,"expected Boolean");
 case "uint":return wholeNumber(value,path,false);
 case "int":return exactInteger(value,true,path);
 case "u64":return exactInteger(value,false,path);
 case "f64":return exactFloat(value,64,path);
 case "f32":return exactFloat(value,32,path);
 case "bytes":return value instanceof Uint8Array?value.slice():fail(path,"expected owned literal octets");
 case "floatBuffer":{if(!isPlainObject(value))return fail(path,"expected a float buffer");if(value.kind==="inline"){if(Object.keys(value).length!==2||!Array.isArray(value.values))return fail(path,"expected inline values");return{kind:"inline",values:value.values.map((v,i)=>exactFloat(v,32,path+".values["+i+"]"))}}if(value.kind==="content"){if(Object.keys(value).length!==3||typeof value.contentId!=="string")return fail(path,"expected content reference");return{kind:"content",contentId:value.contentId,chunkCount:exactInteger(value.chunkCount,false,path+".chunkCount")}}return fail(path,"unknown buffer variant")}
 case "enum":return typeof value==="string"&&spec.of.includes(value)?value:fail(path,"unknown enum");
 case "tuple":{if(!Array.isArray(value)||value.length!==spec.len)return fail(path,"tuple width mismatch");return value.map((v,i)=>exactFloat(v,spec.w,path+"["+i+"]"))}
 case "list":{if(!Array.isArray(value))return fail(path,"expected a list");return value.map((v,i)=>decodeValue(v,spec.of,path+"["+i+"]"))}
 case "map":{if(!isPlainObject(value))return fail(path,"expected a map");const out:Record<string,unknown>={};for(const key of Object.keys(value).sort())Object.defineProperty(out,key,{value:decodeValue(value[key],spec.of,path+"."+key),enumerable:true,writable:true,configurable:true});return out}
 case "rec":return decodeRecord(value,spec.of(),path);
 case "opt":return value===null?null:decodeValue(value,spec.of,path);
 case "tagged":{if(!isPlainObject(value))return fail(path,"expected a tagged object");const variant=spec.variants.find(candidate=>candidate.name===value[spec.tag]);if(variant===undefined)return fail(path+"."+spec.tag,"unknown variant");const fields={...value};delete fields[spec.tag];return{[spec.tag]:variant.name,...decodeRecord(fields,variant.spec(),path)}}
 }
}
export function decodeRecord(value: unknown, spec: RecordSpec, path: string): Record<string, unknown> {
  if (!isPlainObject(value)) fail(path, `expected a ${spec.title} object, got ${JSON.stringify(value)}`);
  const source = value as Record<string,unknown>;
  const known = new Set(spec.fields.map((field) => camelOf(field.name)));
  for (const key of Object.keys(source)) if (!known.has(key)) fail(`${path}.${key}`, `unknown key for ${spec.title} (known: ${[...known].join(", ")})`);
  const out: Record<string, unknown> = {};
  for (const field of spec.fields) {
    const key = camelOf(field.name);
    if (!(key in source) && !field.omittedWhenNone && !field.omittedWhenDefault) {
      fail(`${path}.${key}`, `missing required key for ${spec.title}`);
    }
    out[key] = key in source ? decodeValue(source[key], field.spec, `${path}.${key}`) : field.omittedWhenDefault ? field.dflt() : null;
  }
  return out;
}
