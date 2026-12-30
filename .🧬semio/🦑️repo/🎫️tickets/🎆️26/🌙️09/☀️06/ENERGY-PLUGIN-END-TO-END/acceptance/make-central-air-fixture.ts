/** 🧱️ Builds a two-zone acceptance document from the authored BESTEST 600 geometry and explicit system design. */
import {mkdir} from "node:fs/promises";
import {dirname, resolve} from "node:path";

const root=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
const source=resolve(root,"🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
const target=resolve(root,"🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json");
const model=await Bun.file(source).json();
model.name="Two-zone central air acceptance";
model.zones[0].name="North studio";
model.zones.push({...model.zones[0],id:2,name:"South studio",multiplier:2});
const shifted=(points:number[][])=>points.map(([x,y,z])=>[x+12,y,z]);
for(const surface of [...model.surfaces])model.surfaces.push({...surface,id:surface.id+1000,zone_id:2,name:`South ${surface.name}`,vertices_m:shifted(surface.vertices_m)});
for(const window of [...model.fenestrations])model.fenestrations.push({...window,id:window.id+1000,surface_id:window.surface_id+1000,name:`South ${window.name}`,vertices_m:shifted(window.vertices_m)});
for(const collection of ["equipment","infiltrations","thermostats","ideal_loads"])for(const entity of [...model[collection]])model[collection].push({...entity,id:entity.id+1000,zone_id:2});
model.air_loops=[{id:900,name:"Central air acceptance loop",supply_node_id:1,return_node_id:2,design_supply_air_flow_m3_s:0.8,terminal_zone_ids:[1,2]}];
model.setpoint_managers=[{id:902,name:"Central air supply",kind:"Scheduled",schedule_id:4}];
model.schedules.constants.push({id:4,value:18});
model.outdoor_air_systems=[{id:903,air_loop_id:900,min_oa_flow_m3_s:0.1,economizer_enabled:true}];
model.zone_equipment=[{id:904,zone_id:2,equipment_type:"Baseboard",priority:1,heating_capacity_w:500,cooling_capacity_w:0}];
model.air_system_designs=[{id:901,air_loop_id:900,availability_schedule_id:1,setpoint_manager_id:902,minimum_supply_temperature_c:13,maximum_supply_temperature_c:35,fan_pressure_pa:600,fan_efficiency:0.6,heating:{source:"NaturalGas",efficiency:0.9,capacity_w:20000},cooling:{capacity_w:15000,cop:3.2,sensible_heat_ratio:0.75},economizer:"DifferentialDryBulb",heat_recovery_effectiveness:0.7,terminals:[{zone_id:1,supply_flow_m3_s:0.2,reheat:{source:"Electricity",efficiency:1,capacity_w:1500}},{zone_id:2,supply_flow_m3_s:0.3,reheat:null}]}];
await mkdir(dirname(target),{recursive:true});
await Bun.write(target,JSON.stringify({schema:"energy.model",model,referencedModel:null,weatherLink:null,portableWeather:null},null,2)+"\n");
