//! 🧊️ Energy model mutation — `CreateGlazingMaterial`: Adds one glazing pane at a stated position of the model's list.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🧊️ `create-glazing-material` payload. Adds one glazing pane at a stated position of the model's list.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeRowBirth, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[energy_native_birth(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-glazing-material")]
pub struct CreateGlazingMaterial {
    pub index: u32,
    pub id: crate::model::EntityId,
    pub name: String,
    pub thickness_m: f64,
    pub conductivity_w_m_k: f64,
    pub solar_transmittance: f64,
    pub solar_reflectance_front: f64,
    pub solar_reflectance_back: f64,
    pub visible_transmittance: f64,
    pub visible_reflectance_front: f64,
    pub visible_reflectance_back: f64,
    pub infrared_transmittance: f64,
    pub infrared_emissivity_front: f64,
    pub infrared_emissivity_back: f64,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn create_glazing_material<Op: From<CreateGlazingMaterial>>(index: u32, id: crate::model::EntityId, name: String, thickness_m: f64, conductivity_w_m_k: f64, solar_transmittance: f64, solar_reflectance_front: f64, solar_reflectance_back: f64, visible_transmittance: f64, visible_reflectance_front: f64, visible_reflectance_back: f64, infrared_transmittance: f64, infrared_emissivity_front: f64, infrared_emissivity_back: f64) -> Op {
    CreateGlazingMaterial { index, id, name, thickness_m, conductivity_w_m_k, solar_transmittance, solar_reflectance_front, solar_reflectance_back, visible_transmittance, visible_reflectance_front, visible_reflectance_back, infrared_transmittance, infrared_emissivity_front, infrared_emissivity_back }.into()
}
//#endregion 🔖️Mutation
