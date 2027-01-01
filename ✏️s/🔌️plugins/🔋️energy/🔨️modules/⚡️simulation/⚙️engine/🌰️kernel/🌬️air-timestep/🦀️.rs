//! 🌬️ Resumable central-air inputs, supply calculation and zone handoff for one balance step.
use super::*;
use super::air_loop::{AirStepInput,AirStepWork,AirZoneState,AirZoneSupply,CentralAir};
use crate::model::SetpointManagerKind;
use std::mem::size_of;

#[derive(Clone,Debug,Serialize,Deserialize,ToValueDerive,FromValueDerive,semio_framework_value::RetireOwned)]
pub(super) struct AirTimestepWork {
    stage: u8,
    design: usize,
    cursor: usize,
    manager: Option<usize>,
    outdoor_flow: f64,
    available: bool,
    scheduled: Option<f64>,
    input: Option<AirStepInput>,
    restored_input: Option<Vec<AirZoneState>>,
    calculation: Option<AirStepWork>,
    output: Option<CentralAir>,
    reheats: Vec<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>,
    restored_reheats: Option<Vec<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>>,
    reheat_capacity: usize,
    final_close: bool,
}

impl AirTimestepWork {
    pub(super) fn new()->Self {Self{stage:0,design:0,cursor:0,manager:None,outdoor_flow:0.0,available:false,scheduled:None,input:None,restored_input:None,calculation:None,output:None,reheats:Vec::new(),restored_reheats:None,reheat_capacity:0,final_close:false}}
    pub(super) fn begin_step(&mut self){self.stage=0;self.design=0;self.cursor=0;self.reheat_capacity=0;}
    pub(super) fn begin_final_close(&mut self){self.final_close=true;}
    pub(super) fn has_reheat(&self)->bool{!self.reheats.is_empty()}
    pub(super) fn reheat(&self,index:usize)->Option<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>{self.reheats.get(index).copied()}
    pub(super) fn signature(&self)->[u64;12]{[self.stage as u64,self.design as u64,self.cursor as u64,self.input.as_ref().map_or(0,|input|input.zones.len()+1) as u64,self.input.as_ref().map_or(0,|input|input.zones.capacity()) as u64,self.calculation.as_ref().map_or(0,|value|value.retained_signature().wrapping_add(1)),self.output.as_ref().map_or(0,|output|output.zones.len()+1) as u64,self.reheats.len() as u64,self.reheats.capacity() as u64,self.restored_input.as_ref().map_or(0,|value|value.len()+1) as u64,self.restored_reheats.as_ref().map_or(0,|value|value.len()+1) as u64,self.final_close as u64]}

    fn close_demand(&self)->semio_framework_value::RetirementDemand {
        if let Some(calculation)=&self.calculation {return calculation.close_demand();}
        if let Some(restored)=&self.restored_reheats {return semio_framework_value::RetirementDemand{release_bytes:if restored.is_empty(){restored.capacity().saturating_mul(size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>())}else{0},depth:1,..Default::default()};}
        if let Some(restored)=&self.restored_input {return semio_framework_value::RetirementDemand{release_bytes:if restored.is_empty(){restored.capacity().saturating_mul(size_of::<AirZoneState>())}else{0},depth:1,..Default::default()};}
        let release_bytes=if let Some(input)=&self.input {if input.zones.is_empty(){input.zones.capacity().saturating_mul(size_of::<AirZoneState>())}else{0}}else if let Some(output)=&self.output {if output.zones.is_empty(){output.zones.capacity().saturating_mul(size_of::<AirZoneSupply>())}else{0}}else if self.reheats.is_empty(){self.reheats.capacity().saturating_mul(size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>())}else{0};
        semio_framework_value::RetirementDemand{release_bytes,depth:1,..Default::default()}
    }

    fn close(&mut self,grant:RetainedCloneGrant)->(bool,RetainedCloneProgress) {
        if grant.maximum_items==0||grant.maximum_depth==0{return (false,Default::default());}
        if let Some(calculation)=&mut self.calculation {let(done,progress)=calculation.close_funded(grant);if done{self.calculation=None;}return(false,progress);}
        if let Some(restored)=&mut self.restored_reheats {
            if restored.pop().is_some(){return(false,RetainedCloneProgress{copied_items:1,..Default::default()});}
            let bytes=restored.capacity().saturating_mul(size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>());if grant.maximum_release_bytes<bytes{return(false,Default::default());}
            self.restored_reheats=None;return(false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()});
        }
        if let Some(restored)=&mut self.restored_input {
            if restored.pop().is_some(){return(false,RetainedCloneProgress{copied_items:1,..Default::default()});}
            let bytes=restored.capacity().saturating_mul(size_of::<AirZoneState>());if grant.maximum_release_bytes<bytes{return(false,Default::default());}
            self.restored_input=None;return(false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()});
        }
        if let Some(input)=&mut self.input {
            if input.zones.pop().is_some(){return(false,RetainedCloneProgress{copied_items:1,..Default::default()});}
            let bytes=input.zones.capacity().saturating_mul(size_of::<AirZoneState>());if grant.maximum_release_bytes<bytes{return(false,Default::default());}
            self.input=None;return(false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()});
        }
        if let Some(output)=&mut self.output {
            if output.zones.pop().is_some(){return(false,RetainedCloneProgress{copied_items:1,..Default::default()});}
            let bytes=output.zones.capacity().saturating_mul(size_of::<AirZoneSupply>());if grant.maximum_release_bytes<bytes{return(false,Default::default());}
            self.output=None;return(false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()});
        }
        if self.reheats.pop().is_some(){return(false,RetainedCloneProgress{copied_items:1,..Default::default()});}
        let bytes=self.reheats.capacity().saturating_mul(size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>());if grant.maximum_release_bytes<bytes{return(false,Default::default());}
        self.reheats=Vec::new();
        (true,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()})
    }
}

impl TimestepWork {
    /// 🧹 Quotes one central-air input or output retirement step.
    pub fn air_close_demand(&self)->Option<semio_framework_value::RetirementDemand>{self.air_work.as_ref().map(AirTimestepWork::close_demand)}

    /// ♻️ Returns one owned air input, output or calculation before the timestep is retired.
    pub fn close_air_funded(&mut self,grant:RetainedCloneGrant)->RetainedCloneProgress {
        let Some(work)=self.air_work.as_mut() else{return Default::default()};let(done,progress)=work.close(grant);if done{self.air_work=None;}progress
    }

    pub(super) fn step_air(&mut self,model:&Model,config:&SimulationConfig,pre:&PrecomputedModel,state:&mut SimulationModel,grant:RetainedCloneGrant)->TimestepStep {
        let mut work=self.air_work.take().unwrap_or_else(AirTimestepWork::new);
        if work.final_close {let(done,progress)=work.close(grant);if done{self.stage=TimestepStage::ZoneCommit;}else{self.air_work=Some(work);}return TimestepStep{progress,fault:None};}
        let result=self.air_unit(&mut work,model,config,pre,state,grant);
        match result {
            Ok((true,progress))=>{self.air_work=Some(work);self.stage=TimestepStage::Balance;TimestepStep{progress,fault:None}},
            Ok((false,progress))=>{self.air_work=Some(work);TimestepStep{progress,fault:None}},
            Err(())=>{self.air_work=Some(work);TimestepStep{progress:Default::default(),fault:Some(TimestepFault::Dense(DenseSolveFault::InvalidSnapshot))}},
        }
    }

    fn air_unit(&mut self,work:&mut AirTimestepWork,model:&Model,config:&SimulationConfig,pre:&PrecomputedModel,state:&mut SimulationModel,grant:RetainedCloneGrant)->Result<(bool,RetainedCloneProgress),()> {
        let done=||Ok((false,RetainedCloneProgress{copied_items:1,..Default::default()}));
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok((false,Default::default()));}
        if work.stage==0 {
            if work.reheats.pop().is_some(){return done();}
            if let Some(load)=self.zone_loads.get_mut(work.cursor) {
                load.supply_conductance_w_k=0.0;load.supply_source_w=0.0;load.supply_mass_flow_kg_s=0.0;load.supply_humidity_source_kg_s=0.0;load.air_fan_w=0.0;load.air_heating_electric_w=0.0;load.air_heating_gas_w=0.0;load.air_cooling_electric_w=0.0;work.cursor+=1;
            } else {work.cursor=0;work.stage=13;}
            return done();
        }
        if work.stage==13 {if let Some(design)=model.air_system_designs.get(work.cursor){work.reheat_capacity=work.reheat_capacity.checked_add(design.terminals.len()).ok_or(())?;work.cursor+=1;}else{work.cursor=0;work.stage=14;}return done();}
        if work.stage==14 {
            if work.reheats.capacity()<work.reheat_capacity {
                let element=size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>();let bytes=work.reheat_capacity.checked_mul(element).ok_or(())?;let old=work.reheats.capacity().checked_mul(element).ok_or(())?;
                if grant.maximum_capacity_bytes<bytes||grant.maximum_release_bytes<old{return Ok((false,Default::default()));}
                let mut reheats=Vec::new();reheats.try_reserve_exact(work.reheat_capacity).map_err(|_|())?;let capacity=reheats.capacity().checked_mul(element).ok_or(())?;if capacity>grant.maximum_capacity_bytes{return Err(());}work.reheats=reheats;work.stage=1;
                return Ok((false,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,released_bytes:old,..Default::default()}));
            }
            work.stage=1;return done();
        }
        let Some(design)=model.air_system_designs.get(work.design) else{return Ok((true,RetainedCloneProgress{copied_items:1,..Default::default()}));};
        match work.stage {
            1=>{
                if let Some(manager)=model.setpoint_managers.get(work.cursor) {if manager.id==design.setpoint_manager_id {work.manager=Some(work.cursor);work.cursor=0;work.stage=2;}else{work.cursor+=1;}}
                else{return Err(());}
            }
            2=>{
                if let Some(outdoor)=model.outdoor_air_systems.get(work.cursor){if outdoor.air_loop_id==design.air_loop_id {work.outdoor_flow+=outdoor.min_oa_flow_m3_s;}work.cursor+=1;}else{work.cursor=0;work.stage=3;}
            }
            3=>{if let Some(value)=schedule_lookup_step(&mut self.schedule_lookup,&config.schedules,design.availability_schedule_id,&self.context){work.available=value>0.0;work.stage=4;}}
            4=>{
                let manager=&model.setpoint_managers[work.manager.ok_or(())?];
                if matches!(manager.kind,SetpointManagerKind::Scheduled) {
                    let id=manager.schedule_id.ok_or(())?;
                    if let Some(value)=schedule_lookup_step(&mut self.schedule_lookup,&config.schedules,id,&self.context){work.scheduled=Some(value);work.stage=5;}
                }else{work.stage=5;}
            }
            5=>{
                let standard_air_density_kg_m3=crate::props::standard_air_density_at_elevation(model.site.elevation_m).ok_or(())?;
                let bytes=design.terminals.len().checked_mul(size_of::<AirZoneState>()).ok_or(())?;
                if grant.maximum_capacity_bytes<bytes{return Ok((false,Default::default()));}
                let mut zones=Vec::new();zones.try_reserve_exact(design.terminals.len()).map_err(|_|())?;
                let capacity=zones.capacity().checked_mul(size_of::<AirZoneState>()).ok_or(())?;
                if capacity>grant.maximum_capacity_bytes{return Err(());}
                work.input=Some(AirStepInput{available:work.available,outdoor_temperature_c:self.step_weather.dry_bulb_c,outdoor_humidity_ratio:self.step_weather.humidity_ratio,pressure_pa:self.step_weather.pressure_pa,standard_air_density_kg_m3,scheduled_setpoint_c:work.scheduled,minimum_outdoor_flow_m3_s:work.outdoor_flow,zones});work.stage=6;
                return Ok((false,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()}));
            }
            6=>{
                let count=design.terminals.len();let source=work.input.as_mut().ok_or(())?;
                if source.zones.capacity()<count||work.restored_input.is_some() {
                    if let Some(restored)=work.restored_input.as_mut(){
                        if restored.len()>source.zones.len(){return Err(());}
                        if restored.capacity()<count {
                            if restored.pop().is_some(){return done();}
                            let bytes=restored.capacity().checked_mul(size_of::<AirZoneState>()).ok_or(())?;if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}
                            work.restored_input=None;return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
                        }
                        if restored.len()<source.zones.len(){let bytes=size_of::<AirZoneState>();if grant.maximum_copy_bytes<bytes{return Ok((false,Default::default()));}restored.push(source.zones[restored.len()]);return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));}
                        let bytes=source.zones.capacity().checked_mul(size_of::<AirZoneState>()).ok_or(())?;if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}
                        source.zones=work.restored_input.take().ok_or(())?;return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
                    }
                    let bytes=count.checked_mul(size_of::<AirZoneState>()).ok_or(())?;if grant.maximum_capacity_bytes<bytes{return Ok((false,Default::default()));}
                    let mut restored=Vec::new();restored.try_reserve_exact(count).map_err(|_|())?;let capacity=restored.capacity().checked_mul(size_of::<AirZoneState>()).ok_or(())?;if capacity>grant.maximum_capacity_bytes{return Err(());}work.restored_input=Some(restored);
                    return Ok((false,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()}));
                }
                if let Some(terminal)=design.terminals.get(work.cursor) {
                    let bytes=size_of::<AirZoneState>();if grant.maximum_copy_bytes<bytes{return Ok((false,Default::default()));}
                    let index=*pre.zone_indices.get(&terminal.zone_id).ok_or(())?;let zone=model.zones.get(index).ok_or(())?;let current=state.zones.get(&terminal.zone_id).ok_or(())?;let loads=*self.zone_loads.get(index).ok_or(())?;
                    let zones=&mut work.input.as_mut().ok_or(())?.zones;zones.push(AirZoneState{zone_id:zone.id,multiplier:zone.multiplier,temperature_c:current.air.temp_c,humidity_ratio:current.air.humidity_ratio,delivered_w:current.previous_supply_w,conductance_w_k:current.free_conductance_w_k,heating_setpoint_c:loads.controlled.then_some(loads.heating_setpoint_c),cooling_setpoint_c:loads.controlled.then_some(loads.cooling_setpoint_c)});work.cursor+=1;
                    return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
                }
                work.cursor=0;work.stage=7;
            }
            7=>{
                let manager=model.setpoint_managers[work.manager.ok_or(())?].kind;
                if let Some((calculation,progress))=AirStepWork::admit(design,manager,work.input.as_ref().ok_or(())?,grant)? {work.calculation=Some(calculation);work.stage=8;return Ok((false,progress));}
                return Ok((false,Default::default()));
            }
            8=>{
                let manager=model.setpoint_managers[work.manager.ok_or(())?].kind;
                let (complete,progress)=work.calculation.as_mut().ok_or(())?.advance_funded(design,manager,work.input.as_ref().ok_or(())?,grant)?;
                if complete {work.stage=9;}
                return Ok((false,progress));
            }
            9=>{let bytes=size_of::<CentralAir>()+size_of::<AirStepWork>();if grant.maximum_copy_bytes<bytes{return Ok((false,Default::default()));}work.output=Some(work.calculation.take().ok_or(())?.finish());work.cursor=0;work.stage=10;return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));}
            10=>{
                if work.reheats.capacity()<work.reheat_capacity||work.restored_reheats.is_some() {
                    let element=size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>();
                    if let Some(restored)=work.restored_reheats.as_mut(){
                        if restored.len()>work.reheats.len(){return Err(());}
                        if restored.capacity()<work.reheat_capacity {
                            if restored.pop().is_some(){return done();}
                            let bytes=restored.capacity().checked_mul(element).ok_or(())?;if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}
                            work.restored_reheats=None;return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
                        }
                        if restored.len()<work.reheats.len(){if grant.maximum_copy_bytes<element{return Ok((false,Default::default()));}restored.push(work.reheats[restored.len()]);return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:element,..Default::default()}));}
                        let bytes=work.reheats.capacity().checked_mul(element).ok_or(())?;if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}
                        work.reheats=work.restored_reheats.take().ok_or(())?;return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
                    }
                    let bytes=work.reheat_capacity.checked_mul(element).ok_or(())?;if grant.maximum_capacity_bytes<bytes{return Ok((false,Default::default()));}
                    let mut restored=Vec::new();restored.try_reserve_exact(work.reheat_capacity).map_err(|_|())?;let capacity=restored.capacity().checked_mul(element).ok_or(())?;if capacity>grant.maximum_capacity_bytes{return Err(());}work.restored_reheats=Some(restored);
                    return Ok((false,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()}));
                }
                let output=work.output.as_mut().ok_or(())?;
                let bytes=size_of::<AirZoneSupply>()+size_of::<(crate::model::AirTerminalDesign,AirZoneSupply,f64)>();if grant.maximum_copy_bytes<bytes{return Ok((false,Default::default()));}
                if let Some(supply)=output.zones.get(work.cursor).copied() {
                    let index=*pre.zone_indices.get(&supply.zone_id).ok_or(())?;let load=self.zone_loads.get_mut(index).ok_or(())?;
                    load.supply_conductance_w_k+=supply.conductance_w_k;load.supply_source_w+=supply.source_w;
                    load.supply_mass_flow_kg_s+=supply.mass_flow_kg_s;load.supply_humidity_source_kg_s+=supply.mass_flow_kg_s*output.supply_humidity_ratio;
                    let terminal=*design.terminals.get(work.cursor).ok_or(())?;if terminal.reheat.is_some(){if work.reheats.len()==work.reheats.capacity(){return Err(());}work.reheats.push((terminal,supply,output.supply_temperature_c));}
                    if work.cursor==0{let multiplier=model.zones.get(index).ok_or(())?.multiplier.max(1) as f64;load.air_fan_w+=output.purchases.fan_w/multiplier;load.air_heating_electric_w+=output.purchases.heating_electric_w/multiplier;load.air_heating_gas_w+=output.purchases.heating_gas_w/multiplier;load.air_cooling_electric_w+=output.purchases.cooling_electric_w/multiplier;}
                    work.cursor+=1;
                    return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
                }else{work.stage=11;}
            }
            11=>{
                let input=work.input.as_mut().ok_or(())?;
                if input.zones.pop().is_none(){let bytes=input.zones.capacity().checked_mul(size_of::<AirZoneState>()).ok_or(())?;if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}input.zones=Vec::new();work.stage=12;return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));}
            }
            12=>{
                let output=work.output.as_mut().ok_or(())?;if output.zones.pop().is_some(){return done();}let bytes=output.zones.capacity().checked_mul(size_of::<AirZoneSupply>()).ok_or(())?;
                if grant.maximum_release_bytes<bytes{return Ok((false,Default::default()));}
                output.zones=Vec::new();work.input=None;work.output=None;work.design+=1;work.cursor=0;work.manager=None;work.outdoor_flow=0.0;work.available=false;work.scheduled=None;work.stage=1;
                return Ok((false,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
            }
            _=>return Err(()),
        }
        done()
    }
}
