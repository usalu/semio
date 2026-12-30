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
