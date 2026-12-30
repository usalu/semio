//! ⚙️ The simulation environment and configuration, the delivered energy record and the zone, surface, window and solver state.

use super::*;

// #region 🔖️Config
/// ⚙️ Simulation environment type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum SimulationEnvironment {
    WeatherRunPeriod,
    HeatingDesignDay,
    CoolingDesignDay,
    CustomDesignPeriod,
}

/// ⚙️ Convergence tolerances.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ConvergenceTolerances {
    pub temperature_k: f64,
    pub humidity_ratio: f64,
    pub mass_flow: f64,
    pub energy_w: f64,
    pub max_iterations: u32,
}

impl Default for ConvergenceTolerances {
    fn default() -> Self {
        Self { temperature_k: 0.01, humidity_ratio: 1e-5, mass_flow: 1e-4, energy_w: 1.0, max_iterations: 20 }
    }
}

/// ⚙️ Simulation configuration. `zone_timestep_minutes` is the interval at which weather, sun
/// position, shading and exterior film coefficients are refreshed; `system_timestep_minutes` the
/// implicit step of the coupled surface/air balance and its HVAC control (never longer than the
/// zone timestep). Both divide the hour.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SimulationConfig {
    pub environment: SimulationEnvironment,
    pub zone_timestep_minutes: u32,
    pub system_timestep_minutes: u32,
    pub warmup_days: u32,
    pub run_period_year: u16,
    pub run_period_start_month: u8,
    pub run_period_start_day: u8,
    pub run_period_end_month: u8,
    pub run_period_end_day: u8,
    pub tolerances: ConvergenceTolerances,
    pub schedules: ScheduleSet,
    pub weather: Option<site::WeatherData>,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            environment: SimulationEnvironment::WeatherRunPeriod,
            zone_timestep_minutes: 60,
            system_timestep_minutes: 60,
            warmup_days: 7,
            run_period_year: 2026,
            run_period_start_month: 1,
            run_period_start_day: 1,
            run_period_end_month: 12,
            run_period_end_day: 31,
            tolerances: ConvergenceTolerances::default(),
            schedules: ScheduleSet::default(),
            weather: None,
        }
    }
}
// #endregion 🔖️Config

// #region 🔖️DeliveredEnergy
/// ⚡️ Mean powers of one hour. `heating_w` and `cooling_w` are all heat delivered to zones, the `equipment_` pair the
/// part delivered by modelled zone equipment; every other field is energy purchased, generated or stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct DeliveredEnergy {
    pub heating_w: f64,
    pub cooling_w: f64,
    pub equipment_heating_w: f64,
    pub equipment_cooling_w: f64,
    pub fan_w: f64,
    pub pump_w: f64,
    pub heating_electric_w: f64,
    pub cooling_electric_w: f64,
    pub heating_gas_w: f64,
    pub pv_generation_w: f64,
    pub battery_charge_w: f64,
    pub battery_discharge_w: f64,
    /// 🌡️ Electricity lost in charging and discharging.
    pub battery_loss_w: f64,
    /// 🔋️ Change of the energy stored in the batteries, negative while they give up more than they take.
    pub battery_stored_w: f64,
    pub grid_import_w: f64,
    pub grid_export_w: f64,
    pub shw_electric_w: f64,
    pub refrigeration_w: f64,
    pub water_pump_w: f64,
}

impl DeliveredEnergy {
    /// 🧾️ What the building-level systems bought.
    pub fn facility_purchases(&self) -> [(Carrier, EndUse, f64); 3] {
        [(Carrier::Electricity, EndUse::Pumps, self.pump_w + self.water_pump_w), (Carrier::Electricity, EndUse::WaterSystems, self.shw_electric_w), (Carrier::Electricity, EndUse::Refrigeration, self.refrigeration_w)]
    }

    pub(super) fn scaled(&self, factor: f64) -> Self {
        Self {
            heating_w: self.heating_w * factor,
            cooling_w: self.cooling_w * factor,
            equipment_heating_w: self.equipment_heating_w * factor,
            equipment_cooling_w: self.equipment_cooling_w * factor,
            fan_w: self.fan_w * factor,
            pump_w: self.pump_w * factor,
            heating_electric_w: self.heating_electric_w * factor,
            cooling_electric_w: self.cooling_electric_w * factor,
            heating_gas_w: self.heating_gas_w * factor,
            pv_generation_w: self.pv_generation_w * factor,
            battery_charge_w: self.battery_charge_w * factor,
            battery_discharge_w: self.battery_discharge_w * factor,
            battery_loss_w: self.battery_loss_w * factor,
            battery_stored_w: self.battery_stored_w * factor,
            grid_import_w: self.grid_import_w * factor,
            grid_export_w: self.grid_export_w * factor,
            shw_electric_w: self.shw_electric_w * factor,
            refrigeration_w: self.refrigeration_w * factor,
            water_pump_w: self.water_pump_w * factor,
        }
    }
}
// #endregion 🔖️DeliveredEnergy

// #region 🔖️State
/// 🔄️ Per-zone simulation state. `mean_air_temp_c` and `delivered` are the averages over the last
/// completed hour; `air` is the state after the last heat-balance step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ZoneState {
    pub air: ZoneAirState,
    pub mean_air_temp_c: f64,
    pub mean_radiant_temp_c: f64,
    pub heating_demand_w: f64,
    pub cooling_demand_w: f64,
    pub unmet_heating_w: f64,
    pub unmet_cooling_w: f64,
    pub delivered: DeliveredEnergy,
    pub lighting_w: f64,
    pub equipment_w: f64,
    pub internal_gains_w: f64,
    pub convective_gains_w: f64,
    pub hour_temperature_sum_c: f64,
    pub hour_delivered: DeliveredEnergy,
    pub hour_steps: u32,
    /// 🎚️ The thermostat setpoints of the last solved timestep, `None` without a thermostat.
    pub heating_setpoint_c: Option<f64>,
    pub cooling_setpoint_c: Option<f64>,
    pub free_conductance_w_k: f64,
    pub previous_supply_w: f64,
}

impl ZoneState {
    /// 🧾️ Everything the zone bought in the completed hour, before the zone multiplier. The ledger books and the
    /// electrical balance sums exactly this list, together with [`DeliveredEnergy::facility_purchases`].
    pub fn purchases(&self) -> [(Carrier, EndUse, f64); 6] {
        [
            (Carrier::Electricity, EndUse::InteriorLighting, self.lighting_w),
            (Carrier::Electricity, EndUse::InteriorEquipment, self.equipment_w),
            (Carrier::Electricity, EndUse::Fans, self.delivered.fan_w),
            (Carrier::Electricity, EndUse::Heating, self.delivered.heating_electric_w),
            (Carrier::NaturalGas, EndUse::Heating, self.delivered.heating_gas_w),
            (Carrier::Electricity, EndUse::Cooling, self.delivered.cooling_electric_w),
        ]
    }

    pub fn new(temp_c: f64, humidity_ratio: f64) -> Self {
        Self {
            air: ZoneAirState::new(temp_c, humidity_ratio),
            mean_air_temp_c: temp_c,
            mean_radiant_temp_c: temp_c,
            heating_demand_w: 0.0,
            cooling_demand_w: 0.0,
            unmet_heating_w: 0.0,
            unmet_cooling_w: 0.0,
            delivered: DeliveredEnergy::default(),
            lighting_w: 0.0,
            equipment_w: 0.0,
            internal_gains_w: 0.0,
            convective_gains_w: 0.0,
            hour_temperature_sum_c: 0.0,
            heating_setpoint_c: None,
            cooling_setpoint_c: None,
            free_conductance_w_k: 0.0,
            previous_supply_w: 0.0,
            hour_delivered: DeliveredEnergy::default(),
            hour_steps: 0,
        }
    }
}

/// 🧱️ Node temperatures of an opaque surface, outside face first, and its last room-side film.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct SurfaceState {
    pub temperatures_c: Vec<f64>,
    pub inside_convection_w_m2k: f64,
}

impl SurfaceState {
    /// 🧱️ Inside-face temperature.
    pub fn inside_temp_c(&self) -> f64 {
        self.temperatures_c.last().copied().unwrap_or(0.0)
    }
}

/// 🪟️ Glazing face temperatures of a window, outside face first.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct WindowState {
    pub face_temperatures_c: [f64; 2 * MAX_PANES],
    pub inside_convection_w_m2k: f64,
}

/// 🧮️ Reserved scratch of the zone heat-balance solver, sized once for the largest enclosure.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct SolverWorkspace {
    pub faces: usize,
    pub nodes: usize,
    pub matrix: Vec<f64>,
    pub scratch: Vec<f64>,
    pub rhs: Vec<f64>,
    pub solution: Vec<f64>,
    pub inside_absorbed_w_m2: Vec<f64>,
    pub pane_absorbed_w_m2: Vec<f64>,
    pub inside_convection_w_m2k: Vec<f64>,
    pub reduction: Vec<f64>,
    pub chain_a: Vec<f64>,
    pub chain_b: Vec<f64>,
}

impl SolverWorkspace {
    /// 🧮️ Reserves every buffer for enclosures of up to `faces` faces and chains of `nodes` nodes.
    pub fn reserve(&mut self, faces: usize, nodes: usize) -> Result<(), Error> {
        let order = faces + 1;
        let reject = || Error::severe("energy heat-balance workspace backing rejected");
        let exact = faces.min(precompute::EXACT_ENCLOSURE_FACES) + 1;
        for (buffer, length) in [
            (&mut self.matrix, exact * exact),
            (&mut self.scratch, exact * exact),
            (&mut self.rhs, order),
            (&mut self.solution, order),
            (&mut self.inside_absorbed_w_m2, faces),
            (&mut self.pane_absorbed_w_m2, faces * MAX_PANES),
            (&mut self.inside_convection_w_m2k, faces),
            (&mut self.reduction, faces * 3),
            (&mut self.chain_a, faces * nodes.max(2 * MAX_PANES)),
            (&mut self.chain_b, faces * nodes.max(2 * MAX_PANES)),
        ] {
            buffer.try_reserve_exact(length).map_err(|_| reject())?;
            buffer.resize(length, 0.0);
        }
        self.faces = faces;
        self.nodes = nodes.max(2 * MAX_PANES);
        Ok(())
    }
}

/// 🔄️ Full simulation state.
#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct SimulationModel {
    pub zones: FixedTable<EntityId, ZoneState>,
    pub surfaces: FixedTable<EntityId, SurfaceState>,
    pub windows: FixedTable<EntityId, WindowState>,
    pub solver: SolverWorkspace,
    /// 🧱️ Per-surface energy integrated over the RUN period only — every accumulate site is gated on
    /// `warmup_complete`, so the warmup days never contribute.
    pub per_surface: results::SurfaceEnergyTable,
    pub warmup_complete: bool,
    pub hour: u32,
    pub delivered_total: DeliveredEnergy,
    pub(crate) battery_soc: Vec<f64>,
    pub(crate) plant_supply_c: f64,
}

impl SimulationModel {
    /// 🔋️ One state of charge per battery, each starting half full.
    pub fn admit_batteries(&mut self, batteries: usize) -> Result<(), std::collections::TryReserveError> {
        self.battery_soc.try_reserve_exact(batteries.saturating_sub(self.battery_soc.len()))?;
        self.battery_soc.resize(batteries, 0.5);
        Ok(())
    }
}

impl Default for SimulationModel {
    fn default() -> Self {
        Self {
            zones: FixedTable::default(),
            surfaces: FixedTable::default(),
            windows: FixedTable::default(),
            solver: SolverWorkspace::default(),
            per_surface: results::SurfaceEnergyTable::default(),
            warmup_complete: false,
            hour: 0,
            delivered_total: DeliveredEnergy::default(),
            battery_soc: Vec::new(),
            plant_supply_c: 55.0,
        }
    }
}
// #endregion 🔖️State
