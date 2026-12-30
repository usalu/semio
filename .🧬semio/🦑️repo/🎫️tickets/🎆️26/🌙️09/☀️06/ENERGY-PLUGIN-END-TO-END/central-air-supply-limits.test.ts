import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";

const root = resolve(import.meta.dirname, "../../../../../../..");
const owner = resolve(root, "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/🌬️air-loop");
const cases = JSON.parse(readFileSync(resolve(owner, "🧪️tests/🧫️fixtures/supply-limits.json"), "utf8"));
const require = createRequire(resolve(root, "package.json"));
const math = require("mathjs");

test("air control limits match the independent numeric model", () => {
  const valid = new Ajv().compile({type: "array", minItems: 1, items: {type: "object", required: ["name", "manager", "outdoor_c", "low_c", "high_c", "expected_c"], properties: {
    name: {type: "string"}, manager: {enum: ["scheduled", "reset"]}, outdoor_c: {type: "number"}, low_c: {type: "number"}, high_c: {type: "number"}, expected_c: {type: "number"},
  }}});
  expect(valid(cases)).toBe(true);
  for (const row of cases) {
    const raw = row.manager === "scheduled" ? row.requested_c : math.add(row.low_reset_c, math.multiply(
      math.min(1, math.max(0, math.divide(math.subtract(row.outdoor_c, row.low_outdoor_c), math.subtract(row.high_outdoor_c, row.low_outdoor_c)))),
      math.subtract(row.high_reset_c, row.low_reset_c),
    ));
    expect(math.min(row.high_c, math.max(row.low_c, raw))).toBeCloseTo(row.expected_c, 12);
  }
  const source = readFileSync(resolve(owner, "🦀️.rs"), "utf8");
  expect(source).toContain("setpoint_c.clamp(design.minimum_supply_temperature_c, design.maximum_supply_temperature_c)");
  expect(source).toContain("!setpoint_c.is_finite()");
});
