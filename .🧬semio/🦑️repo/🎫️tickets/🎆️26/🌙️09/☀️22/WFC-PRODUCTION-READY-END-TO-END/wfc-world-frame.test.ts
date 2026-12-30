import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./wfc-world-frame.schema.json" with { type: "json" };
import cases from "./wfc-world-frame.json" with { type: "json" };
import { paintedWorldFrame } from "./wfc-world-frame.ts";

test("a visible world frame requires differing pixels", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) expect(paintedWorldFrame(Uint8Array.from(row.rgba)), row.id).toBe(row.painted);
});
