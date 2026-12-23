//! 🩹️ FEM 2D material field commands lower to durable typed field intent.

use semio_s_artifact_fem_2d_material::standards::v1::subsets::any::schema::mutations::change_material::ChangeMaterial;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dMaterialPatch;
use semio_s_artifact_fem_2d_guards::standards::v1::subsets::any::schema::guards::material_plausibility;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️PatchMaterial
/// 📣️ A refusal of the `fem2d.patch.material-*` family; each code has an EN/DE notice in the editor's `fault_notices` table.
fn refuse(code: &'static str, message: &str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.to_string())
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-material")]
pub struct PatchMaterial {
    pub id: String,
    pub field: String,
    pub value: String,
}

/// 🚪️ Parses one property and validates the candidate against the document's own material guard before any mutation exists, so an inadmissible value (a zero modulus, a Poisson ratio outside its interval) is refused with the typed `fem2d.patch.material-value` notice and commits nothing: no history row, no new revision.
pub fn handle(payload: &PatchMaterial, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let material = doc.snapshot.materials.iter().find(|material| material.id.as_str() == payload.id.as_str()).ok_or_else(|| refuse("fem2d.patch.material-missing", "no material with this id"))?;
    let material = semio_s_fem_material::planar::FemMaterialValue { id: material.id.to_string(), name: material.name.to_string(), e: material.e, nu: material.nu, rho: material.rho, alpha: material.alpha };
    let mut patch = Fem2dMaterialPatch::default();
    let number = || -> Result<f64, Fault> { payload.value.trim().parse().map_err(|_| refuse("fem2d.patch.material-value", "the value is not valid for this material field")) };
    match payload.field.as_str() {
        "name" => patch.name = Some(payload.value.clone()),
        "e" => patch.e = Some(number()?),
        "nu" => patch.nu = Some(number()?),
        "rho" => patch.rho = Some(number()?),
        "alpha" => patch.alpha = Some(number()?),
        _ => return Err(refuse("fem2d.patch.material-field", "a material has no field of this name")),
    }
    let candidate = patch.candidate(&material);
    if material_plausibility(&candidate).is_some() { return Err(refuse("fem2d.patch.material-value", "the value is not valid for this material field")); }
    if candidate == material {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![Fem2dMutation::ChangeMaterial(ChangeMaterial { id: payload.id.clone(), patch })]))
}
//#endregion 🔖️PatchMaterial

//#region 🧪️Tests
//#endregion 🧪️Tests
