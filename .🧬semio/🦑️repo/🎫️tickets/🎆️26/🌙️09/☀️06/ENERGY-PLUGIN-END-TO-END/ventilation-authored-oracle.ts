import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020.js";
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const here = import.meta.dirname, fixture = read(`${here}/ventilation-authored-fixture.json`);
const fixtureSchema = read(`${here}/ventilation-authored-fixture.schema.json`);
const validFixture = new Ajv2020().compile(fixtureSchema);
if (!validFixture(fixture)) throw Error(JSON.stringify(validFixture.errors));
const schema = read(`${here}/🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON`);
const energy = new Ajv({strict:false}).compile(schema.properties["ZoneVentilation:DesignFlowRate"]);
const base = "/Users/ueli/.l/3f08/c/e4eedb829d55/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures";
for (const n of [650, 950]) {
  const model = read(`${base}/🏛️bestest-${n}/🔋️model.json`), native = fixture.native;
  const vent = model.mechanical_ventilations[0], zone = model.zones.find((z: any) => z.id === vent.zone_id), daily = model.schedules.daily.find((s: any) => s.id === vent.schedule_id);
  for (const key of ["id", "zone_id", "schedule_id", "design_flow_m3_s", "fan_delta_pressure_pa", "fan_total_efficiency"]) if (vent[key] !== native[key]) throw Error(`${n} ${key}`);
  if (zone.name !== "Zone" || JSON.stringify(daily.hourly_values) !== JSON.stringify(native.schedule) || daily.interpolation !== "Discrete") throw Error(`${n} references`);
}
const db = new Database(":memory:");
const data = [{field: "Through: 12/31"}, {field: "For: AllDays"}, ...fixture.native.schedule.flatMap((value:number, hour:number) => [{field: `Until: ${String(hour+1).padStart(2,"0")}:00`}, {field: String(value)}])];
const scheduleValid = new Ajv({strict:false}).compile(schema.properties["Schedule:Compact"]);
if (!scheduleValid({"Schedule 7": {schedule_type_limits_name: "semio Any Number", data}})) throw Error(JSON.stringify(scheduleValid.errors));
const extracted = db.query(`select cast(json_extract(value, '$.field') as real) as value from json_each(?1) where key >= 3 and key % 2 = 1 order by key`).all(JSON.stringify(data)) as {value:number}[];
if (JSON.stringify(extracted.map(x => x.value)) !== JSON.stringify(fixture.native.schedule)) throw Error("compact schedule");
const first = fixture.cases[0].record;
const restored = {id:Number(fixture.canonicalName.split(" ").at(-1)),zone_id:1,schedule_id:Number(first.schedule_name.split(" ").at(-1)),design_flow_m3_s:first.design_flow_rate,fan_delta_pressure_pa:first.fan_pressure_rise,fan_total_efficiency:first.fan_total_efficiency,schedule:extracted.map(x => x.value)};
if (JSON.stringify(restored) !== JSON.stringify(fixture.native)) throw Error("authored field reconstruction");
const sql = db.query(`select
 lower(json_extract(?1,'$.design_flow_rate_calculation_method'))='flow/zone' and
 lower(json_extract(?1,'$.ventilation_type'))='exhaust' and
 lower(json_extract(?1,'$.density_basis'))='outdoor' and
 json_extract(?1,'$.design_flow_rate')>=0 and json_extract(?1,'$.fan_pressure_rise')>=0 and
 json_extract(?1,'$.fan_total_efficiency')>0 and json_extract(?1,'$.fan_total_efficiency')<=1 and
 json_extract(?1,'$.constant_term_coefficient')=1 and json_extract(?1,'$.temperature_term_coefficient')=0 and
 json_extract(?1,'$.velocity_term_coefficient')=0 and json_extract(?1,'$.velocity_squared_term_coefficient')=0 and
 json_extract(?1,'$.minimum_indoor_temperature')=-100 and json_extract(?1,'$.maximum_indoor_temperature')=100 and
 json_extract(?1,'$.delta_temperature')=-100 and json_extract(?1,'$.minimum_outdoor_temperature')=-100 and
 json_extract(?1,'$.maximum_outdoor_temperature')=100 and json_extract(?1,'$.maximum_wind_speed')=40 and
 json_extract(?1,'$.maximum_indoor_temperature_schedule_name') is null and
 (select count(*) from json_each(?2) where lower(value)=lower(json_extract(?1,'$.zone_or_zonelist_or_space_or_spacelist_name')))=1 and
 (select count(*) from json_each(?3) where lower(value)=lower(json_extract(?1,'$.schedule_name')))=1 as admitted,
 json_extract(?1,'$.design_flow_rate')*json_extract(?1,'$.fan_pressure_rise')/json_extract(?1,'$.fan_total_efficiency') as watts`);
for (const row of fixture.cases) {
  const schemaValid = energy({[fixture.canonicalName]: row.record});
  if (row.id === "zero-efficiency" ? schemaValid : !schemaValid) throw Error(`schema ${row.id} ${JSON.stringify(energy.errors)}`);
  const answer = sql.get(JSON.stringify(row.record), JSON.stringify(row.zoneNames), JSON.stringify(row.scheduleNames)) as {admitted:number;watts:number};
  if (Boolean(answer.admitted) !== row.admit) throw Error(`subset ${row.id}`);
  if (row.admit && Math.abs(answer.watts-row.powerW)>1e-9) throw Error(`power ${row.id}`);
  console.log(`${row.id} PASS`);
}
if (fixture.native.schedule.reduce((a:number,b:number)=>a+b,0)!==13) throw Error("hours");
console.log("650/950 authored values, 13 on hours, and schema/math/refusal vectors PASS");
