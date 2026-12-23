//! 🧱️ 🧱️ FEM 3D app commands command — `add-material`.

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
#[dsl(keyword = "add-material")]
pub struct AddMaterial {
    pub name: String,
    pub e: f64,
    pub g: f64,
    pub nu: Option<f64>,
    pub rho: Option<f64>,
    pub alpha: Option<f64>,
}

/// 🧱️ Omitted `nu`, `rho` and `alpha` default to mild steel's `0.3` and `7850.0` without thermal expansion.
pub fn handle(payload: &AddMaterial, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let id = doc.operation()?.entity_id("m", "materials")?;
    Ok(Emit::mutations(vec![Fem3dMutation::CreateMaterial(semio_s_artifact_fem_3d_material::standards::v1::subsets::any::schema::mutations::create_material::CreateMaterial {
        material: semio_s_fem_material::volumetric::FemMaterialValue { id, name: payload.name.clone(), e: payload.e, g: payload.g, nu: payload.nu.unwrap_or(0.3), rho: payload.rho.unwrap_or(7850.0), alpha: payload.alpha.unwrap_or(0.0) }, index: None,
    })]))
}
