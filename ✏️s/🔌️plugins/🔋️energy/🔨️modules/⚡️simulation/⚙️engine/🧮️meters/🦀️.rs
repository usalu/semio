//! ⚡️ Fuels and end-use categories of metered energy. The figures themselves live in the result ledger.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️Fuel
/// ⛽️ Fuel/resource type for meters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum FuelType {
    Electricity,
    NaturalGas,
    Propane,
    FuelOil,
    DistrictHeating,
    DistrictCooling,
    Steam,
    Water,
    OnSiteGeneration,
}

/// 📊️ End-use category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum EndUse {
    Heating,
    Cooling,
    InteriorLighting,
    ExteriorLighting,
    InteriorEquipment,
    ExteriorEquipment,
    Fans,
    Pumps,
    HeatRejection,
    Humidification,
    Dehumidification,
    WaterSystems,
    Refrigeration,
    Generators,
    Custom(u32),
}
// #endregion 🔖️Fuel
