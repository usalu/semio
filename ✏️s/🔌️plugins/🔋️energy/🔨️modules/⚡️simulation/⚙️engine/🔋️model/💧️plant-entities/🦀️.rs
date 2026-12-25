//! 💧️ Hydronic plant inputs: boilers, chillers, heat pumps, loop pumps and the zone coils connected to loops.
//!
//! 🔗️ EnergyPlus Engineering Reference: "Boilers", "Electric Chiller Model Based on Condenser Entering Temperature",
//! "Electric Input to Output Ratio (EIR) Plant Loop Heat Pumps", "Pumps" and "Performance Curves".

use super::*;

// #region 🔖️Entities
/// ⛽️ What a boiler burns or draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum BoilerFuel {
    NaturalGas,
    Electricity,
    OtherFuel,
}

/// 🌀️ Reference rating of a vapour-compression machine; curve temperatures are the leaving load-side water
/// and the entering source-side air, both in °C.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct CompressionRating {
    pub reference_capacity_w: f64,
    pub reference_cop: f64,
    pub capacity_curve: [f64; 6],
    pub eir_temperature_curve: [f64; 6],
    pub eir_part_load_curve: [f64; 3],
    pub min_part_load_ratio: f64,
    pub min_unload_ratio: f64,
    pub source_temperature_min_c: f64,
    pub source_temperature_max_c: f64,
}

/// 🏭️ What one piece of plant equipment is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum PlantEquipmentDesign {
    Boiler { fuel: BoilerFuel, nominal_capacity_w: f64, nominal_efficiency: f64, min_part_load_ratio: f64, efficiency_curve: [f64; 4] },
    Chiller { rating: CompressionRating },
    HeatPump { rating: CompressionRating },
}

/// 🔥️ Plant equipment a loop lists in `equipment_ids`, in dispatch order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct PlantEquipment {
    pub id: EntityId,
    pub name: String,
    pub design: PlantEquipmentDesign,
}

/// ⚙️ The variable-speed pump of one loop; the curve gives the full-load power fraction over the flow ratio.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LoopPump {
    pub loop_id: EntityId,
    pub head_pa: f64,
    pub total_efficiency: f64,
    pub part_load_curve: [f64; 4],
}

/// 🔗️ The loops the water coils of one zone equipment assignment draw from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct PlantConnection {
    pub equipment_id: EntityId,
    pub heating_loop_id: Option<EntityId>,
    pub cooling_loop_id: Option<EntityId>,
}
// #endregion 🔖️Entities
