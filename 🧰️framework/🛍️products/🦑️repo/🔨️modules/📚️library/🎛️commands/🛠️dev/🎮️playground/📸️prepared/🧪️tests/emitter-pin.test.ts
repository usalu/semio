import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./emitter-pin.json" with { type: "json" };
import { verifyExactPlaygroundEmitterPinV1 } from "../emitter-pin.ts";

test("exact retained Sourcing and CAD pins require held-cut verification", () => {
  expect(new Ajv().validate({ type: "array", items: { type: "object", required: ["variant", "pinned", "exact", "verify"], properties: { variant: { type: "string" }, pinned: { type: "boolean" }, exact: { type: "boolean" }, verify: { type: "boolean" } }, additionalProperties: false } }, rows)).toBe(true);
  for (const row of rows) expect(verifyExactPlaygroundEmitterPinV1(row.variant, row.pinned, row.exact)).toBe(row.verify);
});
