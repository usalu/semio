//! 📸️ Bounded retained Energy model capture and original construction admission.

extern crate semio_s_plugin_energy_engine_kernel as kernel;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
extern crate semio_s_plugin_energy_engine_sim_retirement as sim_retirement;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
use semio_framework_job::{InteractiveJobCloseStep, RetainedCloneProgress, RetainedCloneStep, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;
const MAXIMUM_CAPTURE_ITEMS: usize = 4_194_304;
const MAXIMUM_CAPTURE_BYTES: usize = 512 * 1_024 * 1_024;
const CAPTURE_LAST_LANE: u8 = 48;

/// 🏭️ One settled original construction attempt: its resident admission frame and born marker survive every Pending turn and close under the owner's retirement.
#[derive(Default)]
pub struct Construction{admission:semio_framework_job::OriginalConstructionAdmission,built:Option<bool>}
impl Construction{
    pub fn run_into<T>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<T>,demand:semio_framework_job::OriginalConstructionDemand,build:impl FnOnce()->Result<(T,RetainedCloneProgress),ValueError>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::admit_original_construction_settled(cx,&mut self.admission,output,demand,1,|_,reported|{let result=build();if let Ok((_,progress))=&result{if progress.retained_capacity_bytes!=0&&reported.is_none(){*reported=Some(progress.retained_capacity_bytes)}}sim_retirement::energy_construct(result)})
    }
    pub fn run_flag(&mut self,cx:&mut StepContext<'_>,demand:semio_framework_job::OriginalConstructionDemand,build:impl FnOnce()->Result<(bool,RetainedCloneProgress),ValueError>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
        let mut built=self.built.take();let settled=self.run_into(cx,&mut built,demand,build);
        match settled{Ok(true)=>Ok(built),Ok(false)=>{self.built=built;Ok(None)},Err(failure)=>{self.built=built;Err(failure)}}
    }
    pub fn close_demand(&self)->RetirementDemand{
        if self.built.is_some(){RetirementDemand{copy_bytes:size_of::<Option<bool>>(),depth:1,..Default::default()}}else{self.admission.close_demand()}
    }
    pub fn terminal_is_empty(&self)->bool{self.built.is_none()&&self.admission.terminal_is_empty()}
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if self.built.is_some(){
            let demand=self.close_demand();
            return sim_retirement::energy_effect_step(cx,demand,|effect|{if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"energy construction marker exceeded its original work"))}self.built=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))});
        }
        self.admission.retire_step(cx)
    }
}


use crate::kernel::SimulationConfig;
use crate::model::Model;
use crate::snapshot::state::{self as native,EnergyModelView};


//#region 🧮️RetainedInput
#[derive(Clone, Copy)]
pub struct CaptureCensus {
    lane: u8,
    index: usize,
    items: usize,
    bytes: usize,
}

impl CaptureCensus {
    pub fn new() -> Self {
        Self { lane: 0, index: 0, items: 2, bytes: size_of::<Model>() + size_of::<SimulationConfig>() }
    }

    fn charge_backing(&mut self, capacity: usize, item_bytes: usize) -> Result<(), &'static str> {
        self.charge_observed(capacity, capacity.checked_mul(item_bytes).ok_or("energy.session.capture-byte-overflow")?)
    }

    fn charge_observed(&mut self, items: usize, bytes: usize) -> Result<(), &'static str> {
        self.items = self.items.checked_add(items).ok_or("energy.session.capture-item-overflow")?;
        self.bytes = self.bytes.checked_add(bytes).ok_or("energy.session.capture-byte-overflow")?;
        if self.items > MAXIMUM_CAPTURE_ITEMS || self.bytes > MAXIMUM_CAPTURE_BYTES {
            return Err("energy.session.capture-admission-exceeded");
        }
        Ok(())
    }

    fn charge(&mut self, capacity: usize, item_bytes: usize) -> Result<(), &'static str> {
        self.charge_backing(capacity, item_bytes)?;
        self.lane = self.lane.checked_add(1).ok_or("energy.session.capture-lane-overflow")?;
        self.index = 0;
        Ok(())
    }

    pub fn step_one(&mut self, source: &EnergyModelView<'_>) -> Result<bool, &'static str> {
        macro_rules! vector {
            ($($field:ident).+) => {{
                let (capacity, bytes) = vector_credit(&source.$($field).+);
                self.charge(capacity, bytes)?;
            }};
        }
        macro_rules! nested {
            ($($field:ident).+, $backing:expr) => {{
                if let Some(item) = source.$($field).+.get(self.index) {
                    let (items, bytes) = $backing(item);
                    self.charge_observed(items, bytes)?;
                    self.index += 1;
                } else {
                    let (capacity, bytes) = vector_credit(&source.$($field).+);
                    self.charge(capacity, bytes)?;
                }
            }};
        }
        match self.lane {
            0 => self.charge(source.name.len(), 1)?,
            1 => self.charge(source.version.len(), 1)?,
            2 => self.charge(1, size_of_val(source.site))?,
            3 => nested!(zones, |item: &native::StateZone| (item.name.capacity(), item.name.capacity())),
            4 => nested!(spaces, |item: &native::StateSpace| (item.name.capacity(), item.name.capacity())),
            5 => {
                nested!(surfaces, |item: &native::StateSurface| { (item.name.capacity().saturating_add(item.vertices_m.capacity()), item.name.capacity().saturating_add(item.vertices_m.capacity().saturating_mul(size_of::<[f64; 3]>())),) });
            }
            6 => nested!(fenestrations, |item: &native::StateFenestration| (item.name.capacity(), item.name.capacity())),
            7 => nested!(materials, |item: &native::StateMaterial| (item.name.capacity(), item.name.capacity())),
            8 => nested!(constructions, |item: &native::StateConstruction| {
                (item.name.capacity().saturating_add(item.layer_material_ids.capacity()), item.name.capacity().saturating_add(item.layer_material_ids.capacity().saturating_mul(size_of::<crate::model::EntityId>())))
            }),
            9 => vector!(people),
            10 => vector!(lighting),
            11 => vector!(equipment),
            12 => vector!(thermostats),
            13 => vector!(humidistats),
            14 => nested!(setpoint_managers, |item: &native::StateSetpointManager| (item.name.capacity(), item.name.capacity())),
            15 => vector!(ideal_loads),
            16 => vector!(zone_equipment),
            17 => nested!(air_loops, |item: &native::StateModelAirLoop| {
                (item.name.capacity().saturating_add(item.terminal_zone_ids.capacity()), item.name.capacity().saturating_add(item.terminal_zone_ids.capacity().saturating_mul(size_of::<crate::model::EntityId>())))
            }),
            18 => nested!(plant_loops, |item: &native::StatePlantLoopConfig| {
                (item.name.capacity().saturating_add(item.equipment_ids.capacity()), item.name.capacity().saturating_add(item.equipment_ids.capacity().saturating_mul(size_of::<crate::model::EntityId>())))
            }),
            19 => vector!(outdoor_air_systems),
            20 => vector!(infiltrations),
            21 => vector!(mechanical_ventilations),
            22 => nested!(shading_surfaces, |item: &native::StateShadingSurface| {
                (item.name.capacity().saturating_add(item.vertices_m.capacity()), item.name.capacity().saturating_add(item.vertices_m.capacity().saturating_mul(size_of::<[f64; 3]>())))
            }),
            23 => nested!(space_lists, |item: &native::StateSpaceList| {
                (item.name.capacity().saturating_add(item.space_ids.capacity()), item.name.capacity().saturating_add(item.space_ids.capacity().saturating_mul(size_of::<crate::model::EntityId>())))
            }),
            24 => nested!(thermal_enclosures, |item: &native::StateThermalEnclosure| {
                (item.name.capacity().saturating_add(item.zone_ids.capacity()), item.name.capacity().saturating_add(item.zone_ids.capacity().saturating_mul(size_of::<crate::model::EntityId>())))
            }),
            25 => vector!(adjacency_pairs),
            26 => {
                if self.index == 0 {
                    if let Some(item) = source.airflow_network.as_ref() {
                        self.charge_backing(item.zone_node_ids.capacity(), size_of::<(crate::model::EntityId, u32)>())?;
                        self.charge_backing(item.link_ids.capacity(), size_of::<u32>())?;
                    }
                    self.index = 1;
                } else {
                    self.charge(usize::from(source.airflow_network.is_some()), source.airflow_network.map_or(0, size_of_val))?;
                }
            }
            27 => nested!(electrical_load_centers, |item: &native::StateElectricalLoadCenter| {
                (
                    item.name.capacity().saturating_add(item.generator_ids.capacity()).saturating_add(item.pv_ids.capacity()).saturating_add(item.battery_ids.capacity()),
                    item.name.capacity().saturating_add(item.generator_ids.capacity().saturating_add(item.pv_ids.capacity()).saturating_add(item.battery_ids.capacity()).saturating_mul(size_of::<crate::model::EntityId>())),
                )
            }),
            28 => vector!(pv_systems),
            29 => vector!(battery_storage),
            30 => vector!(shw_systems),
            31 => vector!(solar_thermal_systems),
            32 => vector!(refrigeration_systems),
            33 => vector!(water_systems),
            34 => vector!(faults),
            35 => nested!(output_variables, |item: &native::StateOutputVariableSpec| {
                let bytes = item.name.capacity().saturating_add(item.key.capacity());
                (bytes, bytes)
            }),
            36 => vector!(sizing_objects),
            37 => vector!(daylight_zones),
            38 => vector!(room_air_models),
            39 => self.charge(1, size_of_val(source.ground_temperature))?,
            40 => self.charge(1, size_of_val(source.run_period))?,
            41 => vector!(schedules.constants),
            42 => vector!(schedules.daily),
            43 => vector!(schedules.weekly),
            44 => nested!(schedules.annual, |item: &native::StateAnnualSchedule| {
                (item.rules.capacity().saturating_add(item.holiday_dates.capacity()), item.rules.capacity().saturating_mul(size_of::<crate::schedule::CompactScheduleRule>()).saturating_add(item.holiday_dates.capacity().saturating_mul(size_of::<(u16, u8, u8)>())))
            }),
            45 => nested!(schedules.time_series, |item: &native::StateTimeSeriesSchedule| (item.values.capacity(), item.values.capacity().saturating_mul(size_of::<f64>()))),
            46 => nested!(glazing_materials, |item: &native::StateGlazingMaterial| (item.name.capacity(), item.name.capacity())),
            47 => nested!(gas_materials, |item: &native::StateGasMaterial| (item.name.capacity(), item.name.capacity())),
            48 => nested!(air_system_designs, |item: &native::StateAirSystemDesign| (item.terminals.capacity(), item.terminals.capacity().saturating_mul(size_of::<crate::model::AirTerminalDesign>()))),
            _ => return Ok(true),
        }
        Ok(self.lane > CAPTURE_LAST_LANE)
    }
}

fn vector_credit<T:semio_framework_value::retirement::RetireOwned+Sync>(owner: &semio_framework_value_persistent::list::persistent::PersistentList<T>) -> (usize, usize) {
    (owner.len(), size_of::<T>())
}

pub struct ModelCapture {
    model: Model,
    lane: u8,
    index: usize,
    substage: u8,
    text_byte: usize,
    construction: crate::Construction,
}

impl ModelCapture {
    pub fn new() -> Self {
        Self { model: Model::default(), lane: 0, index: 0, substage: 0, text_byte: 0, construction: Default::default() }
    }

    fn next_lane(&mut self) {
        self.lane += 1;
        self.index = 0;
        self.substage = 0;
        self.text_byte = 0;
    }

    fn copy_text(target: &mut String, source: &String, byte: &mut usize) -> Result<bool, &'static str> {
        if target.capacity() == 0 && source.len() != 0 {
            target.try_reserve_exact(source.len()).map_err(|_| "energy.session.capture-string-reserve")?;
            return Ok(false);
        }
        if *byte < source.len() {
            let tail = &source[*byte..];
            let ch = tail.chars().next().ok_or("energy.session.capture-string-boundary")?;
            target.push(ch);
            *byte += ch.len_utf8();
            return Ok(false);
        }
        Ok(true)
    }

    fn copy_items<T: Copy>(target: &mut Vec<T>, source: &Vec<T>) -> Result<bool, &'static str> {
        if target.capacity() == 0 && source.len() != 0 {
            target.try_reserve_exact(source.len()).map_err(|_| "energy.session.capture-nested-vector-reserve")?;
            return Ok(false);
        }
        if let Some(item) = source.get(target.len()) {
            target.push(*item);
            return Ok(false);
        }
        Ok(true)
    }

    fn copy_rules(target: &mut Vec<crate::schedule::CompactScheduleRule>, source: &Vec<crate::schedule::CompactScheduleRule>) -> Result<bool, &'static str> {
        if target.capacity() == 0 && source.len() != 0 {
            target.try_reserve_exact(source.len()).map_err(|_| "energy.session.capture-nested-vector-reserve")?;
            return Ok(false);
        }
        if let Some(rule) = source.get(target.len()) {
            target.push(crate::schedule::CompactScheduleRule { start_month: rule.start_month, start_day: rule.start_day, end_month: rule.end_month, end_day: rule.end_day, daily_schedule_id: rule.daily_schedule_id });
            return Ok(false);
        }
        Ok(true)
    }

    pub fn step_one(&mut self, source: &EnergyModelView<'_>) -> Result<bool, &'static str> {
        macro_rules! plain {
            ($($field:ident).+, $value:expr) => {{
                if self.model.$($field).+.capacity() == 0 && source.$($field).+.len() != 0 {
                    self.model.$($field).+.try_reserve_exact(source.$($field).+.len()).map_err(|_| "energy.session.capture-vector-reserve")?;
                } else if let Some(item) = source.$($field).+.get(self.index) {
                    let value = $value(item);
                    self.model.$($field).+.push(value);
                    self.index += 1;
                } else {
                    self.next_lane();
                }
                return Ok(false);
            }};
        }
        macro_rules! dynamic {
            ($($field:ident).+, $source_item:ident, $target_item:ident, $empty:expr, $body:block) => {{
                if self.model.$($field).+.capacity() == 0 && source.$($field).+.len() != 0 {
                    self.model.$($field).+.try_reserve_exact(source.$($field).+.len()).map_err(|_| "energy.session.capture-vector-reserve")?;
                    return Ok(false);
                }
                let Some($source_item) = source.$($field).+.get(self.index) else {
                    self.next_lane();
                    return Ok(false);
                };
                if self.model.$($field).+.len() == self.index {
                    self.model.$($field).+.push($empty($source_item));
                    return Ok(false);
                }
                let $target_item = self.model.$($field).+.get_mut(self.index).ok_or("energy.session.capture-record-missing")?;
                $body
                return Ok(false);
            }};
        }
        macro_rules! text {
            ($target:expr, $source:expr) => {{
                if Self::copy_text($target, $source, &mut self.text_byte)? {
                    self.text_byte = 0;
                    self.substage += 1;
                }
            }};
        }
        macro_rules! items {
            ($target:expr, $source:expr) => {{
                if Self::copy_items($target, $source)? {
                    self.substage += 1;
                }
            }};
        }
        macro_rules! finish_record {
            () => {{
                self.index += 1;
                self.substage = 0;
            }};
        }
        match self.lane {
            0 => {
                if Self::copy_text(&mut self.model.name, &source.name, &mut self.text_byte)? {
                    self.next_lane();
                }
            }
            1 => {
                if Self::copy_text(&mut self.model.version, &source.version, &mut self.text_byte)? {
                    self.next_lane();
                }
            }
            2 => {
                self.model.site = crate::model::Site{latitude_deg:source.site.latitude_deg,longitude_deg:source.site.longitude_deg,elevation_m:source.site.elevation_m,time_zone_hours:source.site.time_zone_hours,north_axis_deg:source.site.north_axis_deg};
                self.next_lane();
            }
            3 => dynamic!(
                zones,
                source_item,
                target_item,
                |item: &native::StateZone| crate::model::Zone { id: item.id, name: String::new(), volume_m3: item.volume_m3, multiplier: item.multiplier, conditioned: item.conditioned, part_of_total_floor_area: item.part_of_total_floor_area },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        _ => finish_record!(),
                    }
                }
            ),
            4 => dynamic!(spaces, source_item, target_item, |item: &native::StateSpace| crate::model::Space { id: item.id, name: String::new(), zone_id: item.zone_id, floor_area_m2: item.floor_area_m2 }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    _ => finish_record!(),
                }
            }),
            5 => dynamic!(
                surfaces,
                source_item,
                target_item,
                |item: &native::StateSurface| crate::model::Surface {
                    id: item.id,
                    name: String::new(),
                    zone_id: item.zone_id,
                    class: *item.class.get(),
                    vertices_m: Vec::new(),
                    construction_id: item.construction_id,
                    outside_boundary_condition: *item.outside_boundary_condition.get(),
                    sun_exposed: item.sun_exposed,
                    wind_exposed: item.wind_exposed,
                    multiplier: item.multiplier,
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.vertices_m, &source_item.vertices_m),
                        _ => finish_record!(),
                    }
                }
            ),
            6 => dynamic!(
                fenestrations,
                source_item,
                target_item,
                |item: &native::StateFenestration| crate::model::Fenestration {
                    id: item.id,
                    name: String::new(),
                    surface_id: item.surface_id,
                    u_value_w_m2k: item.u_value_w_m2k,
                    shgc: item.shgc,
                    vlt: item.vlt,
                    area_m2: item.area_m2,
                    height_m: item.height_m,
                    sill_height_m: item.sill_height_m,
                    frame_conductance_w_k: item.frame_conductance_w_k,
                    divider_conductance_w_k: item.divider_conductance_w_k,
                    overhang_depth_m: item.overhang_depth_m,
                    overhang_offset_m: item.overhang_offset_m,
                    fin_depth_m: item.fin_depth_m,
                    fin_offset_m: item.fin_offset_m,
                    glazing_construction_id: *item.glazing_construction_id.get(),
                    vertices_m: Vec::new(),
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.vertices_m, &source_item.vertices_m),
                        _ => finish_record!(),
                    }
                }
            ),
            7 => dynamic!(
                materials,
                source_item,
                target_item,
                |item: &native::StateMaterial| crate::model::Material {
                    id: item.id,
                    name: String::new(),
                    roughness: *item.roughness.get(),
                    thickness_m: item.thickness_m,
                    conductivity_w_m_k: item.conductivity_w_m_k,
                    density_kg_m3: item.density_kg_m3,
                    specific_heat_j_kg_k: item.specific_heat_j_kg_k,
                    thermal_absorptance: item.thermal_absorptance,
                    solar_absorptance: item.solar_absorptance,
                    visible_absorptance: item.visible_absorptance,
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        _ => finish_record!(),
                    }
                }
            ),
            8 => dynamic!(constructions, source_item, target_item, |item: &native::StateConstruction| crate::model::Construction { id: item.id, name: String::new(), layer_material_ids: Vec::new() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => items!(&mut target_item.layer_material_ids, &source_item.layer_material_ids),
                    _ => finish_record!(),
                }
            }),
            9 => plain!(people, |item: &native::StatePeopleGain| crate::model::PeopleGain {
                id: item.id,
                zone_id: item.zone_id,
                schedule_id: item.schedule_id,
                activity_schedule_id: item.activity_schedule_id,
                people_per_area: item.people_per_area,
                sensible_fraction: item.sensible_fraction,
                latent_fraction: item.latent_fraction,
                radiant_fraction: item.radiant_fraction,
            }),
            10 => plain!(lighting, |item: &native::StateLightingGain| crate::model::LightingGain {
                id: item.id,
                zone_id: item.zone_id,
                schedule_id: item.schedule_id,
                watts_per_area: item.watts_per_area,
                radiant_fraction: item.radiant_fraction,
                visible_fraction: item.visible_fraction,
                return_air_fraction: item.return_air_fraction,
            }),
            11 => plain!(equipment, |item: &native::StateEquipmentGain| crate::model::EquipmentGain {
                id: item.id,
                zone_id: item.zone_id,
                schedule_id: item.schedule_id,
                watts_per_area: item.watts_per_area,
                radiant_fraction: item.radiant_fraction,
                latent_fraction: item.latent_fraction,
            }),
            12 => plain!(thermostats, |item: &native::StateThermostat| crate::model::Thermostat {
                id: item.id,
                zone_id: item.zone_id,
                heating_setpoint_schedule_id: item.heating_setpoint_schedule_id,
                cooling_setpoint_schedule_id: item.cooling_setpoint_schedule_id,
                heating_throttle_range_k: item.heating_throttle_range_k,
                cooling_throttle_range_k: item.cooling_throttle_range_k,
            }),
            13 => plain!(humidistats, |item: &native::StateHumidistat| crate::model::Humidistat {
                id: item.id,
                zone_id: item.zone_id,
                humidifying_setpoint_schedule_id: item.humidifying_setpoint_schedule_id,
                dehumidifying_setpoint_schedule_id: item.dehumidifying_setpoint_schedule_id,
                humidifying_throttle_range: item.humidifying_throttle_range,
                dehumidifying_throttle_range: item.dehumidifying_throttle_range,
            }),
            14 => dynamic!(
                setpoint_managers,
                source_item,
                target_item,
                |item: &native::StateSetpointManager| crate::model::SetpointManager {
                    id: item.id,
                    name: String::new(),
                    kind: match item.kind.get() {
                        crate::model::SetpointManagerKind::Scheduled => crate::model::SetpointManagerKind::Scheduled,
                        crate::model::SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c } =>
                            crate::model::SetpointManagerKind::OutdoorAirReset { low_outdoor_c: *low_outdoor_c, high_outdoor_c: *high_outdoor_c, low_setpoint_c: *low_setpoint_c, high_setpoint_c: *high_setpoint_c },
                        crate::model::SetpointManagerKind::WarmestZone => crate::model::SetpointManagerKind::WarmestZone,
                        crate::model::SetpointManagerKind::ColdestZone => crate::model::SetpointManagerKind::ColdestZone,
                    },
                    schedule_id: *item.schedule_id.get(),
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        _ => finish_record!(),
                    }
                }
            ),
            15 => plain!(ideal_loads, |item: &native::StateIdealLoadsSystem| crate::model::IdealLoadsSystem {
                id: item.id,
                zone_id: item.zone_id,
                max_heating_supply_air_temp_c: item.max_heating_supply_air_temp_c,
                min_cooling_supply_air_temp_c: item.min_cooling_supply_air_temp_c,
                max_heating_capacity_w: *item.max_heating_capacity_w.get(),
                max_cooling_capacity_w: *item.max_cooling_capacity_w.get(),
                outdoor_air_per_person_m3_s: item.outdoor_air_per_person_m3_s,
                outdoor_air_per_area_m3_s_m2: item.outdoor_air_per_area_m3_s_m2,
            }),
            16 => plain!(zone_equipment, |item: &native::StateZoneEquipmentAssignment| crate::model::ZoneEquipmentAssignment {
                id: item.id,
                zone_id: item.zone_id,
                equipment_type: match &*item.equipment_type.get() {
                    crate::model::ZoneEquipmentType::Baseboard => crate::model::ZoneEquipmentType::Baseboard,
                    crate::model::ZoneEquipmentType::Radiant => crate::model::ZoneEquipmentType::Radiant,
                    crate::model::ZoneEquipmentType::FanCoil => crate::model::ZoneEquipmentType::FanCoil,
                    crate::model::ZoneEquipmentType::Ptac => crate::model::ZoneEquipmentType::Ptac,
                    crate::model::ZoneEquipmentType::VrfTerminal => crate::model::ZoneEquipmentType::VrfTerminal,
                    crate::model::ZoneEquipmentType::Erv => crate::model::ZoneEquipmentType::Erv,
                    crate::model::ZoneEquipmentType::UnitHeater => crate::model::ZoneEquipmentType::UnitHeater,
                    crate::model::ZoneEquipmentType::WaterToAirHp => crate::model::ZoneEquipmentType::WaterToAirHp,
                },
                priority: item.priority,
                heating_capacity_w: item.heating_capacity_w,
                cooling_capacity_w: item.cooling_capacity_w,
            }),
            17 => dynamic!(
                air_loops,
                source_item,
                target_item,
                |item: &native::StateModelAirLoop| crate::model::ModelAirLoop {
                    id: item.id,
                    name: String::new(),
                    supply_node_id: item.supply_node_id,
                    return_node_id: item.return_node_id,
                    design_supply_air_flow_m3_s: item.design_supply_air_flow_m3_s,
                    terminal_zone_ids: Vec::new(),
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.terminal_zone_ids, &source_item.terminal_zone_ids),
                        _ => finish_record!(),
                    }
                }
            ),
            18 => dynamic!(
                plant_loops,
                source_item,
                target_item,
                |item: &native::StatePlantLoopConfig| crate::model::PlantLoopConfig {
                    id: item.id,
                    name: String::new(),
                    loop_type: *item.loop_type.get(),
                    supply_temperature_c: item.supply_temperature_c,
                    return_temperature_c: item.return_temperature_c,
                    design_flow_kg_s: item.design_flow_kg_s,
                    equipment_ids: Vec::new(),
                },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.equipment_ids, &source_item.equipment_ids),
                        _ => finish_record!(),
                    }
                }
            ),
            19 => {
                plain!(outdoor_air_systems, |item: &native::StateOutdoorAirSystem| crate::model::OutdoorAirSystem { id: item.id, air_loop_id: item.air_loop_id, min_oa_flow_m3_s: item.min_oa_flow_m3_s, economizer_enabled: item.economizer_enabled })
            }
            20 => plain!(infiltrations, |item: &native::StateInfiltration| crate::model::Infiltration {
                id: item.id,
                zone_id: item.zone_id,
                schedule_id: item.schedule_id,
                method: *item.method.get(),
                design_flow_ach: item.design_flow_ach,
                flow_per_exterior_area_m3_s_m2: item.flow_per_exterior_area_m3_s_m2,
                effective_leakage_area_m2: item.effective_leakage_area_m2,
                discharge_coefficient: item.discharge_coefficient,
                stack_height_m: item.stack_height_m,
                constant_term_coefficient: item.constant_term_coefficient,
                temperature_term_coefficient: item.temperature_term_coefficient,
                velocity_term_coefficient: item.velocity_term_coefficient,
                velocity_squared_term_coefficient: item.velocity_squared_term_coefficient
            }),
            21 => plain!(mechanical_ventilations, |item: &native::StateMechanicalVentilation| crate::model::MechanicalVentilation {
                id: item.id,
                zone_id: item.zone_id,
                schedule_id: item.schedule_id,
                design_flow_m3_s: item.design_flow_m3_s,
                fan_total_efficiency: item.fan_total_efficiency,
                fan_delta_pressure_pa: item.fan_delta_pressure_pa
            }),
            22 => dynamic!(
                shading_surfaces,
                source_item,
                target_item,
                |item: &native::StateShadingSurface| crate::model::ShadingSurface { id: item.id, name: String::new(), vertices_m: Vec::new(), transmittance_schedule_id: *item.transmittance_schedule_id.get() },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.vertices_m, &source_item.vertices_m),
                        _ => finish_record!(),
                    }
                }
            ),
            23 => dynamic!(space_lists, source_item, target_item, |item: &native::StateSpaceList| crate::model::SpaceList { id: item.id, name: String::new(), space_ids: Vec::new() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => items!(&mut target_item.space_ids, &source_item.space_ids),
                    _ => finish_record!(),
                }
            }),
            24 => dynamic!(thermal_enclosures, source_item, target_item, |item: &native::StateThermalEnclosure| crate::model::ThermalEnclosure { id: item.id, name: String::new(), zone_ids: Vec::new() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => items!(&mut target_item.zone_ids, &source_item.zone_ids),
                    _ => finish_record!(),
                }
            }),
            25 => plain!(adjacency_pairs, |item: &native::StateAdjacencyPair| crate::model::AdjacencyPair { surface_a_id: item.surface_a_id, surface_b_id: item.surface_b_id }),
            26 => {
                let Some(source_item) = source.airflow_network.as_ref() else {
                    self.next_lane();
                    return Ok(false);
                };
                if self.model.airflow_network.is_none() {
                    self.model.airflow_network = Some(crate::model::AirflowNetworkDefinition { zone_node_ids: Vec::new(), outdoor_node_id: source_item.outdoor_node_id, link_ids: Vec::new() });
                    return Ok(false);
                }
                let target_item = self.model.airflow_network.as_mut().expect("mounted airflow capture");
                match self.substage {
                    0 => items!(&mut target_item.zone_node_ids, &source_item.zone_node_ids),
                    1 => items!(&mut target_item.link_ids, &source_item.link_ids),
                    _ => self.next_lane(),
                }
            }
            27 => dynamic!(
                electrical_load_centers,
                source_item,
                target_item,
                |item: &native::StateElectricalLoadCenter| crate::model::ElectricalLoadCenter { id: item.id, name: String::new(), generator_ids: Vec::new(), pv_ids: Vec::new(), battery_ids: Vec::new() },
                {
                    match self.substage {
                        0 => text!(&mut target_item.name, &source_item.name),
                        1 => items!(&mut target_item.generator_ids, &source_item.generator_ids),
                        2 => items!(&mut target_item.pv_ids, &source_item.pv_ids),
                        3 => items!(&mut target_item.battery_ids, &source_item.battery_ids),
                        _ => finish_record!(),
                    }
                }
            ),
            28 => plain!(pv_systems, |item: &native::StatePvSystemAssignment| crate::model::PvSystemAssignment {
                id: item.id,
                dc_capacity_w: item.dc_capacity_w,
                area_m2: item.area_m2,
                tilt_deg: item.tilt_deg,
                azimuth_deg: item.azimuth_deg,
                module_efficiency: item.module_efficiency,
                inverter_efficiency: item.inverter_efficiency,
                temperature_coefficient: item.temperature_coefficient,
                faiman_heat_loss_constant_w_m2k: item.faiman_heat_loss_constant_w_m2k,
                faiman_heat_loss_wind_w_s_m3k: item.faiman_heat_loss_wind_w_s_m3k,
                mounting: *item.mounting.get()
            }),
            29 => plain!(battery_storage, |item: &native::StateBatteryAssignment| crate::model::BatteryAssignment {
                id: item.id,
                capacity_kwh: item.capacity_kwh,
                max_charge_w: item.max_charge_w,
                max_discharge_w: item.max_discharge_w,
                round_trip_efficiency: item.round_trip_efficiency
            }),
            30 => plain!(shw_systems, |item: &native::StateShwSystemConfig| crate::model::ShwSystemConfig {
                id: item.id,
                heater_capacity_w: item.heater_capacity_w,
                storage_volume_m3: item.storage_volume_m3,
                setpoint_c: item.setpoint_c,
                schedule_id: item.schedule_id
            }),
            31 => plain!(solar_thermal_systems, |item: &native::StateSolarThermalConfig| crate::model::SolarThermalConfig {
                id: item.id,
                collector_area_m2: item.collector_area_m2,
                efficiency: item.efficiency,
                storage_volume_m3: item.storage_volume_m3,
                tilt_deg: item.tilt_deg,
                azimuth_deg: item.azimuth_deg
            }),
            32 => {
                plain!(refrigeration_systems, |item: &native::StateRefrigerationConfig| crate::model::RefrigerationConfig { id: item.id, case_count: item.case_count, design_load_w: item.design_load_w, defrost_schedule_id: item.defrost_schedule_id })
            }
            33 => plain!(water_systems, |item: &native::StateWaterSystemConfig| crate::model::WaterSystemConfig { id: item.id, fixture_count: item.fixture_count, peak_flow_l_s: item.peak_flow_l_s, schedule_id: item.schedule_id }),
            34 => plain!(faults, |item: &native::StateFaultDefinition| crate::model::FaultDefinition {
                id: item.id,
                target_equipment_id: item.target_equipment_id,
                fault_type: *item.fault_type.get(),
                severity: item.severity,
                start_schedule_id: item.start_schedule_id
            }),
            35 => dynamic!(output_variables, source_item, target_item, |item: &native::StateOutputVariableSpec| crate::model::OutputVariableSpec { name: String::new(), key: String::new(), reporting_frequency: *item.reporting_frequency.get() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => text!(&mut target_item.key, &source_item.key),
                    _ => finish_record!(),
                }
            }),
            36 => plain!(sizing_objects, |item: &native::StateSizingObject| crate::model::SizingObject { id: item.id, zone_id: item.zone_id, sizing_type: *item.sizing_type.get(), design_day_type: *item.design_day_type.get() }),
            37 => plain!(daylight_zones, |item: &native::StateDaylightZoneConfig| crate::model::DaylightZoneConfig {
                id: item.id,
                zone_id: item.zone_id,
                illuminance_target_lux: item.illuminance_target_lux,
                glare_limit: item.glare_limit,
                window_transmittance: item.window_transmittance
            }),
            38 => plain!(room_air_models, |item: &native::StateRoomAirModelAssignment| crate::model::RoomAirModelAssignment { zone_id: item.zone_id, model: *item.model.get() }),
            39 => {
                self.model.ground_temperature = crate::model::GroundTemperatureConfig { building_surface_c: *source.ground_temperature.building_surface_c.get(), shallow_c: *source.ground_temperature.shallow_c.get(), deep_c: source.ground_temperature.deep_c };
                self.next_lane();
            }
            40 => {
                self.model.run_period = *source.run_period;
                self.next_lane();
            }
            41 => plain!(schedules.constants, |item: &native::StateConstantSchedule| crate::schedule::ConstantSchedule { id: item.id, value: item.value }),
            42 => plain!(schedules.daily, |item: &native::StateDailySchedule| crate::schedule::DailySchedule { id: item.id, hourly_values: *item.hourly_values.get(), interpolation: *item.interpolation.get(), limits: *item.limits.get() }),
            43 => plain!(schedules.weekly, |item: &native::StateWeeklySchedule| crate::schedule::WeeklySchedule { id: item.id, daily_schedule_ids: *item.daily_schedule_ids.get() }),
            44 => dynamic!(
                schedules.annual,
                source_item,
                target_item,
                |item: &native::StateAnnualSchedule| crate::schedule::AnnualSchedule { id: item.id, rules: Vec::new(), default_daily_schedule_id: item.default_daily_schedule_id, holiday_daily_schedule_id: *item.holiday_daily_schedule_id.get(), holiday_dates: Vec::new() },
                {
                    match self.substage {
                        0 => {
                            if Self::copy_rules(&mut target_item.rules, &source_item.rules)? {
                                self.substage += 1;
                            }
                        }
                        1 => items!(&mut target_item.holiday_dates, &source_item.holiday_dates),
                        _ => finish_record!(),
                    }
                }
            ),
            45 => dynamic!(schedules.time_series, source_item, target_item, |item: &native::StateTimeSeriesSchedule| crate::schedule::TimeSeriesSchedule { id: item.id, values: Vec::new(), timestep_seconds: item.timestep_seconds }, {
                match self.substage {
                    0 => items!(&mut target_item.values, &source_item.values),
                    _ => finish_record!(),
                }
            }),
            46 => dynamic!(glazing_materials, source_item, target_item, |item: &native::StateGlazingMaterial| crate::model::GlazingMaterial { id: item.id, name: String::new(), thickness_m: item.thickness_m, conductivity_w_m_k: item.conductivity_w_m_k, solar_transmittance: item.solar_transmittance, solar_reflectance_front: item.solar_reflectance_front, solar_reflectance_back: item.solar_reflectance_back, visible_transmittance: item.visible_transmittance, visible_reflectance_front: item.visible_reflectance_front, visible_reflectance_back: item.visible_reflectance_back, infrared_transmittance: item.infrared_transmittance, infrared_emissivity_front: item.infrared_emissivity_front, infrared_emissivity_back: item.infrared_emissivity_back }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    _ => finish_record!(),
                }
            }),
            47 => dynamic!(gas_materials, source_item, target_item, |item: &native::StateGasMaterial| crate::model::GasMaterial { id: item.id, name: String::new(), thickness_m: item.thickness_m, gas: *item.gas.get() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    _ => finish_record!(),
                }
            }),
            48 => dynamic!(air_system_designs, source_item, target_item, |item: &native::StateAirSystemDesign| crate::model::AirSystemDesign {
                id: item.id, air_loop_id: item.air_loop_id, availability_schedule_id: item.availability_schedule_id,
                setpoint_manager_id: item.setpoint_manager_id, minimum_supply_temperature_c: item.minimum_supply_temperature_c,
                maximum_supply_temperature_c: item.maximum_supply_temperature_c, fan_pressure_pa: item.fan_pressure_pa,
                fan_efficiency: item.fan_efficiency, heating: *item.heating.get(), cooling: *item.cooling.get(),
                economizer: *item.economizer.get(), heat_recovery_effectiveness: *item.heat_recovery_effectiveness.get(),
                terminals: Vec::new(),
            }, {
                match self.substage {
                    0 => items!(&mut target_item.terminals, &source_item.terminals),
                    _ => finish_record!(),
                }
            }),
            _ => return Ok(true),
        }
        Ok(self.lane > CAPTURE_LAST_LANE)
    }


    fn demand(&self,source:&EnergyModelView<'_>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        let mut demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<EnergyModelView<'_>>(),depth:1,..Default::default()};
        macro_rules! rows{($($field:ident).+)=>{{let rows=&source.$($field).+;let target=&self.model.$($field).+;if target.capacity()==0&&!rows.is_empty(){demand.capacity_bytes=backing_bytes(target,rows.len())?;}if self.index<rows.len(){let rank=rows.rank_observation_demand(self.index)?;demand.copy_bytes=demand.copy_bytes.checked_add(rank.copy_bytes).ok_or_else(quote_overflow)?;demand.depth=demand.depth.max(rank.depth);}target.get(self.index).zip(rows.get(self.index))}};}
        macro_rules! child{($target:expr,$source:expr)=>{{if $target.capacity()==0&&!$source.is_empty(){demand.capacity_bytes=backing_bytes($target,$source.len())?;}}};}
        macro_rules! text{($target:expr,$source:expr)=>{{if $target.capacity()==0{demand.capacity_bytes=$source.len();}}};}
        match self.lane{
         0=>text!(&self.model.name,source.name),
         1=>text!(&self.model.version,source.version),
         3=>{if let Some((target,row))=rows!(zones){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         4=>{if let Some((target,row))=rows!(spaces){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         5=>{if let Some((target,row))=rows!(surfaces){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.vertices_m,&row.vertices_m), _=>{}}}},
         6=>{if let Some((target,row))=rows!(fenestrations){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.vertices_m,&row.vertices_m), _=>{}}}},
         7=>{if let Some((target,row))=rows!(materials){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         8=>{if let Some((target,row))=rows!(constructions){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.layer_material_ids,&row.layer_material_ids), _=>{}}}},
         9=>{rows!(people);},
         10=>{rows!(lighting);},
         11=>{rows!(equipment);},
         12=>{rows!(thermostats);},
         13=>{rows!(humidistats);},
         14=>{if let Some((target,row))=rows!(setpoint_managers){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         15=>{rows!(ideal_loads);},
         16=>{rows!(zone_equipment);},
         17=>{if let Some((target,row))=rows!(air_loops){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.terminal_zone_ids,&row.terminal_zone_ids), _=>{}}}},
         18=>{if let Some((target,row))=rows!(plant_loops){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.equipment_ids,&row.equipment_ids), _=>{}}}},
         19=>{rows!(outdoor_air_systems);},
         20=>{rows!(infiltrations);},
         21=>{rows!(mechanical_ventilations);},
         22=>{if let Some((target,row))=rows!(shading_surfaces){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.vertices_m,&row.vertices_m), _=>{}}}},
         23=>{if let Some((target,row))=rows!(space_lists){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.space_ids,&row.space_ids), _=>{}}}},
         24=>{if let Some((target,row))=rows!(thermal_enclosures){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.zone_ids,&row.zone_ids), _=>{}}}},
         25=>{rows!(adjacency_pairs);},
         27=>{if let Some((target,row))=rows!(electrical_load_centers){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.generator_ids,&row.generator_ids),2=>child!(&target.pv_ids,&row.pv_ids),3=>child!(&target.battery_ids,&row.battery_ids), _=>{}}}},
         28=>{rows!(pv_systems);},
         29=>{rows!(battery_storage);},
         30=>{rows!(shw_systems);},
         31=>{rows!(solar_thermal_systems);},
         32=>{rows!(refrigeration_systems);},
         33=>{rows!(water_systems);},
         34=>{rows!(faults);},
         35=>{if let Some((target,row))=rows!(output_variables){match self.substage{0=>text!(&target.name,&row.name),1=>text!(&target.key,&row.key), _=>{}}}},
         36=>{rows!(sizing_objects);},
         37=>{rows!(daylight_zones);},
         38=>{rows!(room_air_models);},
         41=>{rows!(schedules.constants);},
         42=>{rows!(schedules.daily);},
         43=>{rows!(schedules.weekly);},
         44=>{if let Some((target,row))=rows!(schedules.annual){match self.substage{0=>child!(&target.rules,&row.rules),1=>child!(&target.holiday_dates,&row.holiday_dates), _=>{}}}},
         45=>{if let Some((target,row))=rows!(schedules.time_series){match self.substage{0=>child!(&target.values,&row.values), _=>{}}}},
         46=>{if let Some((target,row))=rows!(glazing_materials){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         47=>{if let Some((target,row))=rows!(gas_materials){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
         48=>{if let Some((target,row))=rows!(air_system_designs){match self.substage{0=>child!(&target.terminals,&row.terminals), _=>{}}}},
         26=>{if let Some((target,row))=self.model.airflow_network.as_ref().zip(source.airflow_network){match self.substage{0=>child!(&target.zone_node_ids,&row.zone_node_ids),1=>child!(&target.link_ids,&row.link_ids),_=>{}}}},
         _=>{},
        }
        Ok(demand)
    }
    pub fn step_original(&mut self,source:&EnergyModelView<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{let d=self.demand(source)?;let demand=semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:0,depth:d.depth};let mut construction=std::mem::take(&mut self.construction);let ready=construction.run_flag(cx,demand,||{let complete=self.step_one(source).map_err(|message|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,message))?;Ok((complete,semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()}))});self.construction=construction;ready}

    pub fn construction_terminal_is_empty(&self) -> bool { self.construction.terminal_is_empty() }
    pub fn construction_close_demand(&self) -> RetirementDemand { self.construction.close_demand() }
    pub fn construction_close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> { self.construction.close_step(cx) }
    pub fn finish(self) -> Model {
        assert!(self.construction.terminal_is_empty());
        self.model
    }
}
//#endregion 🧮️RetainedInput

fn quote_overflow()->semio_framework_value::ValueError{semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"native Energy numerical preparation quote overflow")}
fn backing_bytes<T>(_:&Vec<T>,length:usize)->Result<usize,semio_framework_value::ValueError>{length.checked_mul(size_of::<T>()).ok_or_else(quote_overflow)}

#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;
#[cfg(test)]
mod tests {
use super::*;
use std::sync::Arc;
use semio_framework_job::RetainedCloneGrant;
use snapshot::original::EnergyModelSnapshot;
fn document(model: &Model) -> Arc<EnergyModelSnapshot> { Arc::new(EnergyModelSnapshot::from_model(model).unwrap()) }
fn plain_model(snapshot: &EnergyModelSnapshot) -> Model { snapshot.to_reference().unwrap().model }
fn test_effect<R>(grant: RetainedCloneGrant, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> (Option<R>, (usize, usize)) {
 let mut sequence=0; let mut receipt=Default::default();
 let mut cx=StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(u64::MAX,u64::MAX,grant),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);
 let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_original_effect(grant,|_,effect|run(effect)).unwrap());
 assert!(!heap.overflowed); (result.map(|(result,_)|result),(heap.requested_bytes,heap.released_bytes))
}
fn settled_step(poll: semio_framework_value::OriginalRetirementPoll) -> Result<RetainedCloneStep,ValueError> { sim_retirement::energy_poll(poll).map(|step|step.unwrap_or(RetainedCloneStep::Progress(RetainedCloneProgress::default()))) }
#[test]
fn the_bounded_capture_reproduces_every_model_field_including_run_period_and_schedules() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut model = crate::examples::bestest_600::model();
    model.run_period.start_month = law["runPeriod"]["startMonth"].as_u64().unwrap() as u8;
    model.run_period.start_day = law["runPeriod"]["startDay"].as_u64().unwrap() as u8;
    model.run_period.end_month = law["runPeriod"]["endMonth"].as_u64().unwrap() as u8;
    model.run_period.end_day = law["runPeriod"]["endDay"].as_u64().unwrap() as u8;
    let snapshot = document(&model);
    let view = snapshot.model.read();
    let mut census = CaptureCensus::new();
    while !census.step_one(&view).expect("census admits the case model") {}
    let mut capture = ModelCapture::new();
    while !capture.step_one(&view).expect("capture copies the case model") {}
    let captured = capture.finish();
    assert!(!captured.schedules.constants.is_empty() || !captured.schedules.daily.is_empty(), "the case model carries schedules");
    assert_eq!(captured, plain_model(&snapshot), "the captured model equals the base document model field for field");
}

#[test]
fn capture_admission_rejects_item_and_byte_max_plus_one_before_mount() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap();
    assert_eq!(schema["properties"]["overflow"]["const"], law["overflow"]);
    assert_eq!(law["maximumItems"].as_u64().unwrap() as usize, MAXIMUM_CAPTURE_ITEMS);
    assert_eq!(law["maximumBytes"].as_u64().unwrap() as usize, MAXIMUM_CAPTURE_BYTES);
    let mut items = CaptureCensus { lane: 0, index: 0, items: law["maximumItems"].as_u64().unwrap() as usize, bytes: 0 };
    assert_eq!(items.charge_backing(1, 0), Err("energy.session.capture-admission-exceeded"));
    let mut bytes = CaptureCensus { lane: 0, index: 0, items: 0, bytes: law["maximumBytes"].as_u64().unwrap() as usize };
    assert_eq!(bytes.charge_backing(1, 1), Err("energy.session.capture-admission-exceeded"));
}

#[test]
fn dynamic_record_capture_mutation_is_one_record_character_or_item_per_grant() {
    let mut source = Model::default();
    source.surfaces.try_reserve_exact(1).unwrap();
    let mut name = String::new();
    name.try_reserve_exact(8).unwrap();
    name.push_str("Wände");
    let mut vertices_m = Vec::new();
    vertices_m.try_reserve_exact(3).unwrap();
    vertices_m.extend([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
    source.surfaces.push(crate::model::Surface {
        id: crate::model::EntityId(1),
        name,
        zone_id: crate::model::EntityId(2),
        class: crate::model::SurfaceClass::ExteriorWall,
        vertices_m,
        construction_id: crate::model::EntityId(3),
        outside_boundary_condition: crate::model::OutsideBoundary::OutdoorAir,
        sun_exposed: true,
        wind_exposed: true,
        multiplier: 1,
    });
    let snapshot = document(&source);
    let view = snapshot.model.read();
    let row = view.surfaces.get(0).expect("received surface");
    let items = row.name.capacity() + row.vertices_m.capacity();
    let bytes = row.name.capacity() + row.vertices_m.capacity() * size_of::<[f64; 3]>();
    let mut census = CaptureCensus { lane: 5, index: 0, items: 0, bytes: 0 };
    assert!(!census.step_one(&view).unwrap());
    assert_eq!((census.items, census.bytes), (items, bytes));
    assert!(!census.step_one(&view).unwrap());
    assert_eq!((census.items, census.bytes), (items + 1, bytes + size_of::<crate::snapshot::state::StateSurface>()));
    let mut capture = ModelCapture::new();
    capture.lane = 5;
    for _ in 0..64 {
        let before = capture.model.surfaces.len() + capture.model.surfaces.first().map_or(0, |surface| surface.name.chars().count() + surface.vertices_m.len());
        capture.step_one(&view).unwrap();
        let after = capture.model.surfaces.len() + capture.model.surfaces.first().map_or(0, |surface| surface.name.chars().count() + surface.vertices_m.len());
        assert!(after.saturating_sub(before) <= 1);
        if capture.lane > 5 {
            break;
        }
    }
    assert_eq!(capture.model.surfaces, source.surfaces);
}

#[test]
fn admitted_capture_source_has_no_whole_record_clone_backdoor() {
    let source = include_str!("🦀️.rs");
    for forbidden in [concat!("item", ".clone()"), concat!("airflow_network", ".clone()"), concat!("ground_temperature", ".clone()")] {
        assert!(!source.contains(forbidden), "whole record mutation survived: {forbidden}");
    }
    assert!(source.contains("capture-nested-vector-reserve"));
}

#[test]
fn partial_capture_closes_one_nested_character_or_item_per_grant() {
    let mut capture = ModelCapture::new();
    capture.model.name = "Gebäude".into();
    capture.model.zones.push(crate::model::Zone { id: crate::model::EntityId(1), name: "Raum".into(), volume_m3: 1.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true });
    let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::new(capture.finish()).unwrap_or_else(|_|panic!("captured Energy model supports original retirement"));
    for index in 0..10000{if close.terminal_is_empty(){return}let d=close.selected_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(step,heap)=test_effect(g,|effect|settled_step(close.step(4096,effect)).unwrap());let step=step.expect("admitted capture close");assert!(step.progress().fits(g));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(index<9999);}

}

}
