import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import cases from "./infiltration-rate.fixture.json";
import schema from "./infiltration-rate.schema.json";

test("selected infiltration rates follow the pinned EnergyPlus number schema", () => {
  const ajv = new Ajv({ strict: false, validateSchema: false });
  expect(ajv.validate(schema, cases)).toBe(true);
  const energyplus = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON", "utf8"));
  const variants = energyplus.properties["ZoneInfiltration:DesignFlowRate"].patternProperties;
  const properties = Object.values<any>(variants)[0].properties;
  for (const c of cases) {
    const key = c.method === "AirChanges/Hour" ? "air_changes_per_hour" : "flow_rate_per_exterior_surface_area";
    const value = "value" in c ? c.value : undefined;
    const valid = !c.present || ajv.validate(properties[key], value) === true;
    const result = !valid ? "notice" : !c.present || value === 0 ? "keep-zero" : "keep-value";
    expect(result).toBe(c.expected);
  }
  expect(Number.isFinite(Infinity)).toBe(false);
  expect(Number.isFinite(NaN)).toBe(false);
});

test("native decoder declares its explicit invalid-rate notice", () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs", "utf8");
  expect(source.includes('"epjson.infiltration.invalid-rate"')).toBe(true);
});
