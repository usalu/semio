//! 🏭️ Pump density and the fault boundary of multiple plant loops.
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use semio_s_plugin_energy_engine_calendar::SimDate;
use semio_s_plugin_energy_engine_kernel::{HourWeather,SimulationConfig,SimulationKernel,TimestepFault,TimestepStage,TimestepWork};
use semio_s_plugin_energy_engine_model::{self as model,EntityId,PlantLoopConfig,PlantLoopType};
use semio_s_plugin_energy_engine_precompute::PrecomputedModel;
use semio_s_plugin_energy_engine_site::WeatherRecord;

fn weather()->WeatherRecord {
    WeatherRecord { year:2026,month:1,day:1,hour:0,minute:0,dry_bulb_c:20.0,dew_point_c:10.0,relative_humidity:0.5,atmospheric_pressure_pa:101_325.0,wind_speed_m_s:2.0,wind_direction_deg:0.0,direct_normal_irradiance_w_m2:0.0,diffuse_horizontal_irradiance_w_m2:0.0,horizontal_infrared_w_m2:250.0,precipitation_mm:0.0,snow_depth_mm:0.0 }
}
fn plant(id:u32,temperature:f64)->PlantLoopConfig {
    PlantLoopConfig { id:EntityId(id),name:format!("plant {id}"),loop_type:PlantLoopType::Heating,supply_temperature_c:temperature,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![] }
}
#[test]
fn later_unsupported_loop_fault_keeps_the_earlier_internal_ledger() {
    let mut model=model::test_model_single_zone();
    model.plant_loops=vec![plant(90,60.0),plant(91,101.0)];
    let pre=PrecomputedModel::build(&model,60,60).unwrap();
    let weather=weather();
    let mut state=SimulationKernel::initialize(&model,&pre,&weather);
    let mut work=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0);
    work.set_stage_for_gate(TimestepStage::SecondaryPlant);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut fault=None;
    for _ in 0..100 {
        let before=state.delivered_total.pump_w;
        let turn=work.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,grant);
        if let Some(found)=turn.fault {
            assert_eq!(found,TimestepFault::PlantFluid{entity:91});
            assert!(before>0.0);
            assert_eq!(state.delivered_total.pump_w,before);
            fault=Some(found);
            break;
        }
    }
    assert!(fault.is_some());
    assert!(!work.is_complete());
    while !work.close_step(1) {}
}
#[test]
fn public_kernel_scalar_laws_remain_available() {
    assert!(SimulationKernel::energy_balance_check(1000.0,200.0,800.0)<1e-6);
    let config=SimulationConfig{run_period_start_month:1,run_period_start_day:1,run_period_end_month:1,run_period_end_day:7,..Default::default()};
    assert_eq!(SimulationKernel::run_period(&config).total_hours(),168);
}
