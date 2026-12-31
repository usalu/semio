/** 🌬️ Compares actual exchange artifacts against independently specified authored air records. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import law from "./ventilation-authored-fixture.json" with { type: "json" };
import idfLaw from "./ventilation-idf-fixture.json" with { type: "json" };

const record = (model: any) => {
  assert.equal(model.mechanical_ventilations.length, 1);
  const vent = model.mechanical_ventilations[0];
  const daily = model.schedules.daily.filter((row: any) => row.id === vent.schedule_id);
  const zones = model.zones.filter((row: any) => row.id === vent.zone_id);
  assert.equal(daily.length, 1); assert.equal(zones.length, 1);
  return { vent, daily: daily[0], zone: zones[0].name, infiltration: model.infiltrations, infiltrationSchedules: model.infiltrations.map((i: any) => model.schedules.daily.find((s: any) => s.id === i.schedule_id)) };
};
const parseIdf = (text: string) => text.replace(/![^\r\n]*/g, "").split(";").map(r => r.split(",").map(x => x.trim())).filter(r => r[0]);
const sameField = (actual: string, expected: unknown) => expected === undefined ? actual === "" : typeof expected === "number" ? actual !== "" && Number(actual) === expected : actual === expected;
export function compareExchange(model: any, document: any, idf: string, decodedEpjson: any, decodedIdf: any, schema: any) {
  const authored = record(model), vent = authored.vent;
  assert.deepEqual({ ...vent, fan_delta_pressure_pa: 0, fan_total_efficiency: 1 }, { id: 64, zone_id: 1, schedule_id: 7, design_flow_m3_s: 0.4731, fan_total_efficiency: 1, fan_delta_pressure_pa: 0 });
  assert.equal(authored.zone, "Zone"); assert.deepEqual(authored.daily, { id: 7, hourly_values: law.native.schedule, interpolation: "Discrete", limits: null });
  assert.equal(authored.infiltration.length, 1);
  assert.equal(authored.infiltration[0].method, "ScheduledAch"); assert.equal(authored.infiltration[0].design_flow_ach, 0.5);
  const expected = { ...law.cases[0]!.record, fan_pressure_rise: vent.fan_delta_pressure_pa, fan_total_efficiency: vent.fan_total_efficiency };
  const group = document["ZoneVentilation:DesignFlowRate"];
  assert.deepEqual(group, { [law.canonicalName]: expected });
  const check = new Ajv({ strict: false }).compile(schema.properties["ZoneVentilation:DesignFlowRate"]);
  assert.ok(check(group), JSON.stringify(check.errors));
  const daily = document["Schedule:Compact"]?.["Schedule 7"]?.data;
  const expectedDaily = [{ field: "Through: 12/31" }, { field: "For: AllDays" }, ...law.native.schedule.flatMap((value, hour) => [{ field: `Until: ${String(hour + 1).padStart(2, "0")}:00` }, { field: String(value) }])];
  assert.deepEqual(daily, expectedDaily);
  const rows = parseIdf(idf), matches = rows.filter(r => r[0]!.toLowerCase() === "zoneventilation:designflowrate");
  assert.equal(matches.length, 1); assert.equal(matches[0]!.length, idfLaw.fields.length + 1);
  const fields: Record<string, unknown> = { name: law.canonicalName, ...expected };
  idfLaw.fields.forEach((name, i) => assert.ok(sameField(matches[0]![i + 1]!, fields[name]), `IDF ${name}`));
  const schedules = rows.filter(r => r[0]!.toLowerCase() === "schedule:compact" && r[1] === "Schedule 7");
  assert.equal(schedules.length, 1); assert.deepEqual(schedules[0]!.slice(3), expectedDaily.map(x => x.field));
  assert.deepEqual(record(decodedEpjson), authored); assert.deepEqual(record(decodedIdf), authored);
}
if (import.meta.main) {
  const [source, epjson, idf, importedEpjson, importedIdf, schema] = process.argv.slice(2);
  assert.ok(schema, "source.json exported.epJSON exported.idf decoded-epjson.json decoded-idf.json Energy+.schema.epJSON required");
  const json = (file: string) => JSON.parse(readFileSync(file, "utf8"));
  const model = (file: string) => { const data = json(file); return data.model ?? data; };
  compareExchange(model(source!), json(epjson!), readFileSync(idf!, "utf8"), model(importedEpjson!), model(importedIdf!), json(schema));
  console.log("Authored ventilation, daily schedule and separate infiltration preserved through epJSON and IDF");
}
