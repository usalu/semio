//! 🏭️ The zone commit and the bounded plant, hot water, refrigeration, water, PV and electrical balance stages, in that order:
//! every purchase of the hour is known before the batteries are dispatched.

use super::*;

// #region 🔖️TimestepJob
impl TimestepWork {
    pub(super) fn step_zone_commit(&mut self, pre: &PrecomputedModel, state: &mut SimulationModel) {
        let Some(zone_id) = pre.zone_order.get(self.zone_cursor).copied() else {
            self.secondary_cursor = 0;
            self.stage = TimestepStage::SecondaryPlant;
            return;
        };
        if let Some(zone_state) = state.zones.get_mut(&zone_id) {
            let steps = zone_state.hour_steps.max(1) as f64;
            zone_state.mean_air_temp_c = if zone_state.hour_steps == 0 { zone_state.air.temp_c } else { zone_state.hour_temperature_sum_c / steps };
            zone_state.delivered = zone_state.hour_delivered.scaled(1.0 / steps);
            zone_state.hour_temperature_sum_c = 0.0;
            zone_state.hour_delivered = DeliveredEnergy::default();
            zone_state.hour_steps = 0;
            let delivered = zone_state.delivered;
            state.delivered_total = accumulate_delivered(&state.delivered_total, &delivered);
        }
        self.zone_cursor += 1;
    }

    pub(super) fn step_plant_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) -> Result<(), TimestepFault> {
        let Some(plant) = model.plant_loops.get(self.secondary_cursor) else {
            self.secondary_cursor = 0;
            self.plant_work = None;
            self.stage = TimestepStage::SecondaryServiceHotWater;
            return Ok(());
        };
        let work = self.plant_work.get_or_insert(PlantWork { plant_index: self.secondary_cursor, stage: PlantStage::ReduceZoneLoad, zone_cursor: 0, equipment_cursor: 0, total_load_w: 0.0, remaining_load_w: 0.0, first_load_w: 0.0 });
        match work.stage {
            PlantStage::ReduceZoneLoad => {
                if let Some(zone_id) = pre.zone_order.get(work.zone_cursor) {
                    if let Some(zone) = state.zones.get(zone_id) {
                        work.total_load_w += zone.heating_demand_w + zone.cooling_demand_w;
                    }
                    work.zone_cursor += 1;
                } else {
                    work.remaining_load_w = work.total_load_w;
                    work.stage = PlantStage::BuildPriority;
                }
            }
            PlantStage::BuildPriority => {
                if work.equipment_cursor < plant.equipment_ids.len() {
                    work.equipment_cursor += 1;
                } else {
                    work.equipment_cursor = 0;
                    work.stage = PlantStage::Dispatch;
                }
            }
            PlantStage::Dispatch => {
                if plant.equipment_ids.get(work.equipment_cursor).is_some() {
                    let load = if work.remaining_load_w.is_nan() { 100_000.0 } else { work.remaining_load_w.clamp(0.0, 100_000.0) };
                    if work.equipment_cursor == 0 {
                        work.first_load_w = load;
                    }
                    work.remaining_load_w -= load;
                    work.equipment_cursor += 1;
                } else {
                    work.stage = PlantStage::Simulate;
                }
            }
            PlantStage::Simulate => {
                let pump = Pump { design_head_pa: 200_000.0, design_flow_kg_s: plant.design_flow_kg_s, motor_efficiency: 0.85, part_load_curve: PerformanceCurve::Constant(1.0) };
                let loop_simulation =
                    PlantLoopSimulation { supply: PlantStream::new(plant.supply_temperature_c, plant.design_flow_kg_s), return_stream: PlantStream::new(plant.return_temperature_c, plant.design_flow_kg_s), pump, glycol_fraction: 0.0 };
                let output = loop_simulation.simulate_water_checked(work.first_load_w).map_err(|_| TimestepFault::PlantFluid { entity: plant.id.0 })?;
                state.delivered_total.pump_w += output.electrical_power_w;
                state.plant_supply_c = output.outlet.temperature_c;
                self.secondary_cursor += 1;
                self.plant_work = None;
            }
        }
        Ok(())
    }

    pub(super) fn step_pv(&mut self, model: &Model, state: &mut SimulationModel) {
        let Some(pv) = model.pv_systems.get(self.secondary_cursor) else {
            state.delivered_total.pv_generation_w += self.pv_generation_w;
            self.secondary_cursor = 0;
            self.stage = TimestepStage::SecondaryBattery;
            return;
        };
        self.secondary_cursor += 1;
        let system =
            PvSystem { dc_capacity_w: pv.dc_capacity_w, module_efficiency: pv.module_efficiency, area_m2: pv.area_m2, inverter_efficiency: pv.inverter_efficiency, temperature_coefficient: pv.temperature_coefficient,
            faiman_heat_loss_constant_w_m2k: pv.faiman_heat_loss_constant_w_m2k,
            faiman_heat_loss_wind_w_s_m3k: pv.faiman_heat_loss_wind_w_s_m3k,
            mounting: pv.mounting, tilt_deg: pv.tilt_deg, azimuth_deg: pv.azimuth_deg };
        let(altitude,azimuth)=(self.sun_alt.to_radians(),self.sun_az.to_radians());
        let weather=&self.weather.current;
        let sky=SkyState::new([altitude.cos()*azimuth.sin(),altitude.cos()*azimuth.cos(),altitude.sin()],weather.direct_normal_irradiance_w_m2,weather.diffuse_horizontal_irradiance_w_m2,model.site.elevation_m,GROUND_REFLECTANCE);
        let plane_irradiance=system.incident_irradiance(&sky).total_w_m2();
        self.pv_generation_w+=system.simulate(plane_irradiance,system.cell_temperature_c(plane_irradiance,weather.dry_bulb_c,weather.wind_speed_m_s));
    }

    /// 🔋️ Building load minus generation from the same purchases the ledger books, then one battery per call against
    /// what is left, then the grid exchange. Battery flows never enter the load of their own hour.
    pub(super) fn step_battery_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) {
        let work = self.battery_work.get_or_insert(BatteryWork { zone_cursor: 0, net_load_w: 0.0 });
        if let Some(zone_id) = pre.zone_order.get(work.zone_cursor) {
            if let Some(zone) = state.zones.get(zone_id) {
                let multiplier = model.zones.iter().find(|candidate| candidate.id == *zone_id).map_or(1, |candidate| candidate.multiplier.max(1));
                work.net_load_w += f64::from(multiplier) * electricity_w(&zone.purchases());
            }
            work.zone_cursor += 1;
            return;
        }
        if work.zone_cursor == pre.zone_order.len() {
            work.net_load_w += electricity_w(&state.delivered_total.facility_purchases()) - state.delivered_total.pv_generation_w;
            work.zone_cursor += 1;
            return;
        }
        if let (Some(battery), Some(soc)) = (model.battery_storage.get(self.secondary_cursor), state.battery_soc.get_mut(self.secondary_cursor)) {
            if battery.capacity_kwh > 0.0 {
                let storage = Battery {
                    capacity_kwh: battery.capacity_kwh,
                    max_charge_w: battery.max_charge_w.max(0.0),
                    max_discharge_w: battery.max_discharge_w.max(0.0),
                    round_trip_efficiency: battery.round_trip_efficiency.clamp(f64::EPSILON, 1.0),
                    min_soc: 0.0,
                    max_soc: 1.0,
                    state_of_charge: *soc,
                };
                let (power_w, soc_after) = storage.simulate(-work.net_load_w, 3600.0);
                let stored_w = (soc_after - *soc) * battery.capacity_kwh * 1000.0;
                *soc = soc_after;
                state.delivered_total.battery_stored_w += stored_w;
                state.delivered_total.battery_loss_w += power_w - stored_w;
                work.net_load_w += power_w;
                state.delivered_total.battery_charge_w += power_w.max(0.0);
                state.delivered_total.battery_discharge_w += (-power_w).max(0.0);
            }
            self.secondary_cursor += 1;
            return;
        }
        state.delivered_total.grid_import_w = work.net_load_w.max(0.0);
        state.delivered_total.grid_export_w = (-work.net_load_w).max(0.0);
        self.secondary_cursor = 0;
        self.battery_work = None;
        state.hour = self.hour as u32;
        self.stage = TimestepStage::Complete;
    }

    pub(super) fn step_service_hot_water(&mut self, model: &Model, config: &SimulationConfig, state: &mut SimulationModel) {
        let Some(system) = model.shw_systems.get(self.secondary_cursor) else {
            self.secondary_cursor = 0;
            self.stage = TimestepStage::SecondaryRefrigeration;
            return;
        };
        let Some(schedule) = schedule_lookup_step(&mut self.schedule_lookup, &config.schedules, system.schedule_id, &self.context) else {
            return;
        };
        self.secondary_cursor += 1;
        state.delivered_total.shw_electric_w += system.heater_capacity_w * schedule * 0.3;
    }

    pub(super) fn step_refrigeration(&mut self, model: &Model, config: &SimulationConfig, state: &mut SimulationModel) {
        let Some(system) = model.refrigeration_systems.get(self.secondary_cursor) else {
            self.secondary_cursor = 0;
            self.stage = TimestepStage::SecondaryWater;
            return;
        };
        let Some(schedule) = schedule_lookup_step(&mut self.schedule_lookup, &config.schedules, system.defrost_schedule_id, &self.context) else {
            return;
        };
        self.secondary_cursor += 1;
        state.delivered_total.refrigeration_w += system.design_load_w * schedule;
    }

    pub(super) fn step_water(&mut self, model: &Model, config: &SimulationConfig, state: &mut SimulationModel) {
        let Some(system) = model.water_systems.get(self.secondary_cursor) else {
            self.secondary_cursor = 0;
            self.stage = TimestepStage::SecondaryPv;
            return;
        };
        let Some(schedule) = schedule_lookup_step(&mut self.schedule_lookup, &config.schedules, system.schedule_id, &self.context) else {
            return;
        };
        self.secondary_cursor += 1;
        state.delivered_total.water_pump_w += system.peak_flow_l_s * 1000.0 * schedule * 50.0;
    }
}

// #endregion 🔖️TimestepJob
