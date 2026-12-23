//! ➕️ Lowpoly play app command — appends a new primitive mesh object and makes it active. A lone
//! command in its group, so (per TEMPLATE.md §5.7's `module_inception` rule) the payload lives directly
//! at this file's top level rather than in a same-named inner `pub mod`.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit, SetUtilityParamsEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::{mesh_edit, LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::utility_params_value;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, LowpolyObject, LowpolyPaintLayer, LowpolySelection, LowpolySnapshot};
use semio_framework_3d::mesh::operations::{self, PrimitiveKind, PrimitiveParams};
use semio_framework_3d::mesh::HalfedgeMesh;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[cfg(test)]
use serde::{Deserialize, Serialize};

/// 🧊️ Utility-param key of the primitive added last: its object, kind and parameters, so they stay editable.
pub const LAST_PRIMITIVE_PARAM: &str = "lastPrimitive";

fn build(params: &PrimitiveParams) -> Result<HalfedgeMesh, Fault> {
    operations::primitive(params).map_err(|fault| LowpolyFaultKind::of_mesh(fault).fault(fault.code()))
}

fn remember(config: &LowpolyConfig, object_id: &str, p: &PrimitiveParams) -> LowpolyConfigMutation {
    let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
    params.insert(
        LAST_PRIMITIVE_PARAM.to_string(),
        serde_json::json!({ "objectId": object_id, "kind": p.kind.name(), "width": p.width, "height": p.height, "depth": p.depth, "radius": p.radius, "innerRadius": p.inner_radius, "segments": p.segments, "rings": p.rings }),
    );
    LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })
}

/// 📖️ The primitive added last, with the object it created.
pub fn last_primitive(config: &LowpolyConfig) -> Option<(String, PrimitiveParams)> {
    let params = utility_params_value(config);
    let held = params.get(LAST_PRIMITIVE_PARAM)?;
    let mut p = PrimitiveParams::of(PrimitiveKind::from_name(held.get("kind")?.as_str()?)?);
    let number = |key: &str, fallback: f32| held.get(key).and_then(serde_json::Value::as_f64).map_or(fallback, |value| value as f32);
    let count = |key: &str, fallback: u32| held.get(key).and_then(serde_json::Value::as_u64).map_or(fallback, |value| value as u32);
    p.width = number("width", p.width);
    p.height = number("height", p.height);
    p.depth = number("depth", p.depth);
    p.radius = number("radius", p.radius);
    p.inner_radius = number("innerRadius", p.inner_radius);
    p.segments = count("segments", p.segments);
    p.rings = count("rings", p.rings);
    Some((held.get("objectId")?.as_str()?.to_string(), p))
}

//#region 🔖️AddPrimitive
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[dsl(keyword = "add-primitive")]
pub struct AddPrimitive {
    pub kind: Option<String>,
}

pub fn handle(payload: &AddPrimitive, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let projection = doc.snapshot;
    let name = payload.kind.as_deref().unwrap_or("box");
    let kind = PrimitiveKind::from_name(name).ok_or_else(|| LowpolyFaultKind::PrimitiveUnknown.fault(name.to_string()))?;
    let params = PrimitiveParams::of(kind);
    let state = LowpolyMeshState::from_mesh(build(&params)?);
    let id = semio_s_artifact_lowpoly_lowpoly_model::snapshot::new_object_id(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), projection);
    let object = LowpolyObject {
        texture_size: None,
        id: id.clone(),
        name: kind.name().to_string(),
        transform: Default::default(),
        smooth_shading: false,
        mesh: Some(managed_mesh_child_handle(&id, &state)),
        paint_layers: vec![LowpolyPaintLayer::new("Base").compacted()],
        mesh_content: String::new(),
        mesh_state: Some(state),
    };
    Ok(Emit {
        artifact_mutations: vec![LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: projection.objects.len(), object })],
        config_mutations: vec![LowpolyConfigMutation::SetActiveObject(SetActiveObjectEdit { object_id: id.clone() }), remember(cfg.snapshot, &id, &params)],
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
        pub width: Option<f32>,
        pub height: Option<f32>,
        pub depth: Option<f32>,
        pub radius: Option<f32>,
        pub inner_radius: Option<f32>,
        pub segments: Option<u32>,
        pub rings: Option<u32>,
    }

    /// 🎚️ Rebuilds the primitive added last with changed parameters.
    pub fn handle(payload: &UpdatePrimitive, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let (object_id, mut params) = last_primitive(cfg.snapshot).filter(|(id, _)| doc.snapshot.objects.iter().any(|object| &object.id == id)).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("no primitive was added"))?;
        params.width = payload.width.unwrap_or(params.width);
        params.height = payload.height.unwrap_or(params.height);
        params.depth = payload.depth.unwrap_or(params.depth);
        params.radius = payload.radius.unwrap_or(params.radius);
        params.inner_radius = payload.inner_radius.unwrap_or(params.inner_radius);
        params.segments = payload.segments.unwrap_or(params.segments);
        params.rings = payload.rings.unwrap_or(params.rings);
        let mesh = build(&params)?;
        ctx.set_selection_object_id(Some(object_id.clone()));
        ctx.set_current_selection(LowpolySelection::default());
        let mut emit = mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |session| {
            *session.active_mesh_mut().map_err(|error| error.to_string())? = mesh;
            Ok(())
        })?;
        emit.config_mutations.push(remember(cfg.snapshot, &object_id, &params));
        Ok(emit)
    }
}
//#endregion 🔖️UpdatePrimitive

//#region 🧪️Tests
//#endregion 🧪️Tests
