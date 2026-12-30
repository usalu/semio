//! 🌬️ Detached draw-through CAV exchange topology candidate; requires preflight and atomic insertion.

use super::*;

pub struct CavPlan<'a> {
    pub prefix: &'a str,
    pub zone_name: &'a str,
    pub availability_schedule_name: &'a str,
    pub always_on_schedule_name: &'a str,
    pub setpoint_schedule_name: &'a str,
    pub setpoint_limits_name: &'a str,
    pub minimum_supply_temperature_c: f64,
    pub maximum_supply_temperature_c: f64,
    pub constant_supply_temperature_c: f64,
    pub flow_m3_s: f64,
    pub fan_pressure_pa: f64,
    pub fan_efficiency: f64,
    pub heating_capacity_w: f64,
    pub heating_efficiency: f64,
}

pub type CavObject = (&'static str, String, Value);

/// 🧩 Builds reference topology only after the caller validates every authored field and name.
pub fn cav_reference_objects(p: &CavPlan<'_>) -> Result<Vec<CavObject>, &'static str> {
    if p.prefix.is_empty() || p.zone_name.is_empty() || p.availability_schedule_name.is_empty() || p.always_on_schedule_name.is_empty() || p.setpoint_schedule_name.is_empty() || p.setpoint_limits_name.is_empty() { return Err("cav-name"); }
    if !(p.flow_m3_s.is_finite() && p.flow_m3_s>0.0 && p.fan_pressure_pa.is_finite() && p.fan_pressure_pa>=0.0 && p.fan_efficiency.is_finite() && p.fan_efficiency>0.0 && p.fan_efficiency<=1.0 && p.heating_capacity_w.is_finite() && p.heating_capacity_w>0.0 && p.heating_efficiency.is_finite() && p.heating_efficiency>0.0 && p.heating_efficiency<=1.0) { return Err("cav-parameters"); }
    if !(p.minimum_supply_temperature_c.is_finite() && p.maximum_supply_temperature_c.is_finite() && p.constant_supply_temperature_c.is_finite() && p.minimum_supply_temperature_c <= p.constant_supply_temperature_c && p.constant_supply_temperature_c <= p.maximum_supply_temperature_c) { return Err("cav-setpoint-limits"); }
    let n=|suffix: &str| format!("{} {suffix}",p.prefix);
    let (source,coil_out,fan_out,demand_in,demand_out,terminal_in,zone_in,zone_air,zone_return)=(n("Supply Inlet"),n("Coil Outlet"),n("Fan Outlet"),n("Demand Inlet"),n("Demand Outlet"),n("Terminal Inlet"),n("Zone Inlet"),n("Zone Air"),n("Zone Return"));
    let (loop_name,branch_list,branch,fan,coil,availability,availability_list,setpoint,mixed)=(n("Loop"),n("Branches"),n("Main Branch"),n("Fan"),n("Heater"),n("Availability"),n("Availability List"),n("Supply Setpoint"),n("Fan Heat Adjustment"));
    let (supply_path,splitter,return_path,mixer,terminal,adu,equipment)=(n("Supply Path"),n("Splitter"),n("Return Path"),n("Mixer"),n("Terminal"),n("ADU"),n("Zone Equipment"));
    let row=|fields: Vec<(String,Value)>| Value::Object(Object::from_iter(fields));
    let many=|fields: Vec<Vec<(String,Value)>>| Value::Array(fields.into_iter().map(|x| Value::Object(Object::from_iter(x))).collect());
    let mut objects=Vec::new();
    let mut add=|kind,name,fields| objects.push((kind,name,row(fields)));
    add("ScheduleTypeLimits",p.setpoint_limits_name.to_string(),vec![field("lower_limit_value",p.minimum_supply_temperature_c),field("upper_limit_value",p.maximum_supply_temperature_c),field("numeric_type","Continuous"),field("unit_type","Temperature")]);
    add("Schedule:Constant",p.setpoint_schedule_name.to_string(),vec![field("schedule_type_limits_name",p.setpoint_limits_name),field("hourly_value",p.constant_supply_temperature_c)]);
    add("AvailabilityManager:Scheduled",availability.clone(),vec![field("schedule_name",p.availability_schedule_name)]);
    add("AvailabilityManagerAssignmentList",availability_list.clone(),vec![("managers".into(),many(vec![vec![field("availability_manager_object_type","AvailabilityManager:Scheduled"),field("availability_manager_name",availability.clone())]]))]);
    add("SetpointManager:Scheduled",setpoint,vec![field("control_variable","Temperature"),field("schedule_name",p.setpoint_schedule_name),field("setpoint_node_or_nodelist_name",fan_out.clone())]);
    add("SetpointManager:MixedAir",mixed,vec![field("control_variable","Temperature"),field("reference_setpoint_node_name",fan_out.clone()),field("fan_inlet_node_name",coil_out.clone()),field("fan_outlet_node_name",fan_out.clone()),field("setpoint_node_or_nodelist_name",coil_out.clone())]);
    add("AirLoopHVAC",loop_name,vec![field("availability_manager_list_name",availability_list),field("branch_list_name",branch_list.clone()),field("design_supply_air_flow_rate",p.flow_m3_s),field("design_return_air_flow_fraction_of_supply_air_flow",1.0),field("supply_side_inlet_node_name",source.clone()),field("demand_side_outlet_node_name",demand_out.clone()),field("demand_side_inlet_node_names",demand_in.clone()),field("supply_side_outlet_node_names",fan_out.clone())]);
    add("BranchList",branch_list,vec![("branches".into(),many(vec![vec![field("branch_name",branch.clone())]]))]);
    add("Branch",branch,vec![("components".into(),many(vec![vec![field("component_object_type","Coil:Heating:Electric"),field("component_name",coil.clone()),field("component_inlet_node_name",source.clone()),field("component_outlet_node_name",coil_out.clone())],vec![field("component_object_type","Fan:ConstantVolume"),field("component_name",fan.clone()),field("component_inlet_node_name",coil_out.clone()),field("component_outlet_node_name",fan_out.clone())]]))]);
    add("Coil:Heating:Electric",coil,vec![field("availability_schedule_name",p.always_on_schedule_name),field("efficiency",p.heating_efficiency),field("nominal_capacity",p.heating_capacity_w),field("air_inlet_node_name",source),field("air_outlet_node_name",coil_out.clone()),field("temperature_setpoint_node_name",coil_out.clone())]);
    add("Fan:ConstantVolume",fan,vec![field("availability_schedule_name",p.availability_schedule_name),field("fan_total_efficiency",p.fan_efficiency),field("pressure_rise",p.fan_pressure_pa),field("maximum_flow_rate",p.flow_m3_s),field("motor_efficiency",0.9),field("motor_in_airstream_fraction",1.0),field("air_inlet_node_name",coil_out),field("air_outlet_node_name",fan_out)]);
    add("AirLoopHVAC:SupplyPath",supply_path,vec![field("supply_air_path_inlet_node_name",demand_in.clone()),("components".into(),many(vec![vec![field("component_object_type","AirLoopHVAC:ZoneSplitter"),field("component_name",splitter.clone())]]))]);
    add("AirLoopHVAC:ZoneSplitter",splitter,vec![field("inlet_node_name",demand_in),("nodes".into(),many(vec![vec![field("outlet_node_name",terminal_in.clone())]]))]);
    add("AirTerminal:SingleDuct:ConstantVolume:NoReheat",terminal.clone(),vec![field("availability_schedule_name",p.always_on_schedule_name),field("air_inlet_node_name",terminal_in),field("air_outlet_node_name",zone_in.clone()),field("maximum_air_flow_rate",p.flow_m3_s)]);
    add("ZoneHVAC:AirDistributionUnit",adu.clone(),vec![field("air_distribution_unit_outlet_node_name",zone_in.clone()),field("air_terminal_object_type","AirTerminal:SingleDuct:ConstantVolume:NoReheat"),field("air_terminal_name",terminal)]);
    add("ZoneHVAC:EquipmentConnections",n("Zone Connections"),vec![field("zone_name",p.zone_name),field("zone_conditioning_equipment_list_name",equipment.clone()),field("zone_air_inlet_node_or_nodelist_name",zone_in),field("zone_air_node_name",zone_air),field("zone_return_air_node_or_nodelist_name",zone_return.clone())]);
    add("ZoneHVAC:EquipmentList",equipment,vec![field("load_distribution_scheme","SequentialLoad"),("equipment".into(),many(vec![vec![field("zone_equipment_object_type","ZoneHVAC:AirDistributionUnit"),field("zone_equipment_name",adu),field("zone_equipment_cooling_sequence",1i64),field("zone_equipment_heating_or_no_load_sequence",1i64)]]))]);
    add("AirLoopHVAC:ReturnPath",return_path,vec![field("return_air_path_outlet_node_name",demand_out.clone()),("components".into(),many(vec![vec![field("component_object_type","AirLoopHVAC:ZoneMixer"),field("component_name",mixer.clone())]]))]);
    add("AirLoopHVAC:ZoneMixer",mixer,vec![field("outlet_node_name",demand_out),("nodes".into(),many(vec![vec![field("inlet_node_name",zone_return)]]))]);
    Ok(objects)
}

use crate::model::{HeatSourceKind, SetpointManagerKind};

pub struct CavAdmission {
    pub prefix: String,
    pub zone_name: String,
    pub availability_schedule_name: String,
    pub setpoint_schedule_name: String,
    pub setpoint_limits_name: String,
    pub always_on_schedule_name: String,
    pub flow_m3_s: f64,
    pub fan_pressure_pa: f64,
    pub fan_efficiency: f64,
    pub heating_capacity_w: f64,
    pub heating_efficiency: f64,
    pub minimum_supply_temperature_c: f64,
    pub maximum_supply_temperature_c: f64,
    pub constant_supply_temperature_c: f64,
}

impl CavAdmission {
    pub fn plan(&self) -> CavPlan<'_> {
        CavPlan { prefix: &self.prefix, zone_name: &self.zone_name, availability_schedule_name: &self.availability_schedule_name,
            always_on_schedule_name: &self.always_on_schedule_name, setpoint_schedule_name: &self.setpoint_schedule_name,
            setpoint_limits_name: &self.setpoint_limits_name, flow_m3_s: self.flow_m3_s, fan_pressure_pa: self.fan_pressure_pa,
            fan_efficiency: self.fan_efficiency, heating_capacity_w: self.heating_capacity_w, heating_efficiency: self.heating_efficiency,
            minimum_supply_temperature_c: self.minimum_supply_temperature_c, maximum_supply_temperature_c: self.maximum_supply_temperature_c,
            constant_supply_temperature_c: self.constant_supply_temperature_c }
    }
}

/// 🔎 Resolves one conservative physical reference subset; output publication still requires collision and identity admission.
pub fn admit_cav(model: &Model) -> Result<CavAdmission, &'static str> {
    let [design] = model.air_system_designs.as_slice() else { return Err("cav.design-count") };
    let [air] = model.air_loops.as_slice() else { return Err("cav.loop-count") };
    let [zone] = model.zones.as_slice() else { return Err("cav.zone-count") };
    let [manager] = model.setpoint_managers.as_slice() else { return Err("cav.manager-count") };
    let [terminal] = design.terminals.as_slice() else { return Err("cav.terminal-count") };
    if design.air_loop_id != air.id || design.setpoint_manager_id != manager.id || terminal.zone_id != zone.id || air.terminal_zone_ids.as_slice() != [zone.id] { return Err("cav.reference"); }
    if design.id.0 != 6001 || air.id.0 != 6000 || zone.id.0 != 1 || manager.id.0 != 6002 || zone.multiplier != 1 || air.supply_node_id != 1 || air.return_node_id != 2 { return Err("cav.zone-or-node"); }
    if !matches!(manager.kind,SetpointManagerKind::Scheduled) { return Err("cav.manager-kind"); }
    let setpoint_id = manager.schedule_id.ok_or("cav.manager-schedule")?;
    if setpoint_id == design.availability_schedule_id { return Err("cav.schedule-shared"); }
    if !model.schedules.daily.is_empty() || !model.schedules.weekly.is_empty() || !model.schedules.annual.is_empty() || !model.schedules.time_series.is_empty() { return Err("cav.schedule-kind"); }
    let mut schedule_ids = std::collections::BTreeSet::new();
    if model.schedules.constants.iter().any(|row| !schedule_ids.insert(row.id.0)) { return Err("cav.schedule-duplicate"); }
    if model.schedules.constants.iter().any(|row| !row.value.is_finite()) { return Err("cav.schedule-nonfinite"); }
    let constant = |id| {
        let mut found = model.schedules.constants.iter().filter(|row| row.id == id);
        let value = found.next()?.value;
        if found.next().is_some() || !value.is_finite() { None } else { Some(value) }
    };
    let temperature = constant(setpoint_id).ok_or("cav.setpoint-schedule")?;
    let availability = constant(design.availability_schedule_id).ok_or("cav.availability-schedule")?;
    if availability != 1.0 { return Err("cav.availability"); }
    let always_id = model.schedules.constants.iter().filter(|row| row.id != setpoint_id && row.id != design.availability_schedule_id && row.value == 1.0).map(|row| row.id).min_by_key(|id| id.0).ok_or("cav.always-schedule")?;
    if !model.thermostats.is_empty()
        || !model.people.is_empty() || !model.lighting.is_empty() || !model.equipment.is_empty() || !model.infiltrations.is_empty()
        || !model.shading_surfaces.is_empty() || !model.humidistats.is_empty() || !model.shw_systems.is_empty()
        || !model.refrigeration_systems.is_empty() || !model.water_systems.is_empty() || !model.solar_thermal_systems.is_empty()
        || !model.electrical_load_centers.is_empty() || !model.pv_systems.is_empty() || !model.battery_storage.is_empty()
        || !model.mechanical_ventilations.is_empty() || model.airflow_network.is_some() { return Err("cav.schedule-consumers"); }
    if !model.ideal_loads.is_empty() || !model.zone_equipment.is_empty() || !model.outdoor_air_systems.is_empty() || !model.plant_loops.is_empty()
        || !model.faults.is_empty() || design.cooling.is_some() || design.economizer.is_some() || design.heat_recovery_effectiveness.is_some() || terminal.reheat.is_some() { return Err("cav.unsupported-equipment"); }
    let heat = design.heating.as_ref().ok_or("cav.heating-missing")?;
    if !matches!(heat.source,HeatSourceKind::Electricity) || !heat.capacity_w.is_finite() || heat.capacity_w <= 0.0 || !heat.efficiency.is_finite() || heat.efficiency <= 0.0 || heat.efficiency > 1.0 { return Err("cav.heating"); }
    if !air.design_supply_air_flow_m3_s.is_finite() || air.design_supply_air_flow_m3_s <= 0.0 || terminal.supply_flow_m3_s != air.design_supply_air_flow_m3_s
        || !design.fan_pressure_pa.is_finite() || design.fan_pressure_pa < 0.0 || !design.fan_efficiency.is_finite() || design.fan_efficiency <= 0.0 || design.fan_efficiency > 1.0 { return Err("cav.fan-or-flow"); }
    if !design.minimum_supply_temperature_c.is_finite() || !design.maximum_supply_temperature_c.is_finite() || temperature < design.minimum_supply_temperature_c || temperature > design.maximum_supply_temperature_c { return Err("cav.bounds"); }
    let prefix = air.name.strip_suffix(" Loop").filter(|value| !value.trim().is_empty()).ok_or("cav.name")?.to_string();
    let zone_name = zone.name.clone();
    if zone_name.trim().is_empty() || !prefix.is_ascii() || !zone_name.is_ascii() || manager.name != format!("{} supply setpoint", air.name) { return Err("cav.name"); }
    Ok(CavAdmission { setpoint_schedule_name:schedule_name(setpoint_id), availability_schedule_name:schedule_name(design.availability_schedule_id),
        setpoint_limits_name:format!("{prefix} Supply Temperature Limits"), always_on_schedule_name:schedule_name(always_id), prefix,zone_name,
        flow_m3_s:air.design_supply_air_flow_m3_s,fan_pressure_pa:design.fan_pressure_pa,fan_efficiency:design.fan_efficiency,
        heating_capacity_w:heat.capacity_w,heating_efficiency:heat.efficiency,minimum_supply_temperature_c:design.minimum_supply_temperature_c,
        maximum_supply_temperature_c:design.maximum_supply_temperature_c,constant_supply_temperature_c:temperature })
}

fn contains_name(value:&Value,name:&str)->bool {
    match value {
        Value::String(text)=>text.eq_ignore_ascii_case(name),
        Value::Array(values)=>values.iter().any(|value|contains_name(value,name)),
        Value::Object(object)=>object.iter().any(|(key,value)|key.eq_ignore_ascii_case(name)||contains_name(value,name)),
        _=>false,
    }
}
fn ascii_values(value:&Value)->bool {
    match value {
        Value::String(text)=>text.is_ascii(),
        Value::Array(values)=>values.iter().all(ascii_values),
        Value::Object(object)=>object.iter().all(|(key,value)|key.is_ascii()&&ascii_values(value)),
        _=>true,
    }
}
pub(super) fn write_cav(document:&mut Object,model:&Model)->Result<(), &'static str> {
    let admitted=admit_cav(model)?;
    let plan=admitted.plan();
    let rows=cav_reference_objects(&plan)?;
    let existing=Value::Object(document.clone());
    if !ascii_values(&existing) { return Err("cav.non-ascii-namespace"); }
    let limits = existing.get("ScheduleTypeLimits").and_then(|v| v.get(SCHEDULE_LIMITS_ANY)).and_then(Value::as_object).ok_or("cav.schedule-owner")?;
    if limits.len() != 2 || limits.get("numeric_type").and_then(Value::as_str) != Some("Continuous") || limits.get("unit_type").and_then(Value::as_str) != Some("Dimensionless") { return Err("cav.schedule-owner"); }
    for name in [&admitted.availability_schedule_name, &admitted.always_on_schedule_name] {
        let row=existing.get("Schedule:Constant").and_then(|v|v.get(name)).ok_or("cav.schedule-owner")?;
        if row.get("hourly_value").and_then(Value::as_f64)!=Some(1.0) || row.get("schedule_type_limits_name").and_then(Value::as_str)!=Some(SCHEDULE_LIMITS_ANY) { return Err("cav.schedule-owner"); }
    }
    let schedule=existing.get("Schedule:Constant").and_then(|v|v.get(&admitted.setpoint_schedule_name)).ok_or("cav.schedule-owner")?;
    if schedule.get("hourly_value").and_then(Value::as_f64)!=Some(admitted.constant_supply_temperature_c) || schedule.get("schedule_type_limits_name").and_then(Value::as_str)!=Some(SCHEDULE_LIMITS_ANY) { return Err("cav.schedule-owner"); }
    if let Some(connections)=existing.get("ZoneHVAC:EquipmentConnections") {
        if connections.as_object().ok_or("cav.connections")?.iter().any(|(_,row)|row.get("zone_name").and_then(Value::as_str).is_some_and(|zone|zone.eq_ignore_ascii_case(&admitted.zone_name))) { return Err("cav.zone-owned"); }
    }
    let nodes=["Supply Inlet","Coil Outlet","Fan Outlet","Demand Inlet","Demand Outlet","Terminal Inlet","Zone Inlet","Zone Air","Zone Return"];
    for suffix in nodes {if contains_name(&existing,&format!("{} {suffix}",admitted.prefix)){return Err("cav.node-collision");}}
    let mut names=Vec::<String>::new();
    for (kind,name,_) in &rows {
        if name.is_empty() || !name.is_ascii() || names.iter().any(|other|other.eq_ignore_ascii_case(name)) { return Err("cav.name-collision"); }
        if !(*kind=="Schedule:Constant" && name.as_str()==admitted.setpoint_schedule_name.as_str()) && contains_name(&existing,name) { return Err("cav.name-collision"); }
        names.push(name.clone());
    }
    let mut next=document.clone();let mut schedules=0;let mut connections=0;
    for (kind,name,row) in rows {
        if kind=="ZoneHVAC:EquipmentConnections" { if row.get("zone_name").and_then(Value::as_str)!=Some(admitted.zone_name.as_str()){return Err("cav.zone-owned");} connections+=1; }
        if !next.contains_key(kind) { next.insert(kind,Value::Object(Object::new())); }
        let group=next.get_mut(kind).and_then(Value::as_object_mut).ok_or("cav.object")?;
        if kind=="Schedule:Constant" && name==admitted.setpoint_schedule_name { schedules+=1; if row.get("hourly_value").and_then(Value::as_f64)!=Some(admitted.constant_supply_temperature_c){return Err("cav.schedule-owner");} }
        else if group.iter().any(|(key,_)|key.eq_ignore_ascii_case(&name)){return Err("cav.name-collision");}
        group.insert(name,row);
    }
    if schedules!=1 || connections!=1 {return Err("cav.incomplete");}
    *document=next;Ok(())
}
