//! 📊️ Reconstruction results of the remodeling snapshot: the watertight report, the mesh record, the sparse and dense clouds, the trajectory, the motion tracks, the geo products and the quality report. See [`super`].

use super::asset_handles_and_durable_content::RemodelingMeshChild;
use super::buffers::{ByteBuffer, Float32Buffer};
use super::mesh_handles::empty_remodeling_mesh_handle;
use super::reconstruction_params::{CameraPosePreview, MeshSource};
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Domain
/// ✅️ A plain-JSON mirror of `remodeling_mesh::WatertightReport`'s summary fields (all scalars — the
/// report itself carries no array data, so this is a snapshot only in the sense of avoiding a hard
/// dependency on `remodeling_mesh`, not in the sense of trimming size).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct WatertightReportSnapshot {
    pub vertex_count: u32,
    pub triangle_count: u32,
    pub boundary_edge_count: u32,
    pub boundary_loop_count: u32,
    pub non_manifold_edge_count: u32,
    pub non_manifold_vertex_count: u32,
    pub connected_components: u32,
    pub consistently_oriented: bool,
    pub euler_characteristic: i64,
    pub genus: Option<i64>,
    pub signed_volume: f64,
    pub self_intersection_pairs: Option<u32>,
    pub closed_fallback_used: bool,
    pub is_closed: bool,
    pub is_two_manifold: bool,
    pub is_watertight: bool,
    /// 🩹️ Share of the surface area that closed holes without ever being observed; absent when nothing was added.
    #[value(skip_serializing_if = "Option::is_none")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_area_share: Option<f32>,
}

/// 🧵️ The reconstructed (or placeholder/imported) mesh. Ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM`: `mesh` is now a composed `s.stdio.semio/v1/mesh`
/// CHILD handle (`RemodelingMeshChild`, `🧩️Composition` region above), never embedded `MeshData` —
/// reconstructed geometry resolves through a bounded durable chunk handle; the empty and box
/// placeholders are typed constants that require no process cache.
/// `source`/`texture_asset_id`/`watertight` are genuinely NOT part of the composed mesh's own content
/// (they describe THIS document's relationship to the mesh — provenance, a separate asset reference, a
/// derived QC summary — not geometry), so they stay sibling fields here rather than folding into the
/// child, matching `puzzle`'s own `*Extra`-sibling precedent for content a composed subset's shape
/// can't represent. Always present (never `Option`) so the 3D view always has something to render —
/// `default_remodeling_scene()` seeds it with a placeholder box.
///
/// `ArtifactChild<S>: dsl::DslField` is now real (`🏪️store/🦀️.rs:523`) so this struct keeps
/// its plain `#[derive(dsl::DslRecord)]` instead of hand-rolling — the former `🔖️MeshBridge` region
/// (a `MeshDataTwin` buffer-by-buffer bridge, needed only because `MeshData` is foreign and had no
/// `DslField` impl reachable from this crate) is gone entirely: every field left on this struct now has
/// a real `DslField` impl on its own.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingMesh {
    #[dsl(block)]
    #[value(default = "empty_remodeling_mesh_handle")]
    pub mesh: RemodelingMeshChild,
    pub source: MeshSource,
    pub texture_asset_id: Option<String>,
    #[dsl(block)]
    pub watertight: Option<WatertightReportSnapshot>,
}

impl Default for RemodelingMesh {
    fn default() -> Self {
        Self { mesh: empty_remodeling_mesh_handle(), source: MeshSource::default(), texture_asset_id: None, watertight: None }
    }
}

/// ☁️ Sparse point cloud from bundle adjustment (`points` = flat xyz triples).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct SparseCloud {
    pub points: Float32Buffer,
    pub colors: Option<ByteBuffer>,
}

/// ☁️ Dense point cloud with optional per-point LAS-style classification codes (0 unclassified, 2
/// ground, 6 building, …) — `remodeling_dense::PointClass` is a bespoke enum without numeric LAS
/// discriminants, so `remodeling_engine` maps it to LAS codes when it distills this snapshot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct DenseCloud {
    pub positions: Float32Buffer,
    pub colors: Option<ByteBuffer>,
    pub confidence: Option<Float32Buffer>,
    pub classification: Option<ByteBuffer>,
}

/// 🎥️ Recovered camera trajectory across all registered frames.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct CameraTrajectory {
    #[dsl(table)]
    pub poses: Vec<CameraPosePreview>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum TrackClass {
    #[default]
    Static,
    Moving,
}

/// 🏃️ A distilled summary of one `remodeling_motion` track — full per-frame keyframe paths
/// (`Track2d`/`Trajectory3d` in the motion crate) are plugin-runtime scratch, not durable document
/// state; only enough is kept here to list/label tracks and drive the report table.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct MotionTrackSummary {
    pub id: String,
    pub length: u32,
    pub class: TrackClass,
    pub mean_speed: f32,
}

/// 🗺️ Georeferenced raster products, each stored as a pixel `ImageAsset` (DSM/DTM as 16-bit-encoded
/// PNG, ortho as an RGB PNG) rather than an embedded float grid — rasters are pixels, so they follow
/// the same persistence rule as every other image in this document instead of a bespoke height-grid
/// packed-array shape.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct GeoProducts {
    pub dsm_asset_id: Option<String>,
    pub dtm_asset_id: Option<String>,
    pub ortho_asset_id: Option<String>,
}

/// ✅️ A plain-JSON mirror of the QC-relevant fields of `remodeling_geo::QualityReport`, plus the
/// watertight snapshot (mirroring `QualityReport.watertight: Option<WatertightReport>`) and a few
/// cheap scalar summaries (`remodeling_engine` computes these once at the end of a run; the underlying
/// per-camera covariance/per-point-sigma arrays and density/overlap rasters stay plugin-runtime).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct QcReportSnapshot {
    pub reprojection_rms_px: f64,
    pub gcp_checkpoint_rmse: Option<f64>,
    #[dsl(block)]
    pub watertight: Option<WatertightReportSnapshot>,
    pub mean_track_length: f32,
    pub registered_frame_ratio: f32,
    pub dense_coverage_ratio: f32,
    pub warnings: Vec<String>,
}

/// 🕳️ Warning code of a report whose mesh is not watertight.
pub const QC_WARNING_MESH_NOT_WATERTIGHT: &str = "mesh-not-watertight";

/// 📍️ Warning code of a report with ground control points whose checkpoint RMSE is not computed.
pub const QC_WARNING_GCP_CHECKPOINT_RMSE_MISSING: &str = "gcp-checkpoint-rmse-missing";

/// 📦️ Everything a completed (or partially completed) reconstruction run has produced so far.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(rename_all = "camelCase", default)]
pub struct ReconstructionResults {
    #[dsl(block)]
    pub sparse: Option<SparseCloud>,
    #[dsl(block)]
    pub dense: Option<DenseCloud>,
    #[dsl(block)]
    pub mesh: RemodelingMesh,
    #[dsl(block)]
    pub trajectory: Option<CameraTrajectory>,
    #[dsl(table)]
    pub tracks: Vec<MotionTrackSummary>,
    #[dsl(block)]
    pub geo: Option<GeoProducts>,
    #[dsl(block)]
    pub qc: Option<QcReportSnapshot>,
}
//#endregion 🔖️Domain

impl super::RemodelingSnapshot {
    fn unique_capture_stream(&self, id: &str) -> Option<&super::MediaStream> {
        let mut streams = self.streams.iter().filter(|stream| stream.id == id);
        let matching = streams.next()?;
        streams.next().is_none().then_some(matching)
    }

    /// 🧷️ Resolves the exact live photograph that produced a camera.
    pub fn reconstructed_capture(&self, pose: &CameraPosePreview) -> Option<(&super::MediaStream, &super::FrameRef)> {
        let capture = pose.capture.as_ref()?;
        let stream = self.unique_capture_stream(&capture.stream_id)?;
        let frame = stream.frames.iter().find(|frame| frame.index == capture.frame_index && frame.asset_id == capture.asset_id)?;
        Some((stream, frame))
    }

    /// 🎯️ Finds the reconstructed camera for a live photograph without interpreting its opaque ID.
    pub fn reconstructed_camera_for(&self, stream_id: &str, frame_index: u32) -> Option<&CameraPosePreview> {
        let stream = self.unique_capture_stream(stream_id)?;
        let frame = stream.frames.iter().find(|frame| frame.index == frame_index)?;
        self.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.capture.as_ref().is_some_and(|capture| {
            capture.stream_id == stream_id && capture.frame_index == frame_index && capture.asset_id == frame.asset_id
        }))
    }
}

#[cfg(test)]
#[test]
fn reconstructed_cameras_keep_their_capture_identity_when_media_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️capture-identity.json")).unwrap();
    let trajectory: CameraTrajectory = serde_json::from_value(fixture["trajectory"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut scene = super::default_remodeling_scene();
        scene.results.trajectory = Some(trajectory.clone());
        let selected = case["selectedStream"].as_str().unwrap();
        scene.streams = serde_json::from_value(case["streams"].clone()).unwrap();
        assert_eq!(scene.reconstructed_camera_for(selected, 0).map(|pose| pose.camera_id.as_str()), case["camera"].as_str(), "{}", case["name"]);
        let actual: Vec<_> = trajectory.poses.iter().map(|pose| scene.reconstructed_capture(pose).map(|(_, frame)| frame.asset_id.as_str())).collect();
        let expected: Vec<_> = case["sources"].as_array().unwrap().iter().map(serde_json::Value::as_str).collect();
        assert_eq!(actual, expected, "{}", case["name"]);
    }
}
