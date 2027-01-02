import { expect, test } from "bun:test";
import Ajv from "ajv";
import Decimal from "decimal.js";
import { readFileSync } from "node:fs";
import { designFlow } from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔄️air_exchange/🌬️design-flow/design-flow";
import fixture from "./wall-infiltration.fixture.json";
import schema from "./wall-infiltration.schema.json";

test("the wall-only basis differs from the exterior-area basis", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const wall = designFlow(fixture);
  const all = designFlow({ ...fixture, method: "Flow/ExteriorArea" });
  expect(wall.ok && wall.flowM3s).toBeCloseTo(new Decimal(fixture.magnitude).mul(fixture.geometry.exteriorWallAreaM2).toNumber(), 12);
  expect(all.ok && all.flowM3s).toBeCloseTo(new Decimal(fixture.magnitude).mul(fixture.geometry.exteriorAreaM2).toNumber(), 12);
  expect(wall.ok && wall.flowM3s).toBeCloseTo(fixture.wallExpected, 12);
  expect(all.ok && all.flowM3s).toBeCloseTo(fixture.allExteriorExpected, 12);
});

test("wall-only is not accepted as a whole-exterior method", () => {
  const path = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs";
  const source = readFileSync(path, "utf8");
  expect(source.includes('"Flow/ExteriorArea" | "Flow/ExteriorWallArea"')).toBe(false);
  expect(source).toContain('"epjson.infiltration.method-unsupported"');
});
