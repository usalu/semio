//! ⚙️ ⚙️ Remodeling play app commands command — `set-mesh-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_mesh_params::update_mesh_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "mesh-params")]
pub struct SetMeshParams {
    #[value(default)]
    pub tsdf_voxel_size_mm: Option<f32>,
    #[value(default)]
    pub tsdf_truncation_mm: Option<f32>,
    #[value(default)]
    pub decimate_target_triangles: Option<u32>,
    #[value(default)]
    pub smoothing_iterations: Option<u32>,
    #[value(default)]
    pub texture_enabled: Option<bool>,
    #[value(default)]
    pub texture_size: Option<u32>,
    #[value(default)]
    pub guarantee_watertight: Option<bool>,
    #[value(default)]
    pub hole_fill_max_boundary_verts: Option<u32>,
    #[value(default)]
    pub self_intersection_check: Option<bool>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetMeshParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.mesh;
    Ok(Emit::mutations(vec![update_mesh_params(MeshParams {
        tsdf_voxel_size_mm: payload.tsdf_voxel_size_mm.unwrap_or(current.tsdf_voxel_size_mm),
        tsdf_truncation_mm: payload.tsdf_truncation_mm.unwrap_or(current.tsdf_truncation_mm),
        decimate_target_triangles: payload.decimate_target_triangles.unwrap_or(current.decimate_target_triangles),
        smoothing_iterations: payload.smoothing_iterations.unwrap_or(current.smoothing_iterations),
        texture_enabled: payload.texture_enabled.unwrap_or(current.texture_enabled),
        texture_size: payload.texture_size.unwrap_or(current.texture_size),
        guarantee_watertight: payload.guarantee_watertight.unwrap_or(current.guarantee_watertight),
        hole_fill_max_boundary_verts: payload.hole_fill_max_boundary_verts.unwrap_or(current.hole_fill_max_boundary_verts),
        self_intersection_check: payload.self_intersection_check.unwrap_or(current.self_intersection_check),
    })]))
}
