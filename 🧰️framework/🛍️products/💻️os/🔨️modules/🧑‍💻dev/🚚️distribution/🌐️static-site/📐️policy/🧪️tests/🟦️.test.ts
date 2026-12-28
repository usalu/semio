import Ajv from "ajv";
import { expect, test } from "vitest";
import { STATIC_SITE_PART_BYTES, staticSitePartSizeV1 } from "../🟦️.ts";
import fixture from "./part-sizes.json" with { type: "json" };

test("accepts only positive integer parts up to the static site limit", () => {
  const oracle = new Ajv().compile({ type: "integer", minimum: 1, maximum: fixture.maximum });
  expect(STATIC_SITE_PART_BYTES).toBe(fixture.maximum);
  for (const { bytes, valid } of fixture.cases) {
    expect(oracle(bytes)).toBe(valid);
    expect(staticSitePartSizeV1(bytes)).toBe(valid);
  }
});
