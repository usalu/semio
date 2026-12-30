import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { STATIC_SITE_PART_BYTES, staticSitePartSizeV1 } from "../🟦️.ts";

test("packed part sizes match the portable boundary and independent schema validator", () => {
  const part = schema.definitions.SplitFile.properties.parts.items.properties.bytes;
  const validate = new Ajv().compile(part);
  expect(STATIC_SITE_PART_BYTES).toBe(20971520);
  for (const { value, valid } of fixture.cases) {
    expect(staticSitePartSizeV1(value)).toBe(valid);
    expect(validate(value)).toBe(valid);
  }
  for (const value of [NaN, Infinity, -Infinity, undefined]) expect(staticSitePartSizeV1(value)).toBe(false);
});
