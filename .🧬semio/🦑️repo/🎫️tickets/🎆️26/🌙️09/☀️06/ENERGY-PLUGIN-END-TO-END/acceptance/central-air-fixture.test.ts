import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {ANY} from "./model.ts";
import {preservesCentralAir} from "./central-air-exchange.ts";

const json=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const at=(path:string)=>join(ANY,path);
const root=resolve(import.meta.dirname,"../../../../../../../..");

test("the standalone two-zone air model matches native snapshot and design schemas",()=>{
 const document=json(at("🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json"));
 const schema=json(at("🧬️schema/📸️snapshot/🔣️.json"));const model=json(at("🧬️schema/📸️snapshot/⚡️model/🔣️.json"));
 const support=["🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json","🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/🔣️.json","🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/📦️blob/🧬️schema/🔣️.json"].map(path=>json(join(root,path)));
 const portable=json(at("🧬️schema/📸️snapshot/🌧️portable-weather/🔣️.json"));const validate=new Ajv({strict:false,schemas:[...support,portable,model]}).compile(schema);
 expect(validate(document)).toBe(true);
 const design=document.model.air_system_designs[0],loop=document.model.air_loops[0];const zone=new Map(document.model.zones.map((value:any)=>[value.id,value]));
 expect(document.model.zones).toHaveLength(2);expect(design.terminals.map((value:any)=>value.zone_id)).toEqual(loop.terminal_zone_ids);
 expect(design.terminals.reduce((sum:number,value:any)=>sum+value.supply_flow_m3_s*(zone.get(value.zone_id) as any).multiplier,0)).toBeCloseTo(loop.design_supply_air_flow_m3_s,12);
 expect(document.model.schedules.constants.some((value:any)=>value.id===design.availability_schedule_id&&value.value>0)).toBe(true);
 expect(document.model.outdoor_air_systems[0].air_loop_id).toBe(loop.id);expect(design.cooling.cop).toBeGreaterThan(1);expect(design.heating.efficiency).toBeGreaterThan(0);
});

test("the native exchange compares central-air data and all referenced collections", () => {
  const document = json(at("🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json"));
  const exported = structuredClone(document);
  expect(preservesCentralAir(document, exported)).toBe(true);
  for (const [collection, field] of [
    ["air_system_designs", "fan_pressure_pa"],
    ["air_loops", "id"],
    ["outdoor_air_systems", "air_loop_id"],
    ["setpoint_managers", "id"],
    ["zones", "id"],
  ] as const) {
    const changed = structuredClone(document);
    expect(typeof changed.model[collection][0][field]).toBe("number");
    changed.model[collection][0][field]++;
    expect(preservesCentralAir(document, changed)).toBe(false);
    delete changed.model[collection];
    expect(preservesCentralAir(document, changed)).toBe(false);
  }
  const scheduleChanged = structuredClone(document);
  scheduleChanged.model.schedules.constants[0].value = 0;
  expect(preservesCentralAir(document, scheduleChanged)).toBe(false);
  delete scheduleChanged.model.schedules;
  expect(preservesCentralAir(document, scheduleChanged)).toBe(false);
  expect(preservesCentralAir(document, null)).toBe(false);
});
