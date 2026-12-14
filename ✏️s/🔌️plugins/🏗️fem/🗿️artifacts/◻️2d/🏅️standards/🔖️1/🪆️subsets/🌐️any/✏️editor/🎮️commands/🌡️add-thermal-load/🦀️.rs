//! 🌡️ Fem2d play app command — `add-thermal-load`: a uniform temperature change in K of one region or one member, in a load case. The material's expansion coefficient `alpha` turns it into a strain, so a material without one is refused.

use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️AddThermalLoad
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-thermal-load")]
pub struct AddThermalLoad {
    pub region_id: Option<String>,
    pub element_id: Option<String>,
    pub delta_t: f64,
    pub case_id: Option<String>,
}

/// 🌡️ Adds the temperature change of exactly one region or element.
pub fn handle(payload: &AddThermalLoad, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let region_id = payload.region_id.as_deref().filter(|id| !id.is_empty());
    let element_id = payload.element_id.as_deref().filter(|id| !id.is_empty());
    let (material_id, load_of): (String, Box<dyn FnOnce(String) -> FemLoad>) = match (region_id, element_id) {
        (Some(id), None) => {
            let region = doc.snapshot.regions.iter().find(|region| region.id == id);
            super::add_nodal_load::require(region.is_some(), "fem2d.reference.region-unknown", id)?;
            let (id, material) = (id.to_string(), region.expect("checked above").material_id.clone());
            let delta_t = payload.delta_t;
            (material, Box::new(move |load_id| FemLoad::Thermal { id: load_id, region_id: id, delta_t }))
        }
        (None, Some(id)) => {
            use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{element_id as identity, FemElement};
            let element = doc.snapshot.elements.iter().find(|element| identity(element) == id);
            super::add_nodal_load::require(element.is_some(), "fem2d.reference.element-unknown", id)?;
            let material = match element.expect("checked above") {
                FemElement::Bar { material_id, .. } | FemElement::Beam { material_id, .. } => material_id.clone(),
            };
            let (id, delta_t) = (id.to_string(), payload.delta_t);
            (material, Box::new(move |load_id| FemLoad::MemberThermal { id: load_id, element_id: id, delta_t }))
        }
        _ => return Err(refuse("fem2d.thermal.target", "a thermal load needs exactly one of a region and an element".into(), &[])),
    };
    let alpha = doc.snapshot.materials.iter().find(|material| material.id.as_str() == material_id).map_or(0.0, |material| material.alpha);
    if !(alpha > 0.0) {
        return Err(refuse("fem2d.thermal.alpha-zero", format!("the material '{material_id}' has no thermal expansion coefficient"), &[("material", material_id.as_str())]));
    }
    let load = load_of(doc.operation()?.entity_id("l", "loads")?);
    if let Some(reason) = load.violation() {
        return Err(refuse("fem2d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddThermalLoad
