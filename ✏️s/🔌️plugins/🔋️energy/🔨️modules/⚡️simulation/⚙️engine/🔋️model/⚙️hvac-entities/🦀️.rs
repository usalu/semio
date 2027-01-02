//! ⚙️ The thermostat, ideal loads, setpoint, plant, airflow, electrical, fault, output, sizing and ground temperature entities.

use super::*;

// #region 🔖️Hvac
/// 🌡️ Thermostat setpoint control.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Thermostat {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub heating_setpoint_schedule_id: ScheduleId,
    pub cooling_setpoint_schedule_id: ScheduleId,
    pub heating_throttle_range_k: f64,
    pub cooling_throttle_range_k: f64,
}

/// ❄️ Ideal loads air system for a zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct IdealLoadsSystem {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub max_heating_supply_air_temp_c: f64,
    pub min_cooling_supply_air_temp_c: f64,
    pub max_heating_capacity_w: Option<f64>,
    pub max_cooling_capacity_w: Option<f64>,
    pub outdoor_air_per_person_m3_s: f64,
    pub outdoor_air_per_area_m3_s_m2: f64,
}

/// 💧️ Humidistat control for a zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Humidistat {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub humidifying_setpoint_schedule_id: ScheduleId,
    pub dehumidifying_setpoint_schedule_id: ScheduleId,
    pub humidifying_throttle_range: f64,
    pub dehumidifying_throttle_range: f64,
}

/// 🎛️ Setpoint manager type.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum SetpointManagerKind {
    Scheduled,
    OutdoorAirReset { low_outdoor_c: f64, high_outdoor_c: f64, low_setpoint_c: f64, high_setpoint_c: f64 },
    WarmestZone,
    ColdestZone,
}

/// 🎚️ The scalar wire discriminator preserves the four authored setpoint control laws.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize,ToValueDerive,FromValueDerive,semio_framework_dsl_record_derive::DslScalar,semio_framework_value::RetireOwned,semio_framework_value::CanonicalJsonTree,semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
pub enum SetpointManagerKindTag{Scheduled,OutdoorAirReset,WarmestZone,ColdestZone}
impl SetpointManagerKind{
 /// 🎚️ The original control law decomposes into fixed copied fields for a typed semantic inverse.
 pub fn parts(self)->(SetpointManagerKindTag,[f64;4]){match self{Self::Scheduled=>(SetpointManagerKindTag::Scheduled,[0.0;4]),Self::WarmestZone=>(SetpointManagerKindTag::WarmestZone,[0.0;4]),Self::ColdestZone=>(SetpointManagerKindTag::ColdestZone,[0.0;4]),Self::OutdoorAirReset{low_outdoor_c,high_outdoor_c,low_setpoint_c,high_setpoint_c}=>(SetpointManagerKindTag::OutdoorAirReset,[low_outdoor_c,high_outdoor_c,low_setpoint_c,high_setpoint_c])}}
 /// 🎚️ Only a finite ordered outdoor reset carries limit values; every other law carries zero limits.
 pub fn from_parts(tag:SetpointManagerKindTag,limits:[f64;4])->Option<Self>{if !limits.iter().all(|v|v.is_finite()){return None;}match tag{SetpointManagerKindTag::OutdoorAirReset if limits[0]<limits[1]=>Some(Self::OutdoorAirReset{low_outdoor_c:limits[0],high_outdoor_c:limits[1],low_setpoint_c:limits[2],high_setpoint_c:limits[3]}),SetpointManagerKindTag::OutdoorAirReset=>None,_ if limits!=[0.0;4]=>None,SetpointManagerKindTag::Scheduled=>Some(Self::Scheduled),SetpointManagerKindTag::WarmestZone=>Some(Self::WarmestZone),SetpointManagerKindTag::ColdestZone=>Some(Self::ColdestZone)}}
}

/// 🎛️ Setpoint manager for air/plant loops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SetpointManager {
    pub id: EntityId,
    pub name: String,
    pub kind: SetpointManagerKind,
    pub schedule_id: Option<ScheduleId>,
}

/// 🏠️ Zone equipment assignment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ZoneEquipmentAssignment {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub equipment_type: ZoneEquipmentType,
    pub priority: u8,
    pub heating_capacity_w: f64,
    pub cooling_capacity_w: f64,
}

/// 🏠️ Zone equipment catalog reference.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ZoneEquipmentType {
    Baseboard,
    Radiant,
    FanCoil,
    Ptac,
    VrfTerminal,
    Erv,
    UnitHeater,
    WaterToAirHp,
}

/// 🔥️ What a unit's heating section draws; a heat pump's efficiency is its coefficient of performance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum HeatSourceKind {
    #[default]
    Electricity,
    NaturalGas,
    HeatPump,
}

/// 🧰️ What a zone unit is made of; its coil capacities stay on the assignment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ZoneEquipmentDesign {
    Baseboard { source: HeatSourceKind, efficiency: f64 },
    ForcedAir { heating: bool, source: HeatSourceKind, efficiency: f64, cooling: bool, cooling_cop: f64, sensible_heat_ratio: f64, fan_flow_m3_s: f64, fan_pressure_pa: f64, fan_efficiency: f64, outdoor_air_m3_s: f64 },
}

/// 🎚️ The scalar wire discriminator of a zone unit design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ZoneEquipmentDesignTag {
    Baseboard,
    ForcedAir,
}

/// 🧩️ A design as fixed copied fields: tag, heat source, the heating and cooling section flags and, in order,
/// efficiency, cooling COP, sensible heat ratio, fan flow, fan pressure, fan efficiency and outdoor air flow.
pub type ZoneEquipmentDesignParts = (ZoneEquipmentDesignTag, HeatSourceKind, [bool; 2], [f64; 7]);

impl Default for ZoneEquipmentDesign {
    fn default() -> Self {
        Self::Baseboard { source: HeatSourceKind::Electricity, efficiency: 1.0 }
    }
}

impl ZoneEquipmentDesign {
    /// 🧩️ Decomposes into the fixed fields; fields a design does not use are zero.
    pub fn parts(self) -> ZoneEquipmentDesignParts {
        match self {
            Self::Baseboard { source, efficiency } => (ZoneEquipmentDesignTag::Baseboard, source, [false; 2], [efficiency, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            Self::ForcedAir { heating, source, efficiency, cooling, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa, fan_efficiency, outdoor_air_m3_s } => {
                (ZoneEquipmentDesignTag::ForcedAir, source, [heating, cooling], [efficiency, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa, fan_efficiency, outdoor_air_m3_s])
            }
        }
    }

    /// ✅️ Rebuilds a design, refusing impossible efficiencies, ratios and flows and any non-zero unused field.
    pub fn from_parts((tag, source, [heating, cooling], numbers): ZoneEquipmentDesignParts) -> Option<Self> {
        if !numbers.iter().all(|value| value.is_finite() && *value >= 0.0) {
            return None;
        }
        let [efficiency, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa, fan_efficiency, outdoor_air_m3_s] = numbers;
        let heater = match source {
            HeatSourceKind::HeatPump => efficiency >= 1.0,
            HeatSourceKind::Electricity | HeatSourceKind::NaturalGas => efficiency > 0.0 && efficiency <= 1.0,
        };
        match tag {
            ZoneEquipmentDesignTag::Baseboard => (heater && source != HeatSourceKind::HeatPump && !heating && !cooling && numbers[1..] == [0.0; 6]).then_some(Self::Baseboard { source, efficiency }),
            ZoneEquipmentDesignTag::ForcedAir => {
                let heating_fits = if heating { heater } else { source == HeatSourceKind::Electricity && efficiency == 0.0 };
                let cooling_fits = if cooling { cooling_cop > 0.0 && sensible_heat_ratio > 0.0 && sensible_heat_ratio <= 1.0 } else { cooling_cop == 0.0 && sensible_heat_ratio == 0.0 };
                let air_fits = fan_flow_m3_s > 0.0 && fan_efficiency > 0.0 && fan_efficiency <= 1.0 && outdoor_air_m3_s <= fan_flow_m3_s;
                (heating_fits && cooling_fits && air_fits).then_some(Self::ForcedAir { heating, source, efficiency, cooling, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa, fan_efficiency, outdoor_air_m3_s })
            }
        }
    }
}

/// 🌀️ Air loop configuration reference in model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ModelAirLoop {
    pub id: EntityId,
    pub name: String,
    pub supply_node_id: u32,
    pub return_node_id: u32,
    pub design_supply_air_flow_m3_s: f64,
    pub terminal_zone_ids: Vec<EntityId>,
}

/// 🏭️ Plant loop configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct PlantLoopConfig {
    pub id: EntityId,
    pub name: String,
    pub loop_type: PlantLoopType,
    pub supply_temperature_c: f64,
    pub return_temperature_c: f64,
    pub design_flow_kg_s: f64,
    pub equipment_ids: Vec<EntityId>,
}

/// 🏭️ Plant loop fluid type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum PlantLoopType {
    Heating,
    Cooling,
    Condenser,
}

/// 🌬️ Outdoor air system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct OutdoorAirSystem {
    pub id: EntityId,
    pub air_loop_id: EntityId,
    pub min_oa_flow_m3_s: f64,
    pub economizer_enabled: bool,
}

/// 🌳️ Shading surface for solar obstruction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ShadingSurface {
    pub id: EntityId,
    pub name: String,
    pub vertices_m: Vec<[f64; 3]>,
    pub transmittance_schedule_id: Option<ScheduleId>,
}

/// 📋️ Space list grouping.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SpaceList {
    pub id: EntityId,
    pub name: String,
    pub space_ids: Vec<EntityId>,
}

/// 🏠️ Thermal enclosure grouping zones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ThermalEnclosure {
    pub id: EntityId,
    pub name: String,
    pub zone_ids: Vec<EntityId>,
}

/// 🔗️ Surface adjacency pair.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AdjacencyPair {
    pub surface_a_id: EntityId,
    pub surface_b_id: EntityId,
}

/// 💨️ Mechanical ventilation specification.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct MechanicalVentilation {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub schedule_id: ScheduleId,
    pub design_flow_m3_s: f64,
    pub fan_total_efficiency: f64,
    pub fan_delta_pressure_pa: f64,
}

/// 🌐️ Airflow network definition in model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AirflowNetworkDefinition {
    pub zone_node_ids: Vec<(EntityId, u32)>,
    pub outdoor_node_id: u32,
    pub link_ids: Vec<u32>,
}

/// ⚡️ Electrical load center.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ElectricalLoadCenter {
    pub id: EntityId,
    pub name: String,
    pub generator_ids: Vec<EntityId>,
    pub pv_ids: Vec<EntityId>,
    pub battery_ids: Vec<EntityId>,
}

/// 🏠️ Mounting-dependent module-to-cell temperature gradients from the Sandia model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum PhotovoltaicMounting {
    OpenRack,
    CloseRoof,
    InsulatedBack,
}

/// ☀️ PV system assignment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct PvSystemAssignment {
    pub id: EntityId,
    pub dc_capacity_w: f64,
    pub area_m2: f64,
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
    pub module_efficiency: f64,
    pub inverter_efficiency: f64,
    pub temperature_coefficient: f64,
    pub faiman_heat_loss_constant_w_m2k: f64,
    pub faiman_heat_loss_wind_w_s_m3k: f64,
    pub mounting: PhotovoltaicMounting,
}

impl PvSystemAssignment {
    /// 🧊️ Finite authored module parameters admit a strictly positive heat-loss denominator.
    pub fn thermal_parameters_valid(&self) -> bool {
        self.temperature_coefficient.is_finite() && self.faiman_heat_loss_constant_w_m2k.is_finite() && self.faiman_heat_loss_constant_w_m2k > 0.0 && self.faiman_heat_loss_wind_w_s_m3k.is_finite() && self.faiman_heat_loss_wind_w_s_m3k >= 0.0
    }
}

/// 🔋️ Battery storage assignment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct BatteryAssignment {
    pub id: EntityId,
    pub capacity_kwh: f64,
    pub max_charge_w: f64,
    pub max_discharge_w: f64,
    pub round_trip_efficiency: f64,
}

/// 🚿️ Service hot water system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ShwSystemConfig {
    pub id: EntityId,
    pub heater_capacity_w: f64,
    pub storage_volume_m3: f64,
    pub setpoint_c: f64,
    pub schedule_id: ScheduleId,
}

/// ☀️ Solar thermal collector system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SolarThermalConfig {
    pub id: EntityId,
    pub collector_area_m2: f64,
    pub efficiency: f64,
    pub storage_volume_m3: f64,
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
}

/// ❄️ Refrigeration system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct RefrigerationConfig {
    pub id: EntityId,
    pub case_count: u32,
    pub design_load_w: f64,
    pub defrost_schedule_id: ScheduleId,
}

/// 💧️ Water use system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct WaterSystemConfig {
    pub id: EntityId,
    pub fixture_count: u32,
    pub peak_flow_l_s: f64,
    pub schedule_id: ScheduleId,
}

/// ⚠️ Fault definition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct FaultDefinition {
    pub id: EntityId,
    pub target_equipment_id: EntityId,
    pub fault_type: FaultType,
    pub severity: f64,
    pub start_schedule_id: ScheduleId,
}

/// ⚠️ Fault type catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FaultType {
    SensorBias,
    CoilFouling,
    DamperStuck,
    ChillerFouling,
    BoilerEfficiencyDegradation,
}

/// 📊️ Output variable registration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct OutputVariableSpec {
    pub name: String,
    pub key: String,
    pub reporting_frequency: OutputReportFrequency,
}

/// 📊️ Output reporting frequency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum OutputReportFrequency {
    Timestep,
    Hourly,
    Daily,
    Monthly,
    RunPeriod,
}

/// 📐️ Sizing object for design-day autosize.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SizingObject {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub sizing_type: SizingType,
    pub design_day_type: DesignDayType,
}

/// 📐️ Sizing type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum SizingType {
    Heating,
    Cooling,
    OutdoorAir,
}

/// 📐️ Design day type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum DesignDayType {
    Heating,
    Cooling,
}

/// 💡️ Daylight zone configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct DaylightZoneConfig {
    pub id: EntityId,
    pub zone_id: EntityId,
    pub illuminance_target_lux: f64,
    pub glare_limit: f64,
    pub window_transmittance: f64,
}

/// 🌡️ Room air model selection per zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct RoomAirModelAssignment {
    pub zone_id: EntityId,
    pub model: RoomAirModelType,
}

/// 🌡️ Room air model type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum RoomAirModelType {
    WellMixed,
    OneNodeDisplacement,
    TwoNodeBuoyancy,
    UnderFloorAirDistribution,
}

/// 🌡️ Ground temperature configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct GroundTemperatureConfig {
    pub building_surface_c: [f64; 12],
    pub shallow_c: [f64; 12],
    pub deep_c: f64,
}

impl Default for GroundTemperatureConfig {
    fn default() -> Self {
        Self { building_surface_c: [18.0; 12], shallow_c: [18.0; 12], deep_c: 18.0 }
    }
}
// #endregion 🔖️Hvac
