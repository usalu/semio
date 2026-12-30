import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const data=JSON.parse(readFileSync(process.argv[2] ?? new URL("./central-schedule-import-fixture.json",import.meta.url),"utf8"));
const schema={type:"object",required:["cases"],properties:{cases:{type:"array",items:{type:"object",required:["name","document","constantIds","lightScheduleIds","missing","ambiguous"],properties:{name:{type:"string"},document:{type:"object"},constantIds:{type:"array",items:{type:"integer"}},lightScheduleIds:{type:"array",items:{type:"integer"}},missing:{type:"integer"},ambiguous:{type:"integer"}}}}}};
assert.ok(new Ajv().validate(schema,data));
const numeric=n=>{
  const match=/^schedule (\+?[0-9]+)$/i.exec(n);
  const value=match?.[0]===n ? Number(match[1]) : Infinity;
  return value<=0xffffffff ? value : null;
};
for(const c of data.cases){const d=c.document,constants=Object.keys(d["Schedule:Constant"]),compact=Object.keys(d["Schedule:Compact"]),names=[...constants,...compact];const unique=names.filter(n=>names.filter(x=>x.toLowerCase()===n.toLowerCase()).length===1&&(numeric(n)===null||names.filter(x=>numeric(x)===numeric(n)).length===1));const accepted=unique.filter(n=>!compact.includes(n)||d["Schedule:Compact"][n].data.length>0);const find=n=>accepted.find(x=>x.toLowerCase()===n.toLowerCase());const ids=accepted.filter(n=>constants.includes(n)).map(n=>numeric(n)).sort((a,b)=>a-b);let missing=0;const lights=[];for(const row of Object.values(d.Lights)){const n=find(row.schedule_name);if(n===undefined)missing++;else {const z=d.ZoneList?.[row.zone_or_zonelist_or_space_or_spacelist_name]?.zones?.length??1;for(let i=0;i<z;i++)lights.push(numeric(n));}}for(const row of Object.values(d.People??{}))for(const key of ["number_of_people_schedule_name","activity_level_schedule_name"])if(!find(row[key]))missing++;for(const row of Object.values(d["ThermostatSetpoint:DualSetpoint"]??{}))for(const key of ["heating_setpoint_temperature_schedule_name","cooling_setpoint_temperature_schedule_name"])if(!find(row[key]))missing++;lights.sort((a,b)=>a-b);assert.deepEqual(ids,c.constantIds,c.name);assert.deepEqual(lights,c.lightScheduleIds,c.name);assert.equal(names.length-unique.length,c.ambiguous,c.name);assert.equal(missing,c.missing,c.name)}
console.log(`Ajv and independent resolver checked ${data.cases.length} complete epJSON fixture cases`);
