
#[test]
fn later_plant_fluid_fault_never_publishes_a_completed_job() {
    use crate::model::{EntityId,PlantLoopConfig,PlantLoopType};
    let mut model=test_model_single_zone();
    model.plant_loops=vec![
        PlantLoopConfig{id:EntityId(90),name:"supported".into(),loop_type:PlantLoopType::Heating,supply_temperature_c:60.0,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![]},
        PlantLoopConfig{id:EntityId(91),name:"unsupported".into(),loop_type:PlantLoopType::Heating,supply_temperature_c:101.0,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![]},
    ];
    let config=SimulationConfig{warmup_days:1,run_period_end_month:1,run_period_end_day:1,environment:SimulationEnvironment::HeatingDesignDay,..Default::default()};
    let mut job=NativeEnergyJob::from_preborn(Engine::job(model,config).unwrap());
    let mut fault=false;
    for _ in 0..1_000_000 {
        match fixture_step(&mut job,StepBudget::new(64,u64::MAX,ENERGY_BATCH_GRANT),Probe::Original) {
            Seen::Fault=>{fault=true;break},
            Seen::Complete(_)=>panic!("a faulting timestep must not publish completed output"),
            Seen::Cancelled=>panic!("faulting job cancelled"),
            _=>{},
        }
    }
    assert!(fault);
    let refusal=job.refusal().expect("the fluid fault retains its typed refusal");
    assert_eq!(refusal.rule,crate::model::ModelRule::PlantFluid);
    assert_eq!(refusal.entity,91);
    job.close_original();
}
