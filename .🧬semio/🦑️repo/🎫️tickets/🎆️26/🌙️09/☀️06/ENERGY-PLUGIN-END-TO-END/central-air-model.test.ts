import {expect, test} from "bun:test";
import Ajv from "ajv";
import {produce} from "immer";
import {readFileSync} from "node:fs";

const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = JSON.parse(readFileSync(`${base}/🧬️schema/📸️snapshot/⚡️model/🔣️.json`, "utf8"));
const model = JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json`, "utf8"));
const designs = JSON.parse(readFileSync(`${base}/🧬️schema/📸️snapshot/🧳️state/🧪️tests/🌬️air-design.json`, "utf8")).designs;

test("the model schema persists whole central-air designs", () => {
  const validate = new Ajv({strict:false, strictNumbers:true}).compile(schema);
  const authored = produce(model, (draft:any) => {draft.air_system_designs = designs;});
  expect(validate(authored)).toBe(true);
  const invalid = produce(authored, (draft:any) => {draft.air_system_designs[0].terminals[0].supply_flow_m3_s = 0;});
  expect(validate(invalid)).toBe(false);
  expect(authored.air_system_designs[0].terminals[0].supply_flow_m3_s).toBe(0.2);
});

test("air design authoring labels and units are localized in the model schema", () => {
  const design=schema.$defs.AirSystemDesign;
  for(const field of design.required){const ui=design.properties[field]["x-semio-ui"];expect(ui?.label?.en).toBeTruthy();expect(ui?.label?.de).toBeTruthy();}
  expect(design.properties.minimum_supply_temperature_c["x-semio-ui"].unit).toBe("°C");
  expect(design.properties.fan_pressure_pa["x-semio-ui"].unit).toBe("Pa");
  expect(design.$defs.terminal.properties.supply_flow_m3_s["x-semio-ui"].unit).toBe("m³/s");
});
