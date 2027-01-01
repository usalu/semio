//! 🔍️ Job authority pipeline steps: validation, finalization, zone and facility aggregation, result build and encoded output.

use super::*;

impl EnergyJobAuthority {
    pub(super) fn fault() -> EnergyRun {
        EnergyRun::Fault
    }

    pub(super) fn begin_fault(&mut self) -> EnergyRun {
        if self.start_wire(EnergyWireKind::Fault, 0, JobPayloadStream::Fault).is_ok() {
            EnergyRun::Yield
        } else {
            Self::fault()
        }
    }

    /// 🚫️ The rule that refused this run's model and the object that broke it, once validation has found one.
    pub fn refusal(&self) -> Option<model::ModelRefusal> {
        model::ModelRule::from_code(self.validation.fatal_code).map(|rule| model::ModelRefusal { rule, entity: self.validation.fatal_entity })
    }

    pub(super) fn step_validation(&mut self) -> bool {
        let work = &mut self.validation;
        match work.stage {
            ValidationStage::ReserveZones => {
                if work.zone_ids.admit(self.model.zones.len()).is_err() {
                    work.refuse(model::ModelRule::CapacityExceeded, 0);
                }
                advance_validation(work, ValidationStage::ReserveMaterials);
            }
            ValidationStage::ReserveMaterials => {
                if work.material_ids.admit(self.model.materials.len() + self.model.glazing_materials.len() + self.model.gas_materials.len()).is_err() {
                    work.refuse(model::ModelRule::CapacityExceeded, 0);
                }
                advance_validation(work, ValidationStage::ReserveConstructions);
            }
            ValidationStage::ReserveConstructions => {
                if work.construction_ids.admit(self.model.constructions.len()).is_err() {
                    work.refuse(model::ModelRule::CapacityExceeded, 0);
                }
                advance_validation(work, ValidationStage::ReserveSurfaces);
            }
            ValidationStage::ReserveSurfaces => {
                if work.surface_areas.admit(self.model.surfaces.len()).is_err() {
                    work.refuse(model::ModelRule::CapacityExceeded, 0);
                }
                advance_validation(work, ValidationStage::IndexZones);
            }
            ValidationStage::IndexZones => {
                if let Some(zone) = self.model.zones.get(work.cursor) {
                    match work.zone_ids.insert(zone.id, ()) {
                        Ok(None) => {}
                        Ok(Some(_)) => work.refuse(model::ModelRule::DuplicateZone, zone.id.0),
                        Err(_) => work.refuse(model::ModelRule::CapacityExceeded, 0),
                    }
                    work.cursor += 1;
                } else {
                    if work.zone_ids.is_empty() {
                        work.refuse(model::ModelRule::NoZones, 0);
                    }
                    advance_validation(work, ValidationStage::IndexMaterials);
                }
            }
            ValidationStage::IndexMaterials => {
                let materials = self.model.materials.len();
                let glazing = self.model.glazing_materials.len();
                let layer = self.model.materials.get(work.cursor).map(|material| material.id).or_else(|| work.cursor.checked_sub(materials).and_then(|index| self.model.glazing_materials.get(index)).map(|material| material.id)).or_else(|| work.cursor.checked_sub(materials + glazing).and_then(|index| self.model.gas_materials.get(index)).map(|material| material.id));
                if let Some(layer_id) = layer {
                    match work.material_ids.insert(layer_id, ()) {
                        Ok(None) => {}
                        Ok(Some(_)) => work.refuse(model::ModelRule::DuplicateMaterial, layer_id.0),
                        Err(_) => work.refuse(model::ModelRule::CapacityExceeded, 0),
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::IndexConstructions);
                }
            }
            ValidationStage::IndexConstructions => {
                if let Some(construction) = self.model.constructions.get(work.cursor) {
                    match work.construction_ids.insert(construction.id, ()) {
                        Ok(None) => {}
                        Ok(Some(_)) => work.refuse(model::ModelRule::DuplicateConstruction, construction.id.0),
                        Err(_) => work.refuse(model::ModelRule::CapacityExceeded, 0),
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::IndexSurfaces);
                }
            }
            ValidationStage::IndexSurfaces => {
                if let Some(surface) = self.model.surfaces.get(work.cursor) {
                    match work.surface_areas.insert(surface.id, 0.0) {
                        Ok(None) => {}
                        Ok(Some(_)) => work.refuse(model::ModelRule::DuplicateSurface, surface.id.0),
                        Err(_) => work.refuse(model::ModelRule::CapacityExceeded, 0),
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::CheckZones);
                }
            }
            ValidationStage::CheckZones => {
                if let Some(zone) = self.model.zones.get(work.cursor) {
                    if !zone.has_positive_volume() {
                        work.refuse(model::ModelRule::ZoneVolume, zone.id.0);
                    } else if self.model.zones[..work.cursor].iter().any(|other| other.name == zone.name) {
                        work.refuse(model::ModelRule::DuplicateZoneName, zone.id.0);
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::CheckMaterials);
                }
            }
            ValidationStage::CheckMaterials => {
                let materials = self.model.materials.len();
                let glazing = self.model.glazing_materials.len();
                if let Some(material) = self.model.materials.get(work.cursor) {
                    if !material.has_valid_properties() {
                        work.refuse(model::ModelRule::MaterialProperties, material.id.0);
                    }
                    work.cursor += 1;
                } else if let Some(pane) = self.model.glazing_materials.get(work.cursor - materials) {
                    if !pane.has_valid_properties() {
                        work.refuse(model::ModelRule::GlazingProperties, pane.id.0);
                    }
                    work.cursor += 1;
                } else if let Some(gas) = self.model.gas_materials.get(work.cursor - materials - glazing) {
                    if !gas.has_valid_properties() {
                        work.refuse(model::ModelRule::GasProperties, gas.id.0);
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::CheckConstructions);
                }
            }
            ValidationStage::CheckConstructions => {
                if let Some(construction) = self.model.constructions.get(work.cursor) {
                    if construction.layer_material_ids.is_empty() {
                        work.refuse(model::ModelRule::ConstructionEmpty, construction.id.0);
                        work.cursor += 1;
                    } else {
                        work.stage = ValidationStage::CheckConstructionLayers;
                        work.child_cursor = 0;
                    }
                } else {
                    advance_validation(work, ValidationStage::CheckSurfaces);
                }
            }
            ValidationStage::CheckConstructionLayers => {
                let construction = &self.model.constructions[work.cursor];
                if let Some(material_id) = construction.layer_material_ids.get(work.child_cursor) {
                    if !work.material_ids.contains_key(material_id) {
                        work.refuse(model::ModelRule::ConstructionUnknownLayer, construction.id.0);
                    }
                    work.child_cursor += 1;
                } else {
                    if !self.model.glazing_stack_is_valid(construction) {
                        work.refuse(model::ModelRule::GlazingStack, construction.id.0);
                    }
                    work.cursor += 1;
                    work.child_cursor = 0;
                    work.stage = ValidationStage::CheckConstructions;
                }
            }
            ValidationStage::CheckSurfaces => {
                if let Some(surface) = self.model.surfaces.get(work.cursor) {
                    if !work.zone_ids.contains_key(&surface.zone_id) || !work.construction_ids.contains_key(&surface.construction_id) {
                        work.refuse(model::ModelRule::SurfaceInvalid, surface.id.0);
                        return false;
                    }
                    let area = match work.surface_ring.step(&surface.vertices_m) {
                        SurfaceRingStep::Pending => return false,
                        SurfaceRingStep::Refused => {
                            work.refuse(model::ModelRule::SurfaceInvalid, surface.id.0);
                            return false;
                        }
                        SurfaceRingStep::Measured(area) => area,
                    };
                    work.surface_ring = SurfaceRingCheck::default();
                    let Some(measured) = work.surface_areas.get_mut(&surface.id) else {
                        work.refuse(model::ModelRule::SurfaceInvalid, surface.id.0);
                        return false;
                    };
                    *measured = area;
                    if let model::OutsideBoundary::Interzone(other) = surface.outside_boundary_condition {
                        if !work.surface_areas.contains_key(&other) {
                            work.refuse(model::ModelRule::InterzoneMissing, surface.id.0);
                        }
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::ReserveFenestrations);
                }
            }
            ValidationStage::ReserveFenestrations => {
                if work.window_areas.admit(self.model.fenestrations.len()).is_err() {
                    work.refuse(model::ModelRule::CapacityExceeded, 0);
                }
                advance_validation(work, ValidationStage::CheckFenestrations);
            }
            ValidationStage::CheckFenestrations => {
                if let Some(window) = self.model.fenestrations.get(work.cursor) {
                    if work.surface_ring.turns == 0 {
                        let refusal = if !work.surface_areas.contains_key(&window.surface_id) {
                            Some(model::ModelRule::FenestrationHost)
                        } else if window.glazing_construction_id.is_some_and(|glazing| !work.construction_ids.contains_key(&glazing)) {
                            Some(model::ModelRule::FenestrationGlazing)
                        } else if !window.has_valid_properties() {
                            Some(model::ModelRule::FenestrationProperties)
                        } else if !window.vertices_m.is_empty() && self.model.surfaces.iter().find(|host| host.id == window.surface_id).is_none_or(|host| !window.polygon_fits(host)) {
                            Some(model::ModelRule::FenestrationPolygon)
                        } else {
                            None
                        };
                        if let Some(rule) = refusal {
                            work.refuse(rule, window.id.0);
                            return false;
                        }
                    }
                    let area = if window.vertices_m.is_empty() {
                        window.area_m2
                    } else {
                        match work.surface_ring.step(&window.vertices_m) {
                            SurfaceRingStep::Pending => return false,
                            SurfaceRingStep::Measured(area) => area,
                            SurfaceRingStep::Refused => {
                                work.refuse(model::ModelRule::FenestrationPolygon, window.id.0);
                                return false;
                            }
                        }
                    };
                    if !window.vertices_m.is_empty() {
                        let Some(host) = self.model.surfaces.get(work.child_cursor) else {
                            work.refuse(model::ModelRule::FenestrationHost, window.id.0);
                            return false;
                        };
                        if host.id != window.surface_id {
                            work.child_cursor += 1;
                            return false;
                        }
                        match work.surface_ring.contains(&host.vertices_m, &window.vertices_m) {
                            None => return false,
                            Some(false) => {
                                work.refuse(model::ModelRule::FenestrationOutsideHost, window.id.0);
                                return false;
                            }
                            Some(true) => {}
                        }
                    }
                    work.surface_ring = SurfaceRingCheck::default();
                    work.child_cursor = 0;
                    match work.window_areas.insert(window.id, area) {
                        Ok(None) => {}
                        Ok(Some(_)) => work.refuse(model::ModelRule::FenestrationProperties, window.id.0),
                        Err(_) => work.refuse(model::ModelRule::CapacityExceeded, window.id.0),
                    }
                    work.cursor += 1;
                } else {
                    advance_validation(work, ValidationStage::CheckZoneReferences);
                }
            }
            ValidationStage::CheckZoneReferences => {
                let model = &self.model;
                let cursor = work.cursor;
                let row = match work.zone_reference_family {
                    0 => model.thermostats.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [Some(row.heating_setpoint_schedule_id), Some(row.cooling_setpoint_schedule_id)])),
                    1 => model.humidistats.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [None, None])),
                    2 => model.ideal_loads.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [None, None])),
                    3 => model.zone_equipment.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [None, None])),
                    4 => model.mechanical_ventilations.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [Some(row.schedule_id), None])),
                    5 => model.daylight_zones.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [None, None])),
                    6 => model.people.get(cursor).map(|row| (row.id.0, None, [Some(row.schedule_id), Some(row.activity_schedule_id)])),
                    7 => model.lighting.get(cursor).map(|row| (row.id.0, None, [Some(row.schedule_id), None])),
                    8 => model.equipment.get(cursor).map(|row| (row.id.0, None, [Some(row.schedule_id), None])),
                    9 => model.infiltrations.get(cursor).map(|row| (row.id.0, None, [Some(row.schedule_id), None])),
                    10 => model.spaces.get(cursor).map(|row| (row.id.0, Some(row.zone_id), [None, None])),
                    11 => model.air_loops.get(cursor).map(|row| (row.id.0, row.terminal_zone_ids.iter().copied().find(|zone| !work.zone_ids.contains_key(zone)), [None, None])),
                    _ => None,
                };
                if let Some((owner, zone_id, schedules)) = row {
                    if zone_id.is_some_and(|zone_id| !work.zone_ids.contains_key(&zone_id)) {
                        work.refuse(model::ModelRule::ZoneReference, owner);
                    } else if schedules.into_iter().flatten().any(|id| !self.config.schedules.contains(id) && !self.model.schedules.contains(id)) {
                        work.refuse(model::ModelRule::ScheduleReference, owner);
                    }
                    work.cursor += 1;
                } else if work.zone_reference_family < 11 {
                    work.zone_reference_family += 1;
                    work.cursor = 0;
                } else {
                    advance_validation(work, ValidationStage::CheckPvThermal);
                }
            }
            ValidationStage::CheckPvThermal => {
                if let Some(pv) = self.model.pv_systems.get(work.cursor) {
                    if !pv.thermal_parameters_valid() { work.refuse(model::ModelRule::PvThermal, pv.id.0); }
                    work.cursor += 1;
                } else { advance_validation(work, ValidationStage::Complete); }
            }
            ValidationStage::Complete => return true,
        }
        false
    }

    pub(super) fn step_finalization(&mut self) -> bool {
        let work = &mut self.finalization;
        match work.stage {
            FinalizationStage::MeterTotals => {
                if let Some(figures) = self.ledger.as_ref().and_then(|ledger| LedgerFigures::read(&ledger.bytes())) {
                    work.electricity_kwh = figures.carrier(Carrier::Electricity).annual_kwh();
                    work.gas_kwh = figures.carrier(Carrier::NaturalGas).annual_kwh();
                    work.district_heating_kwh = figures.carrier(Carrier::DistrictHeating).annual_kwh();
                    work.district_cooling_kwh = figures.carrier(Carrier::DistrictCooling).annual_kwh();
                    work.other_fuel_kwh = figures.carrier(Carrier::OtherFuel).annual_kwh();
                    work.ideal_heating_kwh = figures.carrier(Carrier::IdealHeating).annual_kwh();
                    work.ideal_cooling_kwh = figures.carrier(Carrier::IdealCooling).annual_kwh();
                    work.floor_area_m2 = figures.floor_area_m2();
                    work.resilience.unmet_heating_hours = figures.zones.iter().map(|zone| zone.unmet_heating_hours).sum();
                    work.resilience.unmet_cooling_hours = figures.zones.iter().map(|zone| zone.unmet_cooling_hours).sum();
                }
                advance_finalization(work, FinalizationStage::FloorArea);
            }
            FinalizationStage::FloorArea => {
                advance_finalization(work, FinalizationStage::HistoryResilience);
            }
            FinalizationStage::HistoryResilience => {
                if let Some(temperature) = self.zone_temperature_history.get(work.cursor).copied() {
                    if temperature > 32.0 {
                        work.resilience.hours_above_heat_index_32c += 1;
                    }
                    if temperature < 10.0 {
                        work.resilience.hours_below_10c += 1;
                    }
                    work.cursor += 1;
                } else {
                    advance_finalization(work, FinalizationStage::SummaryElectricity);
                }
            }
            FinalizationStage::SummaryElectricity => {
                let value = work.electricity_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Electricity", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryGas);
                }
            }
            FinalizationStage::SummaryGas => {
                let value = work.gas_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Natural Gas", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryDistrictHeating);
                }
            }
            FinalizationStage::SummaryDistrictHeating => {
                let value = work.district_heating_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "District Heating", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryDistrictCooling);
                }
            }
            FinalizationStage::SummaryDistrictCooling => {
                let value = work.district_cooling_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "District Cooling", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryOtherFuel);
                }
            }
            FinalizationStage::SummaryOtherFuel => {
                let value = work.other_fuel_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Other Fuel", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryIdealHeating);
                }
            }
            FinalizationStage::SummaryIdealHeating => {
                let value = work.ideal_heating_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Ideal Loads Heating", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryIdealCooling);
                }
            }
            FinalizationStage::SummaryIdealCooling => {
                let value = work.ideal_cooling_kwh;
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Ideal Loads Cooling", value, "kWh") {
                    advance_finalization(work, FinalizationStage::SummaryEui);
                }
            }
            FinalizationStage::SummaryEui => {
                let value = per_area(site_kwh(work), work.floor_area_m2);
                if build_summary_row_step(work, &mut self.final_summaries, self.result_backing.summary_slots, "Site Energy Use Intensity", value, "kWh/m²") {
                    advance_finalization(work, FinalizationStage::Resilience);
                }
            }
            FinalizationStage::Resilience => {
                self.final_resilience = Some(work.resilience.clone());
                advance_finalization(work, FinalizationStage::Complete);
            }
            FinalizationStage::Complete => return true,
        }
        false
    }

    pub(super) fn step_aggregate_zone(&mut self) -> bool {
        let Some(zone) = self.model.zones.get(self.aggregate_zone_cursor) else { return true };
        let Some(zone_state) = self.state.as_ref().and_then(|state| state.zones.get(&zone.id)) else { return true };
        let work = self.aggregate_zone_work.get_or_insert_with(AggregateZoneWork::new);
        match work.stage {
            AggregateZoneStage::Temperature | AggregateZoneStage::HeatingPower | AggregateZoneStage::CoolingPower => {
                let (offset, prefix, unit, value, next) = match work.stage {
                    AggregateZoneStage::Temperature => (0, "Zone Air Temperature [", Unit::Celsius, zone_state.mean_air_temp_c, AggregateZoneStage::HeatingPower),
                    AggregateZoneStage::HeatingPower => (1, "Zone Heating Power [", Unit::Watts, zone_state.delivered.heating_w, AggregateZoneStage::CoolingPower),
                    _ => (2, "Zone Cooling Power [", Unit::Watts, zone_state.delivered.cooling_w, AggregateZoneStage::Ledger),
                };
                if self.hour_index == 0 && work.phase == 0 {
                    if !copy_aggregate_names_step(work, [prefix, zone.name.as_str(), "]"]) {
                        return false;
                    }
                    work.phase = 1;
                } else if self.hour_index != 0 && work.phase == 0 {
                    work.phase = 4;
                }
                if work.phase == 1 {
                    if work.timestamps.try_reserve_exact(self.total_timesteps as usize).is_err() {
                        work.backing_rejected = true;
                        return false;
                    }
                    work.phase = 2;
                    return false;
                }
                if work.phase == 2 {
                    if work.values.try_reserve_exact(self.total_timesteps as usize).is_err() {
                        work.backing_rejected = true;
                        return false;
                    }
                    self.result_backing.samples_per_series = self.total_timesteps as usize;
                    work.phase = 3;
                    return false;
                }
                if work.phase == 3 {
                    if self.time_series.series.len() >= self.result_backing.series_slots {
                        work.backing_rejected = true;
                        return false;
                    }
                    let [map_key, series_key, order_key] = std::mem::replace(&mut work.names, std::array::from_fn(|_| String::new()));
                    if self
                        .time_series
                        .series
                        .insert_stable(
                            map_key,
                            TimeSeries { key: series_key, timestamps_hours: std::mem::take(&mut work.timestamps), values: std::mem::take(&mut work.values), unit, admitted_samples: self.result_backing.samples_per_series },
                        )
                        .is_err()
                    {
                        work.backing_rejected = true;
                        return false;
                    }
                    self.time_series_order.push(order_key);
                    work.phase = 4;
                    return false;
                }
                let series = self.time_series.series.get_index_mut(self.aggregate_zone_cursor * 3 + offset).expect("admitted zone series");
                if offset == 0 && self.zone_temperature_history.len() >= self.result_backing.history_slots {
                    work.backing_rejected = true;
                    return false;
                }
                if let Err(fault) = series.append_admitted(self.hour_index as f64, value) {
                    work.series_fault = Some(fault);
                    work.backing_rejected = true;
                    return false;
                }
                if offset == 0 { self.zone_temperature_history.push(zone_state.mean_air_temp_c); }
                work.advance(next);
            }
            AggregateZoneStage::Ledger => {
                if let Some(ledger) = self.ledger.as_mut() {
                    record_zone_hour(ledger, self.aggregate_zone_cursor, self.model.zones[self.aggregate_zone_cursor].multiplier, zone_state);
                }
                work.advance(AggregateZoneStage::Complete);
            }
            AggregateZoneStage::Complete => {
                self.aggregate_zone_work = None;
                return true;
            }
        }
        false
    }

    /// 📒️ Closes the run hour in the ledger, one bounded item per call: at each day's end the envelope
    /// totals face by face and zone by zone, then what the building-level systems bought and generated.
    pub(super) fn step_ledger_hour(&mut self) -> bool {
        let (Some(ledger), Some(state), Some(pre)) = (self.ledger.as_mut(), self.state.as_ref(), self.pre.as_ref()) else { return true };
        let day_closes = self.hour_index % 24 == 23 || self.hour_index + 1 >= self.total_timesteps;
        let faces = state.per_surface.len();
        let zones = self.model.zones.len();
        if day_closes && self.ledger_cursor < faces {
            if let Some((_, energy)) = state.per_surface.publication_entry(self.ledger_cursor) {
                ledger.record_face(self.ledger_cursor, [energy.conduction_loss_j, energy.conduction_gain_j, energy.solar_transmitted_j, energy.solar_absorbed_j]);
                let surface = match self.ledger_cursor.checked_sub(self.model.surfaces.len()) {
                    None => self.model.surfaces.get(self.ledger_cursor),
                    Some(window) => self.model.fenestrations.get(window).and_then(|window| pre.surface_indices.get(&window.surface_id)).and_then(|index| self.model.surfaces.get(*index)),
                };
                if let Some(zone) = surface.and_then(|surface| pre.zone_indices.get(&surface.zone_id)) {
                    ledger.add_envelope(*zone, energy.conduction_loss_j, energy.conduction_gain_j, energy.solar_transmitted_j);
                }
            }
            self.ledger_cursor += 1;
            return false;
        }
        if day_closes && self.ledger_cursor < faces + zones {
            ledger.commit_envelope(self.ledger_cursor - faces);
            self.ledger_cursor += 1;
            return false;
        }
        let delivered = state.delivered_total;
        for (carrier, end_use, watts) in delivered.facility_purchases() {
            ledger.book(carrier, end_use, watts);
        }
        ledger.book(Carrier::OnSiteGeneration, EndUse::Generators, delivered.pv_generation_w);
        for (flow, watts) in [
            (Flow::Import, delivered.grid_import_w),
            (Flow::Export, delivered.grid_export_w),
            (Flow::Charge, delivered.battery_charge_w),
            (Flow::Discharge, delivered.battery_discharge_w),
            (Flow::StorageLoss, delivered.battery_loss_w),
            (Flow::StoredChange, delivered.battery_stored_w),
        ] {
            ledger.record_flow(flow, watts);
        }
        ledger.end_hour();
        self.facility_electricity_j = ledger.facility_electricity_kwh() * 3_600_000.0;
        self.ledger_cursor = 0;
        true
    }

    /// 📐️ Writes one zone's design loads into the ledger per call; `true` once all are written.
    pub(super) fn step_zone_sizing(&mut self) -> bool {
        let (Some(ledger), Some(tables)) = (self.ledger.as_mut(), self.final_sizing.as_ref()) else { return true };
        let Some(sizing) = zone_sizing(tables, self.ledger_cursor) else {
            self.ledger_cursor = 0;
            return true;
        };
        ledger.record_sizing(self.ledger_cursor, sizing);
        self.ledger_cursor += 1;
        false
    }

    /// 📒️ Admits the run's ledger: zone floor areas from the precomputed geometry, the columns and series the
    /// model asks for and what the run will not take at face value.
    pub(super) fn admit_ledger(&mut self) -> bool {
        let Some(pre) = self.pre.as_ref() else { return false };
        let floor_areas: Vec<f64> = self.model.zones.iter().map(|zone| pre.zone_geometry.get(&zone.id).map_or(0.0, |geometry| geometry.floor_area_m2)).collect();
        let location = self.config.weather.as_ref().map_or("", |weather| weather.location.as_str());
        let start = (self.config.run_period_year, self.config.run_period_start_month, self.config.run_period_start_day);
        let mut plan = LedgerPlan::from_model(&self.model, &floor_areas, location, self.config.weather.is_none(), start, self.total_timesteps);
        plan.approximations = coverage_findings(&self.model).into_iter().map(|finding| Approximation::new(&finding.code, finding.level == CoverageLevel::Ignored, finding.entities)).collect();
        plan.sizing = Some(sizing_basis(&SizingConfig::default()));
        self.ledger = Ledger::admit(&plan);
        self.ledger.is_some()
    }

    pub(super) fn step_result_build(&mut self) -> Result<bool, Error> {
        match self.result_build.stage {
            ResultBuildStage::ModelName => {
                if copy_string_step(&mut self.result_build.model_name, &mut self.result_build.cursor, &mut self.result_build.reserved, &self.model.name)? {
                    advance_result_build(&mut self.result_build, ResultBuildStage::ModelVersion);
                }
            }
            ResultBuildStage::ModelVersion => {
                if copy_string_step(&mut self.result_build.model_version, &mut self.result_build.cursor, &mut self.result_build.reserved, &self.model.version)? {
                    advance_result_build(&mut self.result_build, ResultBuildStage::WeatherLocation);
                }
            }
            ResultBuildStage::WeatherLocation => {
                let source = self.config.weather.as_ref().map_or("synthetic", |weather| weather.location.as_str());
                if copy_string_step(&mut self.result_build.weather_location, &mut self.result_build.cursor, &mut self.result_build.reserved, source)? {
                    advance_result_build(&mut self.result_build, ResultBuildStage::Assemble);
                }
            }
            ResultBuildStage::Assemble => {
                self.result = Some(Results {
                    time_series: std::mem::take(&mut self.time_series),
                    ledger: self.ledger.take().map(Ledger::into_bytes).unwrap_or_default(),
                    summaries: std::mem::take(&mut self.final_summaries),
                    sizing: self.final_sizing.take().unwrap_or_default(),
                    resilience: self.final_resilience.take().unwrap_or_default(),
                    diagnostics: crate::kernel::coverage::coverage_diagnostics(&self.model),
                    per_surface: self.state.as_ref().map(|state| state.per_surface.summaries().collect()).unwrap_or_default(),
                    run_metadata: RunMetadata {
                        model_name: std::mem::take(&mut self.result_build.model_name),
                        model_version: std::mem::take(&mut self.result_build.model_version),
                        weather_location: std::mem::take(&mut self.result_build.weather_location),
                        timesteps: self.hour_index,
                        warmup_days: self.config.warmup_days,
                        elapsed_ms: self.started.elapsed().as_millis() as u64,
                    },
                });
                advance_result_build(&mut self.result_build, ResultBuildStage::Complete);
            }
            ResultBuildStage::Complete => return Ok(true),
        }
        Ok(false)
    }

    fn write_output_fragment(&mut self, context: &mut StepContext<'_>, fragment: &[u8]) -> Result<bool, OutputFault> {
        let rejected = |_: ()| OutputFault::BackingRejected;
        let builder = self.output_writer.as_mut().ok_or(OutputFault::BackingRejected)?;
        if builder.staged_page_len().is_none() {
            if builder.incoming_backing_identity().is_some() {
                let turn = builder.begin_staged_page_funded(context);
                energy_post(context, turn).map_err(rejected)?;
                return Ok(false);
            }
            let reservation = self.commit_reservation.as_mut().ok_or(OutputFault::BackingRejected)?;
            if self.commit_pages_mounted >= reservation.pages {
                return Err(OutputFault::BackingRejected);
            }
            let mut source = Some(reservation.take_source(self.commit_pages_mounted).ok_or(OutputFault::BackingRejected)?);
            let turn = builder.accept_original_page(&mut source, context);
            let posted = energy_post(context, turn);
            match source {
                Some(source) => reservation.restore_source(self.commit_pages_mounted, source),
                None => self.commit_pages_mounted += 1,
            }
            posted.map_err(rejected)?;
            return Ok(false);
        }
        if builder.staged_page_remaining() < fragment.len() {
            let turn = builder.commit_staged_page_funded(context);
            energy_post(context, turn).map_err(rejected)?;
            return Ok(false);
        }
        let turn = builder.write_staged_source_funded(context, fragment);
        if !energy_post(context, turn).map_err(rejected)? {
            return Ok(false);
        }
        self.commit_items_encoded = self.commit_items_encoded.checked_add(1).ok_or(OutputFault::BackingRejected)?;
        Ok(true)
    }

    pub(super) fn step_commit_census(&mut self, context: &mut StepContext<'_>) -> Result<bool, OutputFault> {
        let result = self.result.as_ref().ok_or(OutputFault::MissingResult)?;
        let mut work = self.commit_census.take().unwrap_or_default();
        let add_output = |work: &mut CommitCensusWork, bytes: usize, items: usize| -> Result<(), OutputFault> {
            work.output_bytes = work.output_bytes.checked_add(bytes).ok_or(OutputFault::BackingRejected)?;
            work.output_items = work.output_items.checked_add(items).ok_or(OutputFault::BackingRejected)?;
            Ok(())
        };
        let add_resident = |work: &mut CommitCensusWork, totals: Option<(usize, usize, usize)>| -> Result<(), OutputFault> {
            if let Some((pages, bytes, items)) = totals {
                work.resident_pages = work.resident_pages.checked_add(pages).ok_or(OutputFault::BackingRejected)?;
                work.resident_bytes = work.resident_bytes.checked_add(bytes).ok_or(OutputFault::BackingRejected)?;
                work.resident_items = work.resident_items.checked_add(items).ok_or(OutputFault::BackingRejected)?;
            }
            Ok(())
        };
        match work.stage {
            CommitCensusStage::Base => {
                add_output(&mut work, ENERGY_WIRE_HEADER_BYTES + 16 + 4 + 4, 4)?;
                work.stage = CommitCensusStage::SeriesName;
            }
            CommitCensusStage::SeriesName => {
                let Some(series) = result.time_series.series.get_index(work.record) else {
                    work.record = 0;
                    work.byte = 0;
                    work.sample = 0;
                    work.stage = CommitCensusStage::Summary;
                    self.commit_census = Some(work);
                    return Ok(false);
                };
                if work.sample == 0 {
                    add_output(&mut work, 4, 1)?;
                    work.sample = 1;
                } else if work.byte < series.key.len() {
                    let character = series.key[work.byte..].chars().next().ok_or(OutputFault::MissingSeries)?;
                    add_output(&mut work, character.len_utf8(), 1)?;
                    work.byte += character.len_utf8();
                } else {
                    work.stage = CommitCensusStage::SeriesHeader;
                }
            }
            CommitCensusStage::SeriesHeader => {
                add_output(&mut work, 5, 1)?;
                work.sample = 0;
                work.stage = CommitCensusStage::SeriesSample;
            }
            CommitCensusStage::SeriesSample => {
                let series = result.time_series.series.get_index(work.record).ok_or(OutputFault::MissingSeries)?;
                if work.sample < series.values.len() {
                    add_output(&mut work, 16, 1)?;
                    work.sample += 1;
                } else {
                    work.record += 1;
                    work.byte = 0;
                    work.sample = 0;
                    work.stage = CommitCensusStage::SeriesName;
                }
            }
            CommitCensusStage::Summary => {
                if work.record < result.summaries.annual_energy.len() {
                    add_output(&mut work, 8, 1)?;
                    work.record += 1;
                } else {
                    work.record = 0;
                    work.stage = CommitCensusStage::PreviewChannel;
                }
            }
            CommitCensusStage::PreviewChannel => {
                let packet = if work.channel_slot == 0 { self.publication.preview.as_ref() } else { self.publication.retiring_preview.as_ref() };
                add_resident(&mut work, packet.map(|packet| (packet.payload.page_count(), packet.payload.len(), packet.payload.page_count().saturating_add(1))))?;
                work.channel_slot += 1;
                if work.channel_slot > 1 {
                    work.stage = CommitCensusStage::CheckpointChannel;
                    work.channel_slot = 0;
                }
            }
            CommitCensusStage::CheckpointChannel | CommitCensusStage::CommitChannel | CommitCensusStage::FaultChannel => {
                let queue = match work.stage {
                    CommitCensusStage::CheckpointChannel => &self.publication.checkpoints,
                    CommitCensusStage::CommitChannel => &self.publication.commits,
                    CommitCensusStage::FaultChannel => &self.publication.faults,
                    _ => unreachable!("channel stage matched"),
                };
                let totals = queue.retained_totals_at(work.channel_slot);
                add_resident(&mut work, totals)?;
                work.channel_slot += 1;
                if work.channel_slot > ENERGY_WIRE_QUEUE_SLOTS {
                    work.channel_slot = 0;
                    work.stage = match work.stage {
                        CommitCensusStage::CheckpointChannel => CommitCensusStage::CommitChannel,
                        CommitCensusStage::CommitChannel => CommitCensusStage::FaultChannel,
                        CommitCensusStage::FaultChannel => CommitCensusStage::ReadyPacket,
                        _ => unreachable!("channel stage matched"),
                    };
                }
            }
            CommitCensusStage::ReadyPacket => {
                add_resident(&mut work, self.wire_ready.as_ref().map(|packet| (packet.payload.page_count(), packet.payload.len(), packet.payload.page_count().saturating_add(1))))?;
                work.stage = CommitCensusStage::RestoreInput;
            }
            CommitCensusStage::RestoreInput => {
                add_resident(&mut work, self.restore_input.as_ref().map(|packet| (packet.payload.page_count(), packet.payload.len(), packet.payload.page_count().saturating_add(1))))?;
                work.stage = CommitCensusStage::Reserve;
            }
            CommitCensusStage::Reserve => {
                let pages = work.output_bytes.checked_add(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES - 1).ok_or(OutputFault::BackingRejected)? / semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
                let aggregate_pages = work.resident_pages.checked_add(pages).ok_or(OutputFault::BackingRejected)?;
                let aggregate_bytes = work.resident_bytes.checked_add(work.output_bytes).ok_or(OutputFault::BackingRejected)?;
                let aggregate_items = work.resident_items.checked_add(work.output_items).and_then(|items| items.checked_add(pages)).ok_or(OutputFault::BackingRejected)?;
                if self.publication.commits.len >= ENERGY_WIRE_QUEUE_SLOTS
                    || pages > self.numerical_census.pages
                    || aggregate_pages > semio_framework_job_payload::JOB_PAYLOAD_OPERATION_PAGES
                    || aggregate_bytes > self.numerical_census.observed_bytes
                    || aggregate_bytes > semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES
                    || aggregate_items > self.numerical_census.observed_items
                {
                    return Err(OutputFault::BackingRejected);
                }
                self.publication.commits.reserve_push().map_err(|_| OutputFault::BackingRejected)?;
                work.reservation = Some(EnergyCommitReservation::new(pages, work.output_bytes, work.output_items));
                work.stage = CommitCensusStage::ReservePage;
            }
            CommitCensusStage::ReservePage => {
                let reservation = work.reservation.as_mut().ok_or(OutputFault::BackingRejected)?;
                if reservation.prepared < reservation.pages {
                    let turn = semio_framework_job_payload::JobPayloadPageSource::admit(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES, context.retained_grant());
                    let (progress, admitted) = match turn.result {
                        Ok(Some((source, progress))) => (progress, Some(source)),
                        Ok(None) => (RetainedCloneProgress::default(), None),
                        Err(_) => return Err(OutputFault::BackingRejected),
                    };
                    let posted = semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: turn.work };
                    let reservation = work.reservation.as_mut().ok_or(OutputFault::BackingRejected)?;
                    if let Some(source) = admitted {
                        reservation.sources[reservation.prepared] = Some(source);
                        reservation.prepared += 1;
                    }
                    energy_post(context, posted).map_err(|_| OutputFault::BackingRejected)?;
                } else {
                    self.commit_reservation = work.reservation.take();
                    work.stage = CommitCensusStage::Complete;
                }
            }
            CommitCensusStage::Complete => {
                return Ok(true);
            }
        }
        self.commit_census = Some(work);
        Ok(false)
    }

    pub(super) fn encode_output_step(&mut self, context: &mut StepContext<'_>) -> Result<bool, OutputFault> {
        let Some(result) = self.result.as_ref() else { return Err(OutputFault::MissingResult) };
        match self.encode_section {
            0 => {
                let identity = self.wire_identity(0);
                let header = energy_wire_header(EnergyWireKind::Commit, identity, self.numerical_census, self.stage, self.tier);
                if self.write_output_fragment(context, &header)? {
                    self.encode_section = 1;
                }
            }
            1 => {
                let mut fragment = [0; 16];
                fragment[..8].copy_from_slice(b"RESULTS1");
                fragment[8..12].copy_from_slice(&result.run_metadata.timesteps.to_le_bytes());
                fragment[12..16].copy_from_slice(&result.run_metadata.warmup_days.to_le_bytes());
                if self.write_output_fragment(context, &fragment)? {
                    self.encode_section = 2;
                }
            }
            2 => {
                let fragment = (self.time_series_order.len() as u32).to_le_bytes();
                if self.write_output_fragment(context, &fragment)? {
                    self.encode_section = 3;
                    self.encode_record_cursor = 0;
                    self.encode_name_cursor = 0;
                    self.encode_fragment_phase = 0;
                }
            }
            3 => {
                let Some(_) = self.time_series_order.get(self.encode_record_cursor) else {
                    let fragment = (result.summaries.annual_energy.len() as u32).to_le_bytes();
                    if self.write_output_fragment(context, &fragment)? {
                        self.encode_section = 4;
                        self.encode_record_cursor = 0;
                        self.encode_sample_cursor = 0;
                        self.encode_fragment_phase = 0;
                    }
                    return Ok(false);
                };
                let Some(series) = result.time_series.series.get_index(self.encode_record_cursor) else { return Err(OutputFault::MissingSeries) };
                let series_len = series.values.len();
                if self.encode_fragment_phase == 0 {
                    if self.write_output_fragment(context, &(series.key.len() as u32).to_le_bytes())? {
                        self.encode_fragment_phase = 1;
                    }
                } else if self.encode_fragment_phase == 1 && self.encode_name_cursor < series.key.len() {
                    let character = series.key[self.encode_name_cursor..].chars().next().ok_or(OutputFault::MissingSeries)?;
                    let mut storage = [0; 4];
                    let fragment = character.encode_utf8(&mut storage).as_bytes();
                    if self.write_output_fragment(context, fragment)? {
                        self.encode_name_cursor += fragment.len();
                    }
                } else if self.encode_fragment_phase <= 2 {
                    let mut fragment = [0; 5];
                    fragment[0] = unit_code(series.unit);
                    fragment[1..5].copy_from_slice(&(series_len as u32).to_le_bytes());
                    if self.write_output_fragment(context, &fragment)? {
                        self.encode_fragment_phase = 3;
                    }
                } else if let Some((&timestamp, &value)) = series.timestamps_hours.get(self.encode_sample_cursor).zip(series.values.get(self.encode_sample_cursor)) {
                    let mut fragment = [0; 16];
                    fragment[..8].copy_from_slice(&timestamp.to_le_bytes());
                    fragment[8..].copy_from_slice(&value.to_le_bytes());
                    if self.write_output_fragment(context, &fragment)? {
                        self.encode_sample_cursor += 1;
                    }
                }
                if self.encode_sample_cursor >= series_len {
                    self.encode_record_cursor += 1;
                    self.encode_sample_cursor = 0;
                    self.encode_name_cursor = 0;
                    self.encode_fragment_phase = 0;
                }
            }
            4 => {
                if let Some(row) = result.summaries.annual_energy.get(self.encode_record_cursor) {
                    if self.write_output_fragment(context, &row.value.to_le_bytes())? {
                        self.encode_record_cursor += 1;
                    }
                } else {
                    self.encode_section = 5;
                }
            }
            _ => return Ok(true),
        }
        Ok(false)
    }

}

/// 🏢️ Purchased energy plus ideal loads, as EnergyPlus totals site energy.
fn site_kwh(work: &FinalizationWork) -> f64 {
    work.electricity_kwh + work.gas_kwh + work.district_heating_kwh + work.district_cooling_kwh + work.other_fuel_kwh + work.ideal_heating_kwh + work.ideal_cooling_kwh
}

fn per_area(kwh: f64, floor_area_m2: f64) -> f64 {
    if floor_area_m2 > 0.0 { kwh / floor_area_m2 } else { 0.0 }
}

/// 🏠️ Feeds one zone's completed hour to the ledger and books what the zone bought.
fn record_zone_hour(ledger: &mut Ledger, index: usize, multiplier: u32, state: &ZoneState) {
    let delivered = state.delivered;
    ledger.record_zone(
        index,
        ZoneHour {
            air_temperature_c: state.mean_air_temp_c,
            radiant_temperature_c: state.mean_radiant_temp_c,
            humidity_ratio: state.air.humidity_ratio,
            pressure_pa: crate::units::P_STD,
            heating_w: delivered.heating_w,
            cooling_w: delivered.cooling_w,
            internal_gains_w: state.internal_gains_w,
            convective_gains_w: state.convective_gains_w,
            equipment_heating_w: delivered.equipment_heating_w,
            equipment_cooling_w: delivered.equipment_cooling_w,
            unmet_heating_w: state.unmet_heating_w,
            unmet_cooling_w: state.unmet_cooling_w,
            heating_setpoint_c: state.heating_setpoint_c,
            cooling_setpoint_c: state.cooling_setpoint_c,
        },
    );
    for (carrier, end_use, watts) in state.purchases() {
        ledger.book(carrier, end_use, watts * f64::from(multiplier.max(1)));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod result_tests;
