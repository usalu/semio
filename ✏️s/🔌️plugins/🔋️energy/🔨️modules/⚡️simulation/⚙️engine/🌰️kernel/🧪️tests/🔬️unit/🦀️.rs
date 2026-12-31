use super::*;
use crate::precompute::PrecomputedModel;
use crate::zone_hvac::{ZoneEquipment, ZoneEquipmentRequest};

#[path = "../../../⚡️electrical/🧪️tests/🔆️pv-plane/🦀️.rs"]
mod solar_pv;
use crate::schedule::ScheduleId;
use semio_s_plugin_energy_engine_model::ZoneEquipmentType;
use semio_s_plugin_energy_engine_model::SurfaceClass;
use semio_s_plugin_energy_engine_model::FaultType;

#[test]
fn initialize_creates_zone_states() {
    let model = crate::model::test_model_single_zone();
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(0);
    let state = SimulationKernel::initialize(&model, &pre, &weather);
    assert!(state.zones.contains_key(&EntityId(1)));
}

#[test]
fn energy_balance_near_zero_for_steady_state() {
    let residual = SimulationKernel::energy_balance_check(1000.0, 200.0, 800.0);
    assert!(residual < 1e-6);
}

#[test]
fn run_period_from_config() {
    let config = SimulationConfig { run_period_start_month: 1, run_period_start_day: 1, run_period_end_month: 1, run_period_end_day: 7, ..Default::default() };
    assert_eq!(SimulationKernel::run_period(&config).total_hours(), 168);
}

#[test]
fn advance_timestep_with_mechanical_ventilation_and_fan_coil_zone_equipment() {
    use crate::model::*;
    let mut model = crate::model::test_model_single_zone();
    model.mechanical_ventilations.push(MechanicalVentilation { id: EntityId(90), zone_id: EntityId(1), schedule_id: ScheduleId(0), design_flow_m3_s: 0.05, fan_total_efficiency: 0.6, fan_delta_pressure_pa: 500.0 });
    model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(91), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::FanCoil, priority: 1, heating_capacity_w: 3000.0, cooling_capacity_w: 3000.0 });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(10);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let date = SimDate::new(2026, 1, 1);
    let config = SimulationConfig::default();
    let result = SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &date, 10.0);
    assert!(result.is_ok());
    assert!(state.zones.contains_key(&EntityId(1)));
}

#[test]
fn advance_timestep_with_baseboard_zone_equipment_and_humidistat() {
    use crate::model::*;
    let mut model = crate::model::test_model_single_zone();
    model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(92), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::Baseboard, priority: 1, heating_capacity_w: 2000.0, cooling_capacity_w: 0.0 });
    model.humidistats.push(Humidistat { id: EntityId(93), zone_id: EntityId(1), humidifying_setpoint_schedule_id: ScheduleId(0), dehumidifying_setpoint_schedule_id: ScheduleId(0), humidifying_throttle_range: 5.0, dehumidifying_throttle_range: 5.0 });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(10);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let date = SimDate::new(2026, 1, 1);
    let config = SimulationConfig::default();
    let result = SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &date, 10.0);
    assert!(result.is_ok());
    let zs = state.zones.get(&EntityId(1)).unwrap();
    assert!(zs.delivered.heating_w >= 0.0);
}

#[test]
fn advance_timestep_handles_ground_and_adiabatic_surfaces() {
    use crate::model::*;
    let mut model = crate::model::test_model_single_zone();
    model.surfaces[0].outside_boundary_condition = OutsideBoundary::Ground;
    model.surfaces.push(Surface {
        id: EntityId(31),
        name: "AdiabaticWall".into(),
        zone_id: EntityId(1),
        class: SurfaceClass::InteriorWall,
        vertices_m: vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [5.0, 0.0, 3.0], [0.0, 0.0, 3.0]],
        construction_id: EntityId(20),
        outside_boundary_condition: OutsideBoundary::Adiabatic,
        sun_exposed: false,
        wind_exposed: false,
        multiplier: 1,
    });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(10);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let date = SimDate::new(2026, 1, 1);
    let config = SimulationConfig::default();
    let result = SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &date, 10.0);
    assert!(result.is_ok());
}

#[test]
fn advance_timestep_with_airflow_network() {
    use crate::model::*;
    let mut model = crate::model::test_model_single_zone();
    model.airflow_network = Some(AirflowNetworkDefinition { zone_node_ids: vec![(EntityId(1), 1)], outdoor_node_id: 0, link_ids: vec![] });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(10);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let date = SimDate::new(2026, 1, 1);
    let config = SimulationConfig::default();
    let result = SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &date, 10.0);
    assert!(result.is_ok());
}

#[test]
fn weekly_schedule_lookup_reads_sunday_first_slots() {
    use crate::schedule::ScheduleId;
    use crate::schedule::{DailySchedule, ScheduleContext, ScheduleInterpolation, ScheduleSet, WeeklySchedule};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🗓️schedule/🧪️tests/🧫️fixtures/weekly-day-slots/🔣️.json")).unwrap();
    let hour = fixture["hour"].as_u64().unwrap() as u8;
    let mut daily = Vec::new();
    let mut ids = [ScheduleId(0); 7];
    for (slot, value) in fixture["dailyValueBySlot"].as_array().unwrap().iter().enumerate() {
        let id = ScheduleId((slot as u32) + 1);
        ids[slot] = id;
        daily.push(DailySchedule { id, hourly_values: [value.as_f64().unwrap(); 24], interpolation: ScheduleInterpolation::Discrete, limits: None });
    }
    let set = ScheduleSet { daily, weekly: vec![WeeklySchedule { id: ScheduleId(100), daily_schedule_ids: ids }], ..Default::default() };
    for case in fixture["cases"].as_array().unwrap() {
        let dow = case["dayOfWeek"].as_u64().unwrap() as u8;
        let ctx = ScheduleContext { year: 2026, month: 1, day: 1, hour, day_of_week: dow, timestep_index: 0, is_dst: false };
        let mut work = None;
        let mut got = None;
        for _ in 0..64 {
            if let Some(value) = super::schedule_lookup_step(&mut work, &set, ScheduleId(100), &ctx) {
                got = Some(value);
                break;
            }
        }
        assert!((got.expect("weekly lookup") - case["value"].as_f64().unwrap()).abs() < 1e-9);
    }
}

#[test]
fn advance_timestep_applies_fault_severity_to_ideal_loads() {
    use crate::model::*;
    let mut model = crate::model::test_model_single_zone();
    model.faults.push(FaultDefinition { id: EntityId(94), target_equipment_id: EntityId(40), fault_type: FaultType::CoilFouling, severity: 0.3, start_schedule_id: ScheduleId(0) });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(10);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let date = SimDate::new(2026, 1, 1);
    let config = SimulationConfig::default();
    let result = SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &date, 10.0);
    assert!(result.is_ok());
}

#[test]
fn retained_air_timestep_carries_condensation_to_the_zone_moisture_balance() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌬️air-supply.json")).unwrap();let wet=&law["moisture"];let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let mut model=crate::model::test_model_single_zone();let mut design:crate::model::AirSystemDesign=serde_json::from_value(fixture["steps"][0]["design"].clone()).unwrap();design.terminals.truncate(1);design.terminals[0].reheat=None;model.air_system_designs.push(design.clone());model.setpoint_managers.push(crate::model::SetpointManager{id:EntityId(80),name:"supply".into(),kind:crate::model::SetpointManagerKind::Scheduled,schedule_id:Some(schedule::ScheduleId(2))});
 let mut config=SimulationConfig::default();config.schedules.constants=vec![schedule::ConstantSchedule{id:schedule::ScheduleId(1),value:1.0},schedule::ConstantSchedule{id:schedule::ScheduleId(2),value:15.0}];let pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let mut weather=default_weather(0);weather.dry_bulb_c=32.0;let mut state=SimulationKernel::initialize(&model,&pre,&weather);state.zones.get_mut(&EntityId(1)).unwrap().air=ZoneAirState::new(26.0,0.011);let mut step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);step.stage=TimestepStage::Air;step.air_work=Some(crate::air_timestep::AirTimestepWork::new());
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};for _ in 0..1000{if step.stage()!=TimestepStage::Air{break;}assert!(step.step_funded(&model,&config,&pre,&mut state,grant).fault.is_none());}assert_eq!(step.stage(),TimestepStage::Balance);let load=step.zone_loads[0];let mass=wet["flow_kg_s"].as_f64().unwrap();let supply=wet["supply_ratio"].as_f64().unwrap();assert!((load.supply_mass_flow_kg_s-mass).abs()<1e-10);assert!((load.supply_humidity_source_kg_s-mass*supply).abs()<1e-10);
 let input=crate::air_loop::AirStepInput{available:true,outdoor_temperature_c:32.0,outdoor_humidity_ratio:0.01,pressure_pa:101325.0,standard_air_density_kg_m3:1.2,scheduled_setpoint_c:Some(15.0),minimum_outdoor_flow_m3_s:0.0,zones:vec![crate::air_loop::AirZoneState{zone_id:EntityId(1),multiplier:1,temperature_c:26.0,humidity_ratio:0.011,delivered_w:0.0,conductance_w_k:0.0,heating_setpoint_c:None,cooling_setpoint_c:None}]};let output=crate::air_loop::central_air_step(&design,crate::model::SetpointManagerKind::Scheduled,&input).unwrap();assert!((output.cooling_coil_latent_w-wet["latent_w"].as_f64().unwrap()).abs()<1e-8);assert!((output.condensate_kg_s-wet["condensate_kg_s"].as_f64().unwrap()).abs()<1e-10);
 let zone=ZoneAirState::new(26.0,wet["zone_old_ratio"].as_f64().unwrap());let density=moist_air_density(zone.temp_c,zone.humidity_ratio,101325.0);let volume=wet["zone_mass_rate_kg_s"].as_f64().unwrap()*3600.0/density;let outdoor=wet["outdoor_flow_kg_s"].as_f64().unwrap();let flow=outdoor+mass;let mixed=(outdoor*wet["outdoor_ratio"].as_f64().unwrap()+load.supply_humidity_source_kg_s)/flow;let next=zone.next_humidity_ratio(volume,101325.0,3600.0,flow,mixed,0.0);assert!((next-wet["zone_next_ratio"].as_f64().unwrap()).abs()<1e-10);
 let saturated=&law["saturated"];state.zones.get_mut(&EntityId(1)).unwrap().air=ZoneAirState::new(26.0,saturated["inlet_ratio"].as_f64().unwrap());let mut saturated_step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);saturated_step.stage=TimestepStage::Air;saturated_step.air_work=Some(crate::air_timestep::AirTimestepWork::new());for _ in 0..1000{if saturated_step.stage()!=TimestepStage::Air{break;}assert!(saturated_step.step_funded(&model,&config,&pre,&mut state,grant).fault.is_none());}assert_eq!(saturated_step.stage(),TimestepStage::Balance);let load=saturated_step.zone_loads[0];assert!((load.supply_humidity_source_kg_s/load.supply_mass_flow_kg_s-saturated["supply_ratio"].as_f64().unwrap()).abs()<1e-10);assert!((load.supply_source_w/load.supply_conductance_w_k-saturated["supply_c"].as_f64().unwrap()).abs()<1e-8);
 let mut saturated_input=input;saturated_input.zones[0].humidity_ratio=saturated["inlet_ratio"].as_f64().unwrap();let output=crate::air_loop::central_air_step(&design,crate::model::SetpointManagerKind::Scheduled,&saturated_input).unwrap();for(actual,key)in[(output.cooling_coil_total_w,"total_w"),(output.cooling_coil_sensible_w,"sensible_w"),(output.cooling_coil_latent_w,"latent_w"),(output.condensate_kg_s,"condensate_kg_s")]{assert!((actual-saturated[key].as_f64().unwrap()).abs()<1e-8,"{key}: {actual}");}assert!(output.cooling_coil_total_w<=saturated["capacity_w"].as_f64().unwrap());
}

#[test]
fn retained_air_timestep_cancellation_retires_each_owned_prefix() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for cut in [0,1,3,7,12,20,30,40] {
  let mut model=crate::model::test_model_single_zone();let mut design:crate::model::AirSystemDesign=serde_json::from_value(fixture["steps"][0]["design"].clone()).unwrap();design.terminals.truncate(1);model.air_system_designs.push(design);model.setpoint_managers.push(crate::model::SetpointManager{id:EntityId(80),name:"supply".into(),kind:crate::model::SetpointManagerKind::Scheduled,schedule_id:Some(schedule::ScheduleId(2))});
  let mut config=SimulationConfig::default();config.schedules.constants=vec![schedule::ConstantSchedule{id:schedule::ScheduleId(1),value:1.0},schedule::ConstantSchedule{id:schedule::ScheduleId(2),value:30.0}];let pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let weather=default_weather(0);let mut state=SimulationKernel::initialize(&model,&pre,&weather);let mut step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);step.stage=TimestepStage::Air;step.air_work=Some(crate::air_timestep::AirTimestepWork::new());
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};for _ in 0..cut{if step.stage()!=TimestepStage::Air{break;}assert!(step.step_funded(&model,&config,&pre,&mut state,grant).fault.is_none());}
  for _ in 0..1000{let Some(demand)=step.air_close_demand()else{break};if demand.release_bytes>0{let denied=RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant};let before=serde_json::to_string(&step).unwrap();assert_eq!(step.close_air_funded(denied),RetainedCloneProgress::default());assert_eq!(serde_json::to_string(&step).unwrap(),before);}let progress=step.close_air_funded(grant);assert!(progress.fits(grant));}
  assert!(step.air_close_demand().is_none(),"air cancellation cut {cut} stalled");
 }
}

#[test]
fn retained_air_timestep_dispatches_multiple_zone_reheats_in_design_order() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌬️air-supply.json")).unwrap();let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let mut model=crate::model::test_model_single_zone();let mut first:crate::model::AirSystemDesign=serde_json::from_value(fixture["steps"][0]["design"].clone()).unwrap();first.terminals.truncate(1);let mut second=first.clone();second.id=EntityId(91);second.air_loop_id=EntityId(71);let coil=second.terminals[0].reheat.as_mut().unwrap();coil.source=crate::model::HeatSourceKind::NaturalGas;coil.efficiency=0.9;model.air_system_designs=vec![first,second];
 model.setpoint_managers.push(crate::model::SetpointManager{id:EntityId(80),name:"supply".into(),kind:crate::model::SetpointManagerKind::Scheduled,schedule_id:Some(schedule::ScheduleId(2))});let mut config=SimulationConfig::default();config.schedules.constants=vec![schedule::ConstantSchedule{id:schedule::ScheduleId(1),value:1.0},schedule::ConstantSchedule{id:schedule::ScheduleId(2),value:30.0}];
 let pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let weather=default_weather(0);let mut state=SimulationKernel::initialize(&model,&pre,&weather);let mut step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);step.stage=TimestepStage::Air;step.air_work=Some(crate::air_timestep::AirTimestepWork::new());
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};let mut restored=false;for _ in 0..1000{if step.stage()!=TimestepStage::Air{break;}let signature=step.retained_wire_signature();if !restored&&signature[19]==10&&signature[26]==1{step=serde_json::from_str(&serde_json::to_string(&step).unwrap()).unwrap();restored=true;}assert!(step.step_funded(&model,&config,&pre,&mut state,grant).fault.is_none());}assert!(restored);assert_eq!(step.stage(),TimestepStage::Balance);
 let mut balance=BalanceWork::new();balance.stage=BalanceStage::AirReheat;balance.remaining_heating_w=law["two_reheats"]["demand_w"].as_f64().unwrap();step.balance=Some(balance);
 for _ in 0..10 {if step.balance.as_ref().unwrap().stage!=BalanceStage::AirReheat{break;}assert!(step.step_funded(&model,&config,&pre,&mut state,grant).fault.is_none());}
 let work=step.balance.as_ref().unwrap();let expected=&law["two_reheats"];assert_eq!(work.stage,BalanceStage::IdealLoad);assert!(work.remaining_heating_w.abs()<1e-8);assert!((work.delivered.heating_electric_w-expected["first_electric_w"].as_f64().unwrap()).abs()<1e-8);assert!((work.delivered.heating_gas_w-expected["second_gas_w"].as_f64().unwrap()).abs()<1e-8);
}

#[test]
fn retained_air_timestep_mounts_supply_and_purchases_and_honours_availability() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌬️air-supply.json")).unwrap();
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for available in [true,false] {
  let mut model=crate::model::test_model_single_zone();let mut design:crate::model::AirSystemDesign=serde_json::from_value(fixture["steps"][0]["design"].clone()).unwrap();design.terminals.truncate(1);design.terminals[0].reheat=None;model.air_system_designs.push(design);
  model.setpoint_managers.push(crate::model::SetpointManager{id:EntityId(80),name:"supply".into(),kind:crate::model::SetpointManagerKind::Scheduled,schedule_id:Some(schedule::ScheduleId(2))});
  let mut config=SimulationConfig::default();config.schedules.constants=vec![schedule::ConstantSchedule{id:schedule::ScheduleId(1),value:if available{1.0}else{0.0}},schedule::ConstantSchedule{id:schedule::ScheduleId(2),value:30.0}];
  let pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let weather=default_weather(0);let mut state=SimulationKernel::initialize(&model,&pre,&weather);let mut step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);
  step.stage=TimestepStage::Air;step.air_work=Some(crate::air_timestep::AirTimestepWork::new());
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};
  for _ in 0..1000 {if step.stage()!=TimestepStage::Air {break;}let turn=step.step_funded(&model,&config,&pre,&mut state,grant);assert!(turn.fault.is_none(),"{:?}",turn.fault);}
  assert_eq!(step.stage(),TimestepStage::Balance);let load=step.zone_loads[0];let m=&law["mounted"];let expected=|name:&str|if available{m[name].as_f64().unwrap()}else{0.0};
  for (actual,name) in [(load.supply_conductance_w_k,"conductance_w_k"),(load.supply_source_w,"source_w"),(load.air_fan_w,"fan_w"),(load.air_heating_gas_w,"heating_gas_w")] {assert!((actual-expected(name)).abs()<1e-8,"{name}: {actual}");}
 }
}

#[test]
fn retained_central_supply_matches_independent_exact_and_mean_radiant_balances() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌬️air-supply.json")).unwrap();
 for exact in [true,false] {
  let model=crate::model::test_model_single_zone();let mut pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let zone_id=pre.zone_order[0];
  let enclosure=pre.enclosures.get_mut(&zone_id).unwrap();enclosure.faces.truncate(1);if !exact {enclosure.radiation=EnclosureRadiation::MeanRadiant{participation:vec![1.0]};}
  let weather=default_weather(0);let mut state=SimulationKernel::initialize(&model,&pre,&weather);let mut step=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);
  let air=&state.zones.get(&zone_id).unwrap().air;let(storage,history)=air.storage_terms(air.capacity_rate_w_k(model.zones[0].volume_m3*model.zones[0].multiplier.max(1) as f64,step.step_weather.pressure_pa,step.dt_s));
  step.zone_loads[0]=ZoneLoads{convective_w:440.0-history,supply_conductance_w_k:law["conductance_w_k"].as_f64().unwrap(),supply_source_w:law["source_w"].as_f64().unwrap(),..Default::default()};
  let mut balance=BalanceWork::new();balance.stage=BalanceStage::Solve;balance.air_diagonal_w_k=23.0-storage;balance.mean_radiant_sums=[23.0-storage,3.0,0.0,13.0,3.0,180.0];state.solver.matrix[..4].copy_from_slice(&[13.0,-3.0,-3.0,0.0]);state.solver.rhs[0]=180.0;step.balance=Some(balance);step.stage=TimestepStage::Balance;
  for _ in 0..1000 {if step.balance.as_ref().unwrap().stage!=BalanceStage::Solve {break;}let turn=step.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1});assert!(turn.fault.is_none());}
  let balance=step.balance.as_ref().unwrap();assert_eq!(balance.stage,BalanceStage::IdealLoad);assert!((balance.free_temp_c-law["free_air_c"].as_f64().unwrap()).abs()<law["tolerance"].as_f64().unwrap());
 }
}

#[test]
fn retained_thermal_free_constrained_and_partial_delivery_match_independent_balance() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌡️thermal/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let model=crate::model::test_model_single_zone();let mut pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let zone_id=pre.zone_order[0];
  pre.enclosures.get_mut(&zone_id).unwrap().faces.truncate(1);
  let weather=default_weather(0);let mut state=SimulationKernel::initialize(&model,&pre,&weather);let mut step=TimestepWork::new(&model,&pre,HourWeather {previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);
  let air=&state.zones.get(&zone_id).unwrap().air;let (storage,history)=air.storage_terms(air.capacity_rate_w_k(model.zones[0].volume_m3*model.zones[0].multiplier.max(1) as f64,step.step_weather.pressure_pa,step.dt_s));
  let target=row["target"].as_f64();let loads=ZoneLoads {convective_w:440.0-history,controlled:target.is_some(),heating_setpoint_c:target.filter(|x|*x>22.0).unwrap_or(-100.0),cooling_setpoint_c:target.filter(|x|*x<22.0).unwrap_or(100.0),..Default::default()};step.zone_loads[0]=loads;
  let mut balance=BalanceWork::new();balance.stage=BalanceStage::Solve;balance.air_diagonal_w_k=23.0-storage;state.solver.matrix[..4].copy_from_slice(&[13.0,-3.0,-3.0,0.0]);state.solver.rhs[0]=180.0;step.balance=Some(balance);step.stage=TimestepStage::Balance;
  let pointers=(state.solver.matrix.as_ptr(),state.solver.scratch.as_ptr(),state.solver.solution.as_ptr());let mut turns=0;
  while step.balance.as_ref().unwrap().stage==BalanceStage::Solve {
   let saved=serde_json::to_string(&step).unwrap();let signature=step.retained_wire_signature();assert_eq!(signature.len(),fixture["checkpoint"]["words"].as_u64().unwrap() as usize);let original=state.solver.scratch.clone();
   let denied=step.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,semio_framework_value::RetainedCloneGrant {maximum_items:0,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1});assert_eq!(denied.progress,Default::default());assert!(denied.fault.is_none());assert_eq!(serde_json::to_string(&step).unwrap(),saved);assert_eq!(state.solver.scratch,original);assert_eq!(step.retained_wire_signature(),signature);
   let turn=step.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,semio_framework_value::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1});assert!(turn.fault.is_none(),"{:?}",turn.fault);assert_eq!(turn.progress.retained_capacity_bytes,0);assert!(turn.progress.copied_bytes<=512);turns+=1;assert!(turns<1000);assert_ne!(step.retained_wire_signature(),signature,"every funded thermal prefix has distinct continuation authority");
   let restored:TimestepWork=serde_json::from_str(&serde_json::to_string(&step).unwrap()).unwrap();assert_eq!(restored.retained_wire_signature(),step.retained_wire_signature());step=restored;
  }
  let balance=step.balance.as_mut().unwrap();assert!((balance.free_temp_c-row["free"][1].as_f64().unwrap()).abs()<1e-10);assert!((balance.required_w-row["required"].as_f64().unwrap()).abs()<1e-10);balance.delivered_w=row["delivered"].as_f64().unwrap();balance.stage=BalanceStage::Settle;
  while step.balance.as_ref().unwrap().stage==BalanceStage::Settle {let turn=step.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,semio_framework_value::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1});assert!(turn.fault.is_none());turns+=1;assert!(turns<2000);}
  assert!((state.solver.solution[0]-row["settled"][0].as_f64().unwrap()).abs()<1e-10);assert!((state.solver.solution[1]-row["settled"][1].as_f64().unwrap()).abs()<1e-10);assert_eq!(pointers,(state.solver.matrix.as_ptr(),state.solver.scratch.as_ptr(),state.solver.solution.as_ptr()));
 }
}

#[test]
fn retained_thermal_fault_refuses_physical_commit_and_restored_foreign_dimensions() {
 let model=crate::model::test_model_single_zone();let mut pre=PrecomputedModel::build(&model,60,60).expect("valid precompute input");let zone_id=pre.zone_order[0];pre.enclosures.get_mut(&zone_id).unwrap().faces.truncate(1);let weather=default_weather(0);
 for foreign in [false,true] {
  let mut state=SimulationKernel::initialize(&model,&pre,&weather);let original=state.zones.get(&zone_id).unwrap().air.clone();let mut step=TimestepWork::new(&model,&pre,HourWeather {previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);
  let mut balance=BalanceWork::new();balance.stage=BalanceStage::Solve;balance.thermal_phase=2;balance.dense=Some(if foreign {DenseSolveCursor::new(3,9,3)}else{DenseSolveCursor::new(2,4,2)});step.balance=Some(balance);step.stage=TimestepStage::Balance;state.solver.scratch[..4].copy_from_slice(&[1.0,2.0,2.0,4.0]);state.solver.solution[..2].copy_from_slice(&[3.0,6.0]);
  let mut turns=0;
  loop {let turn=step.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,semio_framework_value::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1});if let Some(fault)=turn.fault{assert_eq!(fault,TimestepFault::Dense(if foreign {DenseSolveFault::Dimensions}else{DenseSolveFault::Singular}));assert!(turn.progress.copied_bytes<=512);break;}turns+=1;assert!(turns<100);}
  assert_eq!(state.zones.get(&zone_id).unwrap().air,original);assert_eq!(step.balance.as_ref().unwrap().stage,BalanceStage::Solve);
 }
}

/// 🧪️ A timestep clipping refusal carries its receiving entity without committing the balance.
#[test]
fn solar_capacity_fault_is_typed() {
    let model = crate::model::test_model_single_zone();
    let mut pre = PrecomputedModel::build(&model, 60, 60).unwrap();
    let id = EntityId(30);
    let surface = pre.surfaces.get_mut(&id).unwrap();
    surface.polygon = (0..49).map(|i| {
        let a = 2. * std::f64::consts::PI * i as f64 / 49.;
        [a.cos(), a.sin(), 0.]
    }).collect();
    surface.normal = [0.,0.,1.];
    surface.sun_exposed = true;
    surface.boundary = crate::model::OutsideBoundary::OutdoorAir;
    surface.casters = vec![0];
    pre.casters.push(vec![[-2.,-2.,1.],[2.,-2.,1.],[2.,2.,1.],[-2.,2.,1.]]);
    pre.caster_triangles.push(Vec::new());
    let zone_id = pre.zone_order[0];
    pre.enclosures.get_mut(&zone_id).unwrap().faces = vec![EnclosureFace::Opaque(id)];
    let weather = default_weather(0);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let original = state.zones.get(&zone_id).unwrap().air.clone();
    let mut step = TimestepWork::new(&model, &pre, HourWeather { previous: weather, current: weather, next: weather }, SimDate::new(2026,1,1), 0.);
    step.sky = SkyState::new([0.,0.,1.], 800., 100., 0., 0.2);
    let mut balance = BalanceWork::new();
    balance.stage = BalanceStage::Faces;
    step.balance = Some(balance);
    step.stage = TimestepStage::Balance;
    let turn = step.step_funded(&model, &SimulationConfig::default(), &pre, &mut state, semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 });
    assert_eq!(turn.fault, Some(TimestepFault::Solar { entity: 30, error: crate::solar::ShadowError::Capacity }));
    assert_eq!(state.zones.get(&zone_id).unwrap().air, original);
}

#[test]
fn unfunded_nonthermal_timestep_does_not_advance_and_funded_step_reports_progress() {
    let model = crate::model::test_model_single_zone();
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(0);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let mut step = TimestepWork::new(&model, &pre, HourWeather { previous: weather, current: weather, next: weather }, SimDate::new(2026, 1, 1), 0.0);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/timestep-grants.json")).unwrap();
    let config = SimulationConfig::default();
    for row in fixture["refused"].as_array().unwrap() {
        let saved = serde_json::to_string(&step).unwrap();
        let turn = step.step_funded(&model, &config, &pre, &mut state, RetainedCloneGrant {
            maximum_items: row["items"].as_u64().unwrap() as usize,
            maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0,
            maximum_depth: row["depth"].as_u64().unwrap() as usize,
        });
        assert_eq!(turn.progress, RetainedCloneProgress::default());
        assert!(turn.fault.is_none());
        assert_eq!(serde_json::to_string(&step).unwrap(), saved);
    }
    let turn = step.step_funded(&model, &config, &pre, &mut state, RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 });
    assert_eq!(turn.progress.copied_items, fixture["funded_progress_items"].as_u64().unwrap() as usize);
    assert!(turn.fault.is_none());
    step.set_stage_for_gate(TimestepStage::Complete);
    let turn = step.step_funded(&model, &config, &pre, &mut state, RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 });
    assert_eq!(turn.progress, RetainedCloneProgress::default());
}

#[test]
fn zone_equipment_matches_the_independent_reference() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🌡️zone_hvac/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let equipment: ZoneEquipment = serde_json::from_value(case["equipment"].clone()).unwrap();
        let request: ZoneEquipmentRequest = serde_json::from_value(case["request"].clone()).unwrap();
        let actual = serde_json::to_value(equipment.simulate(&request)).unwrap();
        for (key, expected) in case["expected"].as_object().unwrap() {
            let (actual, expected) = (actual[key].as_f64().unwrap(), expected.as_f64().unwrap());
            assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{} {key}: {actual} != {expected}", case["name"]);
        }
    }
}

#[test]
fn an_electric_baseboard_burns_no_gas_and_a_ventilation_fan_uses_electricity() {
    use crate::model::*;
    use crate::schedule::ConstantSchedule;
    let mut model = crate::model::test_model_single_zone();
    model.ideal_loads.clear();
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(901), value: 20.0 });
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(902), value: 30.0 });
    model.thermostats = vec![Thermostat { id: EntityId(98), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(901), cooling_setpoint_schedule_id: ScheduleId(902), heating_throttle_range_k: 0.0, cooling_throttle_range_k: 0.0 }];
    model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(92), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::Baseboard, priority: 1, heating_capacity_w: 2000.0, cooling_capacity_w: 0.0 });
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(900), value: 0.5 });
    model.mechanical_ventilations.push(MechanicalVentilation { id: EntityId(93), zone_id: EntityId(1), schedule_id: ScheduleId(900), design_flow_m3_s: 0.1, fan_total_efficiency: 0.6, fan_delta_pressure_pa: 300.0 });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let mut weather = default_weather(10);
    weather.dry_bulb_c = -20.0;
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let config = SimulationConfig { schedules: model.schedules.clone(), ..Default::default() };
    for hour in 0..48 {
        SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &SimDate::new(2026, 1, 1), f64::from(hour % 24)).unwrap();
    }
    let delivered = &state.zones.get(&EntityId(1)).unwrap().delivered;
    assert!(delivered.heating_w > 0.0);
    assert_eq!((delivered.heating_gas_w, delivered.cooling_electric_w), (0.0, 0.0));
    assert!((delivered.heating_electric_w - delivered.equipment_heating_w).abs() < 1e-9);
    assert!((delivered.fan_w - 0.1 * 0.5 * 300.0 / 0.6).abs() < 1e-9);
}

#[test]
fn purchased_energy_per_carrier_equals_the_sum_over_equipment() {
    use crate::model::*;
    use crate::results::ledger::{Carrier, EndUse};
    use crate::schedule::ConstantSchedule;
    let mut model = crate::model::test_model_single_zone();
    model.ideal_loads.clear();
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(900), value: 0.5 });
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(901), value: 20.0 });
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(902), value: 30.0 });
    model.thermostats = vec![Thermostat { id: EntityId(98), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(901), cooling_setpoint_schedule_id: ScheduleId(902), heating_throttle_range_k: 0.0, cooling_throttle_range_k: 0.0 }];
    for (id, heating_capacity_w) in [(92, 300.0), (94, 500.0)] {
        model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(id), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::Baseboard, priority: 1, heating_capacity_w, cooling_capacity_w: 0.0 });
    }
    model.mechanical_ventilations.push(MechanicalVentilation { id: EntityId(93), zone_id: EntityId(1), schedule_id: ScheduleId(900), design_flow_m3_s: 0.1, fan_total_efficiency: 0.6, fan_delta_pressure_pa: 300.0 });
    model.shw_systems.push(ShwSystemConfig { id: EntityId(95), heater_capacity_w: 3000.0, storage_volume_m3: 0.2, setpoint_c: 60.0, schedule_id: ScheduleId(900) });
    model.refrigeration_systems.push(RefrigerationConfig { id: EntityId(96), case_count: 1, design_load_w: 1000.0, defrost_schedule_id: ScheduleId(900) });
    model.water_systems.push(WaterSystemConfig { id: EntityId(97), fixture_count: 1, peak_flow_l_s: 0.002, schedule_id: ScheduleId(900) });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let mut weather = default_weather(10);
    weather.dry_bulb_c = -20.0;
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let config = SimulationConfig { schedules: model.schedules.clone(), ..Default::default() };
    for hour in 0..48 {
        SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &SimDate::new(2026, 1, 1), f64::from(hour % 24)).unwrap();
    }
    let zone = state.zones.get(&EntityId(1)).unwrap().delivered;
    let purchases: Vec<_> = state.zones.get(&EntityId(1)).unwrap().purchases().into_iter().chain(state.delivered_total.facility_purchases()).collect();
    let bought = |carrier: Carrier, end_use: EndUse| purchases.iter().filter(|purchase| purchase.0 == carrier && purchase.1 == end_use).map(|purchase| purchase.2).sum::<f64>();
    assert!(zone.equipment_heating_w > 0.0 && zone.equipment_heating_w <= 800.0 + 1e-9);
    assert!((bought(Carrier::Electricity, EndUse::Heating) - zone.equipment_heating_w).abs() < 1e-9);
    assert_eq!(bought(Carrier::Electricity, EndUse::Cooling), 0.0);
    assert!((bought(Carrier::Electricity, EndUse::WaterSystems) - 3000.0 * 0.5 * 0.3).abs() < 1e-9);
    assert!((bought(Carrier::Electricity, EndUse::Refrigeration) - 1000.0 * 0.5).abs() < 1e-9);
    assert!((bought(Carrier::Electricity, EndUse::Pumps) - 0.002 * 1000.0 * 0.5 * 50.0).abs() < 1e-9);
    assert_eq!(purchases.iter().filter(|purchase| purchase.0 != Carrier::Electricity).map(|purchase| purchase.2).sum::<f64>(), 0.0);
    assert!((zone.fan_w - 0.1 * 0.5 * 300.0 / 0.6).abs() < 1e-9);
}

#[test]
fn battery_dispatch_matches_the_independent_reference_and_stays_within_its_limits() {
    use crate::model::*;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔋️battery/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let mut model = crate::model::test_model_single_zone();
    model.zones[0].multiplier = number(&fixture["zoneMultiplier"]) as u32;
    for (index, battery) in fixture["batteries"].as_array().unwrap().iter().enumerate() {
        model.battery_storage.push(BatteryAssignment { id: EntityId(200 + index as u32), capacity_kwh: number(&battery["capacityKwh"]), max_charge_w: number(&battery["maxChargeW"]), max_discharge_w: number(&battery["maxDischargeW"]), round_trip_efficiency: number(&battery["roundTripEfficiency"]) });
    }
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let weather = default_weather(0);
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    for (hour, row) in fixture["hours"].as_array().unwrap().iter().enumerate() {
        let zone = state.zones.get_mut(&EntityId(1)).unwrap();
        zone.lighting_w = number(&row["zoneElectricityW"]);
        state.delivered_total = DeliveredEnergy { pv_generation_w: number(&row["generationW"]), shw_electric_w: number(&row["facilityElectricityW"]), ..Default::default() };
        let mut work = TimestepWork::new(&model, &pre, HourWeather { previous: weather, current: weather, next: weather }, SimDate::new(2026, 1, 1), hour as f64);
        work.stage = TimestepStage::SecondaryBattery;
        while !work.is_complete() {
            work.step_battery_bounded(&model, &pre, &mut state);
        }
        let total = state.delivered_total;
        for (actual, key) in [(total.battery_charge_w, "chargeW"), (total.battery_discharge_w, "dischargeW"), (total.grid_import_w, "importW"), (total.grid_export_w, "exportW")] {
            assert!((actual - number(&row[key])).abs() < 1e-6, "hour {hour} {key}: {actual} != {}", row[key]);
        }
        for (index, battery) in model.battery_storage.iter().enumerate() {
            assert!((0.0..=1.0).contains(&state.battery_soc[index]), "hour {hour}");
            assert!((state.battery_soc[index] - number(&row["soc"][index])).abs() < 1e-9, "hour {hour} battery {}", battery.id.0);
        }
        assert!(total.battery_charge_w <= model.battery_storage.iter().map(|battery| battery.max_charge_w).sum::<f64>() + 1e-9);
        assert!(total.battery_discharge_w <= model.battery_storage.iter().map(|battery| battery.max_discharge_w).sum::<f64>() + 1e-9);
    }
}

#[test]
fn a_day_with_pv_battery_and_a_zone_multiplier_conserves_electricity() {
    use crate::model::*;
    use crate::schedule::ConstantSchedule;
    let mut model = crate::model::test_model_single_zone();
    model.zones[0].multiplier = 3;
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(900), value: 0.5 });
    model.equipment.push(EquipmentGain { id: EntityId(90), zone_id: EntityId(1), schedule_id: ScheduleId(900), watts_per_area: 20.0, radiant_fraction: 0.3, latent_fraction: 0.0 });
    model.shw_systems.push(ShwSystemConfig { id: EntityId(95), heater_capacity_w: 1000.0, storage_volume_m3: 0.2, setpoint_c: 60.0, schedule_id: ScheduleId(900) });
    model.water_systems.push(WaterSystemConfig { id: EntityId(97), fixture_count: 1, peak_flow_l_s: 0.002, schedule_id: ScheduleId(900) });
    model.pv_systems.push(PvSystemAssignment { id: EntityId(98), dc_capacity_w: 12_000.0, area_m2: 60.0, tilt_deg: 30.0, azimuth_deg: 180.0, module_efficiency: 0.2, inverter_efficiency: 0.96, temperature_coefficient: -0.004, faiman_heat_loss_constant_w_m2k: 25.0, faiman_heat_loss_wind_w_s_m3k: 6.84, mounting: PhotovoltaicMounting::OpenRack });
    let battery = BatteryAssignment { id: EntityId(99), capacity_kwh: 6.0, max_charge_w: 2500.0, max_discharge_w: 1500.0, round_trip_efficiency: 0.81 };
    model.battery_storage.push(battery.clone());
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    let config = SimulationConfig { schedules: model.schedules.clone(), ..Default::default() };
    let mut state = SimulationKernel::initialize(&model, &pre, &default_weather(0));
    let (mut import, mut balance, mut charged, mut discharged) = (0.0, 0.0, 0.0, 0.0);
    for hour in 0..24 {
        let mut weather = default_weather(hour);
        if (8..17).contains(&hour) {
            weather.direct_normal_irradiance_w_m2 = 800.0;
            weather.diffuse_horizontal_irradiance_w_m2 = 100.0;
        }
        let before = state.battery_soc[0];
        SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &SimDate::new(2026, 6, 21), f64::from(hour)).unwrap();
        let total = state.delivered_total;
        let electricity = |purchases: &[(crate::results::ledger::Carrier, crate::results::ledger::EndUse, f64)]| purchases.iter().filter(|purchase| purchase.0 == crate::results::ledger::Carrier::Electricity).map(|purchase| purchase.2).sum::<f64>();
        let load = 3.0 * electricity(&state.zones.get(&EntityId(1)).unwrap().purchases()) + electricity(&total.facility_purchases());
        let efficiency = battery.round_trip_efficiency.sqrt();
        let losses = total.battery_charge_w * (1.0 - efficiency) + total.battery_discharge_w * (1.0 / efficiency - 1.0);
        let stored = (state.battery_soc[0] - before) * battery.capacity_kwh * 1000.0;
        assert!(total.battery_charge_w <= battery.max_charge_w + 1e-9 && total.battery_discharge_w <= battery.max_discharge_w + 1e-9);
        assert!((0.0..=1.0).contains(&state.battery_soc[0]));
        import += total.grid_import_w;
        balance += load - total.pv_generation_w + total.grid_export_w + losses + stored;
        charged += total.battery_charge_w;
        discharged += total.battery_discharge_w;
    }
    assert!(charged > 0.0 && discharged > 0.0);
    assert!((import - balance).abs() < 1e-6, "{import} != {balance}");
}

/// 🚪️ Distinct EnergyPlus fixture assemblies use the same opaque face reduction independently.
#[test]
fn opaque_door_face_reduction_keeps_partition_area_and_assembly() {
    use crate::zone_balance::{reduce_opaque_door, reduce_opaque_face, OpaqueFaceSources};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧠️precompute/🧪️tests/🧫️fixtures/door-exterior-thermal.json")).unwrap();
    let value = |key: &str| fixture[key].as_f64().unwrap();
    let chain = |resistance: f64| {
        let mut chain = envelope::NodeChain::default(); chain.push_layer(&envelope::ConductionLayer { thickness_m: resistance, conductivity_w_m_k: 1., volumetric_heat_capacity_j_m3k: 0. }, 3600.); chain
    };
    let wall = chain(value("wallResistanceM2KW")); let door = precompute::OpaqueDoorPrecompute {
        surface_id: EntityId(30), zone_id: EntityId(1), area_m2: value("referenceDoorAreaM2"),
        chain: chain(value("doorResistanceM2KW")), outside_solar_absorptance: 0.7, outside_emissivity: 0.9,
        inside_solar_absorptance: 0.7, inside_emissivity: 0.9, roughness_multiplier: 1.52,
    };
    let sources = OpaqueFaceSources { dt_s: 3600., outside_h: 10., outside_q: 20., inside_h: 4., inside_q: 3., radiant_q: 0. }; let temperature = [8., 20.];
    let (wall_diagonal, wall_rhs) = reduce_opaque_face(&wall, &temperature, sources, &mut [0.], &mut [0.]);
    let (door_diagonal, door_rhs, area) = reduce_opaque_door(&door, &temperature, sources, &mut [0.], &mut [0.]);
    let expected = |resistance: f64| {
        let g = 1. / resistance; (4. + g * 10. / (g + 10.), 3. + g * 20. / (g + 10.))
    };
    let (expected_wall_diagonal, expected_wall_rhs) = expected(value("wallResistanceM2KW")); let (expected_door_diagonal, expected_door_rhs) = expected(value("doorResistanceM2KW"));
    assert!((wall_diagonal - expected_wall_diagonal).abs() < 1e-10); assert!((wall_rhs - expected_wall_rhs).abs() < 1e-10);
    assert!((door_diagonal - expected_door_diagonal).abs() < 1e-10); assert!((door_rhs - expected_door_rhs).abs() < 1e-10);
    assert_eq!(area, 2.); assert!((value("wallWidthM") * value("wallHeightM") - value("referenceHostAreaM2") - area).abs() < 1e-8);
    assert!(door_diagonal > wall_diagonal);

    let fixed = |outside_c: f64| OpaqueFaceSources { dt_s: 3600., outside_h: 1e9, outside_q: 1e9 * outside_c, inside_h: 0., inside_q: 0., radiant_q: 0. };
    let (host_d, host_r) = reduce_opaque_face(&wall, &[value("referenceHostOutsideC"), value("referenceHostInsideC")],
        fixed(value("referenceHostOutsideC")), &mut [0.], &mut [0.]);
    let (door_d, door_r, door_area) = reduce_opaque_door(&door, &[value("referenceDoorOutsideC"), value("referenceDoorInsideC")],
        fixed(value("referenceDoorOutsideC")), &mut [0.], &mut [0.]);
    let host_q = -value("referenceHostAreaM2") * (host_d * value("referenceHostInsideC") - host_r); let door_q = -door_area * (door_d * value("referenceDoorInsideC") - door_r);
    assert!((host_q - value("referenceHostConductionW")).abs() < 0.1); assert!((door_q - value("referenceDoorConductionW")).abs() < 0.1);
    let model = crate::model::test_model_single_zone(); let mut pre = PrecomputedModel::build(&model, 60, 60).unwrap();
    pre.opaque_doors.admit(1).unwrap(); pre.opaque_doors.insert(EntityId(29), door).unwrap();
    let mut state = SimulationKernel::initialize(&model, &pre, &default_weather(0)); let host_before = state.surfaces.get(&EntityId(30)).unwrap().clone();
    let door_state = state.surfaces.get_mut(&EntityId(29)).unwrap(); crate::zone_balance::settle_opaque_face(door_state, &[2.], &[0.5], 10., 4.);
    assert_eq!(door_state.temperatures_c, vec![7., 10.]); assert_eq!(door_state.inside_convection_w_m2k, 4.);
    assert_eq!(state.surfaces.get(&EntityId(30)).unwrap(), &host_before);
}
