from pathlib import Path
import difflib,hashlib,json
root=Path('.'); ticket=Path(__file__).parent
base=Path('✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine')
files={}
def get(path):
 p=root/path
 if path not in files: files[path]=[p.read_text(),p.read_text()]
 return files[path][1]
def replace(path,old,new,count=None):
 s=get(path); n=s.count(old)
 if not n or (count is not None and n!=count):raise ValueError((str(path),old[:80],n,count))
 files[path][1]=s.replace(old,new)
plant=base/'🏭️plant/🦀️.rs'; test=base/'🏭️plant/🧪️tests/🔬️unit/🦀️.rs'; fixture=base/'🏭️plant/🧪️tests/🧫️fixtures/pump-density.csv'
replace(plant,'glycol_cp_j_per_kg_k, glycol_density, water_cp_j_per_kg_k, water_density','glycol_cp_j_per_kg_k, glycol_density, water_cp_j_per_kg_k, water_density, water_density_bounded')
replace(plant,'impl Pump {\n',"""/// 🚫️ The pure-water loop cannot represent the pump inlet state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantFluidError { Temperature, Mixture }

impl Pump {
""",1)
replace(plant,'pub fn simulate(&self, inlet: PlantStream, requested_flow_kg_s: f64) -> PlantOutput {','pub fn simulate(&self, inlet: PlantStream, requested_flow_kg_s: f64) -> PlantOutput { self.simulate_with_density(inlet, requested_flow_kg_s, RHO_WATER) }\n\n    fn simulate_with_density(&self, inlet: PlantStream, requested_flow_kg_s: f64, density_kg_m3: f64) -> PlantOutput {',1)
replace(plant,'let hydraulic_w = flow * head / RHO_WATER.max(1.0);','let hydraulic_w = flow * head / density_kg_m3;',1)
needle='impl PlantLoopSimulation {\n'
addition="""impl PlantLoopSimulation {
    /// 💧️ Runs the retained pure-water loop within the supported atmospheric-water temperature range.
    pub fn simulate_water_checked(&self, demand_load_w: f64) -> Result<PlantOutput, PlantFluidError> {
        if self.glycol_fraction != 0.0 { return Err(PlantFluidError::Mixture); }
        let cp = water_cp_j_per_kg_k(self.supply.temperature_c);
        let return_t = self.supply.temperature_c - demand_load_w / (self.supply.mass_flow_kg_s.max(0.01) * cp);
        let density = water_density_bounded(return_t).ok_or(PlantFluidError::Temperature)?;
        let pump = self.pump.simulate_with_density(PlantStream::new(return_t, self.return_stream.mass_flow_kg_s), self.supply.mass_flow_kg_s, density);
        Ok(PlantOutput { thermal_power_w: demand_load_w, electrical_power_w: pump.electrical_power_w, outlet: pump.outlet, ..Default::default() })
    }
"""
replace(plant,needle,addition,1)
get(test)
files[test][1]+= """
#[test]
fn checked_plant_water_pump_matches_reference_and_refuses_unsupported_inlet() {
    let pump = Pump { design_head_pa: 200_000.0, design_flow_kg_s: 2.0, motor_efficiency: 0.85, part_load_curve: flat_curve() };
    let mut system = PlantLoopSimulation { supply: PlantStream::new(60.0, 2.0), return_stream: PlantStream::new(50.0, 2.0), pump, glycol_fraction: 0.0 };
    for row in include_str!("../🧫️fixtures/pump-density.csv").lines().skip(1) {
        let values: Vec<f64> = row.split(',').map(|value| value.parse().unwrap()).collect();
        system.supply.temperature_c = values[0];
        assert!((system.simulate_water_checked(0.0).unwrap().electrical_power_w - values[5]).abs() < 1e-8, "{row}");
    }
    system.supply.temperature_c = 101.0;
    assert_eq!(system.simulate_water_checked(0.0), Err(PlantFluidError::Temperature));
    system.supply.temperature_c = 10.0;
    assert_eq!(system.simulate_water_checked(100_000.0), Err(PlantFluidError::Temperature));
    system.glycol_fraction = 0.2;
    assert_eq!(system.simulate_water_checked(0.0), Err(PlantFluidError::Mixture));
    assert!(system.simulate(0.0).electrical_power_w.is_finite());
}
"""
files[fixture]=['',(ticket/'pump-density.fixture.csv').read_text()]
k=base/'🌰️kernel/🏭️commit-and-secondary-systems/🦀️.rs';types=base/'🌰️kernel/📋️timestep-job-types/🦀️.rs'
replace(k,'pub(super) fn step_plant_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) {','pub(super) fn step_plant_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) -> Result<(), TimestepFault> {',1)
replace(k,'self.stage = TimestepStage::SecondaryServiceHotWater;\n            return;','self.stage = TimestepStage::SecondaryServiceHotWater; return Ok(());',1)
replace(k,'let output = loop_simulation.simulate(work.first_load_w);','let output = loop_simulation.simulate_water_checked(work.first_load_w).map_err(|_| TimestepFault::PlantFluid { entity: plant.id.0 })?;',1)
replace(k,'        }\n    }\n\n    pub(super) fn step_pv','        }\n        Ok(())\n    }\n\n    pub(super) fn step_pv',1)
replace(types,'Solar { entity: u32, error: crate::solar::ShadowError },','Solar { entity: u32, error: crate::solar::ShadowError }, PlantFluid { entity: u32 },',1)
replace(types,'Self::Solar { .. } => "solarGeometry",','Self::Solar { .. } => "solarGeometry", Self::PlantFluid { .. } => "plantFluid",',1)
replace(types,'TimestepStage::SecondaryPlant=>self.step_plant_bounded(model,pre,state),','TimestepStage::SecondaryPlant=>if let Err(fault)=self.step_plant_bounded(model,pre,state){return TimestepStep{progress:RetainedCloneProgress{copied_items:1,..Default::default()},fault:Some(fault)}},',1)
replace(k, '        Ok(())\n    }\n\n    pub(super) fn step_pv', '        Ok(()) }\n\n    pub(super) fn step_pv', 1)
ktest=base/'🌰️kernel/🧪️tests/🔬️unit/🦀️.rs'
files[ktest]=[get(ktest), get(ktest)+"\n#[test] fn plant_fluid_fault_preserves_ledger() { for (t,valid) in [(60.0,true),(101.0,false)] { let mut model=crate::model::test_model_single_zone(); model.plant_loops.push(crate::model::PlantLoopConfig{id:EntityId(90),name:\"plant\".into(),loop_type:crate::model::PlantLoopType::Heating,supply_temperature_c:t,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![]}); let pre=PrecomputedModel::build(&model,60,60).unwrap(); let weather=default_weather(0); let mut state=SimulationKernel::initialize(&model,&pre,&weather); let mut work=TimestepWork::new(&model,&pre,HourWeather{previous:weather,current:weather,next:weather},SimDate::new(2026,1,1),0.0); work.stage=TimestepStage::SecondaryPlant; work.plant_work=Some(PlantWork{plant_index:0,stage:PlantStage::Simulate,zone_cursor:0,equipment_cursor:0,total_load_w:0.0,remaining_load_w:0.0,first_load_w:0.0}); let turn=work.step_funded(&model,&SimulationConfig::default(),&pre,&mut state,semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:512,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1}); if valid { assert!(turn.fault.is_none()); assert!((state.delivered_total.pump_w-478.6292059541473).abs()<1e-8); } else { assert_eq!(turn.fault,Some(TimestepFault::PlantFluid{entity:90})); assert_eq!(state.delivered_total.pump_w,0.0); } } }\n"]
model=base/'🔋️model/🚫️refusal/🦀️.rs';run=base/'🧪️sim/🏃️run/🦀️.rs';session=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🦀️.rs')
replace(model,'    OpeningOverlap,\n','    OpeningOverlap,\n    PlantFluid,\n',1);replace(model,'pub const ALL: [Self; 36]', 'pub const ALL: [Self; 37]',1);replace(model,'Self::DoorThermalUnsupported, Self::OpeningOverlap];','Self::DoorThermalUnsupported, Self::OpeningOverlap, Self::PlantFluid];',1);replace(model,'Self::OpeningOverlap => "openingOverlap",','Self::OpeningOverlap => "openingOverlap",\n            Self::PlantFluid => "plantFluid",',1)
replace(run,'if let crate::kernel::TimestepFault::Solar { entity, .. } = fault {\n                self.validation.refuse(crate::model::ModelRule::SolarGeometry, entity);\n            }','match fault {\n                crate::kernel::TimestepFault::Solar { entity, .. } => self.validation.refuse(crate::model::ModelRule::SolarGeometry, entity),\n                crate::kernel::TimestepFault::PlantFluid { entity } => self.validation.refuse(crate::model::ModelRule::PlantFluid, entity),\n                _ => {}\n            }',2)
replace(session,'pub const ALL: [Self; 59]', 'pub const ALL: [Self; 60]',1);replace(session,'Self::ModelRefused(ModelRule::OpeningOverlap)];','Self::ModelRefused(ModelRule::OpeningOverlap), Self::ModelRefused(ModelRule::PlantFluid)];',1);replace(session,'ModelRule::OpeningOverlap => "modelOpeningOverlap",','ModelRule::OpeningOverlap => "modelOpeningOverlap",\n                ModelRule::PlantFluid => "modelPlantFluid",',1);replace(session,'ModelRule::OpeningOverlap => LocalizedLabel::native("Openings overlap on surface {0}", "Öffnungen auf Fläche {0} überschneiden sich"),','ModelRule::OpeningOverlap => LocalizedLabel::native("Openings overlap on surface {0}", "Öffnungen auf Fläche {0} überschneiden sich"),\n                ModelRule::PlantFluid => LocalizedLabel::native("Plant loop {0} has a pump fluid temperature outside the supported range", "Im Anlagenkreis {0} liegt die Pumpenfluidtemperatur außerhalb des unterstützten Bereichs"),',1)
out=ticket/'🗑️generated/pump-water-bridge';out.mkdir(parents=True,exist_ok=True);patch='';manifest=[]
for path,(before,after) in files.items():
 patch+=''.join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path) if before else '/dev/null',tofile='b/'+str(path)))
 manifest.append({'path':str(path),'preimage':hashlib.sha256(before.encode()).hexdigest() if before else None,'postimage':hashlib.sha256(after.encode()).hexdigest()})
(out/'changes.patch').write_text(patch);(out/'manifest.json').write_text(json.dumps({'files':manifest},ensure_ascii=False,indent=2)+'\n');print('staged',len(manifest))
