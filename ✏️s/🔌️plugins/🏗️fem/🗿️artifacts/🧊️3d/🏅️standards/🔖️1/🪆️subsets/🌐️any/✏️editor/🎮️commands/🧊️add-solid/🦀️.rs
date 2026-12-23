//! 🧱️ 🧱️ FEM 3D app commands command — `add-solid`.

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "add-solid")]
pub struct AddSolid {
    pub name: Option<String>,
    /// 📐️ A polygon footprint in metres; `x`, `y`, `width` and `depth` describe the rectangle used without one.
    pub outline: Option<Vec<[f64; 2]>>,
    pub holes: Option<Vec<Vec<[f64; 2]>>>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub material_id: String,
    pub base_z: Option<f64>,
    pub layers: Option<u32>,
    pub mesh_size: Option<f64>,
    pub axis: Option<semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis>,
}

/// 🧱️ Builds a rectangular footprint `[x,y]..[x+width,y+depth]` with `base_z`/`layers`/`mesh_size`/`axis`
/// defaulted to `0.0`/`1`/`0.5`/`Z` when unspecified — mirrors the pre-migration `handle_action` defaults.
pub fn handle(payload: &AddSolid, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let refuse = |code: &'static str, message: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message);
    if !doc.snapshot.materials.iter().any(|material| material.id.as_str() == payload.material_id) {
        return Err(refuse("fem3d.solid.material-unknown", format!("'{}' is not a material of this document", payload.material_id)).with_param("material", payload.material_id.as_str()));
    }
    let outline = match payload.outline.as_ref().filter(|outline| !outline.is_empty()) {
        Some(outline) => outline.clone(),
        None => vec![[payload.x, payload.y], [payload.x + payload.width, payload.y], [payload.x + payload.width, payload.y + payload.depth], [payload.x, payload.y + payload.depth]],
    };
    let holes = payload.holes.clone().unwrap_or_default();
    if std::iter::once(&outline).chain(&holes).any(|ring| ring.len() < 3 || ring.iter().flatten().any(|coordinate| !coordinate.is_finite())) {
        return Err(refuse("fem3d.solid.outline", "an outline and every hole need at least three finite points".into()));
    }
    let spans = |axis: usize| outline.iter().any(|point| point[axis] != outline[0][axis]);
    if !(spans(0) && spans(1) && payload.height.is_finite() && payload.height > 0.0) {
        return Err(refuse("fem3d.solid.extent", "a solid needs a positive width, depth and height".into()));
    }
    let id = doc.operation()?.entity_id("sol", "solids")?;
    let name = payload.name.clone().filter(|name| !name.is_empty()).unwrap_or_else(|| "Solid".into());
    let solid = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid {
        id,
        name,
        outline,
        holes,
        base_z: payload.base_z.unwrap_or(0.0),
        height: payload.height,
        layers: payload.layers.map_or(1, |v| v as usize),
        mesh_size: payload.mesh_size.unwrap_or(0.5),
        material_id: payload.material_id.clone(),
        axis: payload.axis.unwrap_or_default(),
    };
    Ok(Emit::mutations(vec![Fem3dMutation::CreateSolid(semio_s_artifact_fem_3d_mesh_solids::standards::v1::subsets::any::schema::mutations::create_solid::CreateSolid { solid, index: None })]))
}
