//! ➕️ Lowpoly play app command — appends a new primitive mesh object and makes it active. A lone
//! command in its group, so (per TEMPLATE.md §5.7's `module_inception` rule) the payload lives directly
//! at this file's top level rather than in a same-named inner `pub mod`.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::{mesh_edit, LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::resolve_active_object_id;
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_kit::primitive;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, LowpolyObject, LowpolyPaintLayer, LowpolySelection, LowpolySnapshot};
use semio_framework_3d::mesh::operations::{self, PrimitiveKind, PrimitiveParams};
use semio_framework_3d::mesh::HalfedgeMesh;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[cfg(test)]
use serde::{Deserialize, Serialize};

fn build(params: &PrimitiveParams) -> Result<HalfedgeMesh, Fault> {
    operations::primitive(params).map_err(|fault| LowpolyFaultKind::of_mesh(fault).fault(fault.code()))
}

/// 🏷️ `name`, numbered from 2 when an object already has it.
fn free_name(snapshot: &LowpolySnapshot, name: &str) -> String {
    let taken = |candidate: &str| snapshot.objects.iter().any(|object| object.name == candidate);
    std::iter::once(name.to_string()).chain((2..).map(|number| format!("{name} {number}"))).find(|candidate| !taken(candidate)).unwrap_or_default()
}

//#region 🔖️AddPrimitive
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[dsl(keyword = "add-primitive")]
pub struct AddPrimitive {
    pub kind: Option<String>,
}

pub fn handle(payload: &AddPrimitive, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let projection = doc.snapshot;
    let name = payload.kind.as_deref().unwrap_or("box");
    let kind = PrimitiveKind::from_name(name).ok_or_else(|| LowpolyFaultKind::PrimitiveUnknown.fault(name.to_string()))?;
    let params = PrimitiveParams::of(kind);
    let state = LowpolyMeshState::from_mesh(build(&params)?);
    let id = semio_s_artifact_lowpoly_lowpoly_model::snapshot::new_object_id(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), projection);
    let object = LowpolyObject {
        texture_size: None,
        id: id.clone(),
        name: free_name(projection, kind.name()),
        transform: Default::default(),
        smooth_shading: false,
        mesh: Some(managed_mesh_child_handle(&id, &state)),
        paint_layers: vec![LowpolyPaintLayer::new("Base").compacted()],
        mesh_content: String::new(),
        mesh_state: Some(state),
    };
    Ok(Emit {
        artifact_mutations: vec![LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: projection.objects.len(), object })],
        config_mutations: vec![LowpolyConfigMutation::SetActiveObject(SetActiveObjectEdit { object_id: id })],
        ..Default::default()
    })
}
//#endregion 🔖️AddPrimitive

//#region 🔖️UpdatePrimitive
pub mod update_primitive {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "update-primitive")]
    pub struct UpdatePrimitive {
        pub object_id: Option<String>,
        pub width: Option<f32>,
        pub height: Option<f32>,
        pub depth: Option<f32>,
        pub radius: Option<f32>,
        pub inner_radius: Option<f32>,
        pub segments: Option<u32>,
        pub rings: Option<u32>,
    }

    /// 🎚️ Rebuilds one object (the active one by default) with changed parameters, while its mesh is still a primitive.
    pub fn handle(payload: &UpdatePrimitive, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let object = doc.snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(object_id.clone()))?;
        let mut params = primitive::recognised(&cached_mesh(object)?.halfedge).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("the mesh is no longer a primitive"))?;
        params.width = payload.width.unwrap_or(params.width);
        params.height = payload.height.unwrap_or(params.height);
        params.depth = payload.depth.unwrap_or(params.depth);
        params.radius = payload.radius.unwrap_or(params.radius);
        params.inner_radius = payload.inner_radius.unwrap_or(params.inner_radius);
        params.segments = payload.segments.unwrap_or(params.segments);
        params.rings = payload.rings.unwrap_or(params.rings);
        let mesh = build(&params)?;
        ctx.set_selection_object_id(Some(object_id));
        ctx.set_current_selection(LowpolySelection::default());
        mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |session| {
            *session.active_mesh_mut().map_err(|error| error.to_string())? = mesh;
            Ok(())
        })
    }
}
//#endregion 🔖️UpdatePrimitive

//#region 🧪️Tests
//#endregion 🧪️Tests
