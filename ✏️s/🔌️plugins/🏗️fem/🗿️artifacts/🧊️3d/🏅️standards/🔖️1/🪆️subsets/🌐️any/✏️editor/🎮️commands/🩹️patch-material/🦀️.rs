//! 🩹️ FEM 3D material field commands lower to durable typed field intent.

use semio_s_artifact_fem_3d_material::standards::v1::subsets::any::schema::mutations::change_material::ChangeMaterial;
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dMaterialPatch;
use semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::material_breach;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️PatchMaterial
/// 📣️ A refusal of the `fem3d.patch.material-*` family; each code has an EN/DE notice in the editor's `fault_notices` table.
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

/// 🚪️ Validates the edit against the document's own material guard before any mutation exists, so an inadmissible value (a zero modulus, a Poisson ratio outside its interval) is refused with the typed `fem3d.patch.material-value` notice and commits nothing: no history row, no new revision.
pub fn handle(payload: &PatchMaterial, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let material = doc.snapshot.materials.iter().find(|material| material.id.as_str() == payload.id).ok_or_else(|| refuse("fem3d.patch.material-missing", "no material with this id"))?;
    let mut patch = Fem3dMaterialPatch::default();
    let number = || -> Result<f64, Fault> { payload.value.trim().parse().map_err(|_| refuse("fem3d.patch.material-value", "the value is not valid for this material field")) };
    match payload.field.as_str() {
        "name" => patch.name = Some(payload.value.clone()),
        "e" => patch.e = Some(number()?),
        "g" => patch.g = Some(number()?),
        "nu" => patch.nu = Some(number()?),
        "rho" => patch.rho = Some(number()?),
        "alpha" => patch.alpha = Some(number()?),
        _ => return Err(refuse("fem3d.patch.material-field", "a material has no field of this name")),
    }
    let candidate = patch.candidate(&semio_s_fem_material::volumetric::FemMaterialValue { id: material.id.to_string(), name: material.name.to_string(), e: material.e, g: material.g, nu: material.nu, rho: material.rho, alpha: material.alpha });
    if material_breach(&candidate).is_some() { return Err(refuse("fem3d.patch.material-value", "the value is not valid for this material field")); }
    if patch.name.as_deref().is_none_or(|name| name == material.name.as_str()) && patch.e.is_none_or(|e| e == material.e) && patch.g.is_none_or(|g| g == material.g) && patch.nu.is_none_or(|nu| nu == material.nu) && patch.rho.is_none_or(|rho| rho == material.rho) && patch.alpha.is_none_or(|alpha| alpha == material.alpha) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![Fem3dMutation::ChangeMaterial(ChangeMaterial { id: payload.id.clone(), patch })]))
}
//#endregion 🔖️PatchMaterial

//#region 🧪️Tests
//#endregion 🧪️Tests
