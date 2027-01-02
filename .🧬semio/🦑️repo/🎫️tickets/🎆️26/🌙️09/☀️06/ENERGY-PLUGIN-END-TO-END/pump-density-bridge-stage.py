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
replace(plant,'glycol_cp_j_per_kg_k, glycol_density, water_cp_j_per_kg_k, water_density','glycol_cp_j_per_kg_k, water_cp_j_per_kg_k, water_density, water_density_bounded')
replace(plant,'use crate::units::RHO_WATER;\n','')
replace(plant,'impl Pump {\n',"""/// 🚫️ Fluid density or temperature cannot be represented by the checked pump model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantFluidError { Temperature, Density, Mixture }

impl Pump {
""",1)
replace(plant,'pub fn simulate(&self, inlet: PlantStream, requested_flow_kg_s: f64) -> PlantOutput {','pub fn simulate(&self, inlet: PlantStream, requested_flow_kg_s: f64, density_kg_m3: f64) -> Result<PlantOutput, PlantFluidError> {\n        if !density_kg_m3.is_finite() || density_kg_m3 <= 0.0 { return Err(PlantFluidError::Density); }',1)
replace(plant,'let hydraulic_w = flow * head / RHO_WATER.max(1.0);','let hydraulic_w = flow * head / density_kg_m3;',1)
replace(plant,'PlantOutput { thermal_power_w: 0.0, electrical_power_w: hydraulic_w / motor_eta, gas_power_w: 0.0, outlet: PlantStream::new(inlet.temperature_c, flow), heat_rejection_w: hydraulic_w * (1.0 - motor_eta) }','Ok(PlantOutput { thermal_power_w: 0.0, electrical_power_w: hydraulic_w / motor_eta, gas_power_w: 0.0, outlet: PlantStream::new(inlet.temperature_c, flow), heat_rejection_w: hydraulic_w * (1.0 - motor_eta) })',1)
replace(plant,'pub fn simulate(&self, demand_load_w: f64) -> PlantOutput {\n        let rho = if self.glycol_fraction > 0.0 { glycol_density(self.supply.temperature_c, self.glycol_fraction) } else { water_density(self.supply.temperature_c) };','pub fn simulate(&self, demand_load_w: f64) -> Result<PlantOutput, PlantFluidError> {\n        if !(0.0..=0.6).contains(&self.glycol_fraction) { return Err(PlantFluidError::Mixture); }',1)
replace(plant,'let pump_out = self.pump.simulate(PlantStream::new(return_t, self.return_stream.mass_flow_kg_s), self.supply.mass_flow_kg_s);\n        let _ = rho;\n        PlantOutput { thermal_power_w: demand_load_w, electrical_power_w: pump_out.electrical_power_w, outlet: pump_out.outlet, ..Default::default() }','let water = water_density_bounded(return_t).ok_or(PlantFluidError::Temperature)?;\n        let rho = water * (1.0 - self.glycol_fraction) + 1110.0 * self.glycol_fraction;\n        let pump_out = self.pump.simulate(PlantStream::new(return_t, self.return_stream.mass_flow_kg_s), self.supply.mass_flow_kg_s, rho)?;\n        Ok(PlantOutput { thermal_power_w: demand_load_w, electrical_power_w: pump_out.electrical_power_w, outlet: pump_out.outlet, ..Default::default() })',1)
replace(test,'pump.simulate(inlet, 2.0)','pump.simulate(inlet, 2.0, 998.2).unwrap()',1);replace(test,'pump.simulate(inlet, 8.0)','pump.simulate(inlet, 8.0, 998.2).unwrap()',1)
files[test][1]+= """
#[test]
fn pump_uses_inlet_water_density_for_mass_flow() {
    for row in include_str!("../🧫️fixtures/pump-density.csv").lines().skip(1) {
        let values: Vec<f64> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let pump = Pump { design_head_pa: values[3], design_flow_kg_s: values[2], motor_efficiency: values[4], part_load_curve: flat_curve() };
        let density = crate::props::water_density_bounded(values[0]).unwrap();
        let output = pump.simulate(PlantStream::new(values[0], values[2]), values[2], density).unwrap();
        assert!((output.electrical_power_w - values[5]).abs() < 1e-8, "{row}");
    }
    let pump = Pump { design_head_pa: 200_000.0, design_flow_kg_s: 2.0, motor_efficiency: 0.85, part_load_curve: flat_curve() };
    assert_eq!(pump.simulate(PlantStream::new(60.0, 2.0), 2.0, f64::NAN), Err(PlantFluidError::Density));
}
"""
files[test][1] += """
#[test]
fn plant_loop_checks_actual_pump_inlet_before_publishing() {
    let pump = Pump { design_head_pa: 200_000.0, design_flow_kg_s: 2.0, motor_efficiency: 0.85, part_load_curve: flat_curve() };
    let mut system = PlantLoopSimulation { supply: PlantStream::new(60.0, 2.0), return_stream: PlantStream::new(50.0, 2.0), pump, glycol_fraction: 0.0 };
    let valid = system.simulate(0.0).unwrap();
    assert!((valid.electrical_power_w - 478.6292059541473).abs() < 1e-8);
    system.supply.temperature_c = 101.0;
    assert_eq!(system.simulate(0.0), Err(PlantFluidError::Temperature));
    system.supply.temperature_c = 10.0;
    assert_eq!(system.simulate(100_000.0), Err(PlantFluidError::Temperature));
    system.supply.temperature_c = 60.0;
    system.glycol_fraction = f64::NAN;
    assert_eq!(system.simulate(0.0), Err(PlantFluidError::Mixture));
}
"""
files[fixture]=['',(ticket/'pump-density.fixture.csv').read_text()]
k=base/'🌰️kernel/🏭️commit-and-secondary-systems/🦀️.rs';types=base/'🌰️kernel/📋️timestep-job-types/🦀️.rs'
replace(k,'pub(super) fn step_plant_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) {','pub(super) fn step_plant_bounded(&mut self, model: &Model, pre: &PrecomputedModel, state: &mut SimulationModel) -> Result<(), TimestepFault> {',1)
replace(k,'self.stage = TimestepStage::SecondaryServiceHotWater;\n            return;','self.stage = TimestepStage::SecondaryServiceHotWater; return Ok(());',1)
replace(k,'let output = loop_simulation.simulate(work.first_load_w);','let output = loop_simulation.simulate(work.first_load_w).map_err(|_| TimestepFault::PlantFluid { entity: plant.id.0 })?;',1)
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
hyd=base/'🌰️kernel/💧️hydronic-plant/🦀️.rs'
replace(hyd,"    pub config: &'a PlantLoopConfig,\n    pub pump: &'a LoopPump,\n    pub equipment: Vec<&'a PlantEquipment>,","    config: &'a PlantLoopConfig,\n    pump: &'a LoopPump,\n    equipment: Vec<&'a PlantEquipment>,",1)
replace(hyd,'use crate::props::water_cp_j_per_kg_k;','use crate::props::{water_cp_j_per_kg_k, water_density_bounded};',1);replace(hyd,'config.design_flow_kg_s > 0.0 && match config.loop_type','config.design_flow_kg_s > 0.0 && water_density_bounded(config.return_temperature_c).is_some() && match config.loop_type',1);replace(hyd,'pump.simulate(PlantStream::new(self.config.return_temperature_c, design_flow), design_flow).electrical_power_w','pump.simulate(PlantStream::new(self.config.return_temperature_c, design_flow), design_flow, water_density_bounded(self.config.return_temperature_c).expect("validated loop temperature")).expect("validated water density").electrical_power_w',1)
out=ticket/'🗑️generated/pump-density-bridge';out.mkdir(parents=True,exist_ok=True);patch='';manifest=[]
for path,(before,after) in files.items():
 patch+=''.join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path) if before else '/dev/null',tofile='b/'+str(path)))
 manifest.append({'path':str(path),'preimage':hashlib.sha256(before.encode()).hexdigest() if before else None,'postimage':hashlib.sha256(after.encode()).hexdigest()})
(out/'changes.patch').write_text(patch);(out/'manifest.json').write_text(json.dumps({'files':manifest},ensure_ascii=False,indent=2)+'\n');print('staged',len(manifest))
