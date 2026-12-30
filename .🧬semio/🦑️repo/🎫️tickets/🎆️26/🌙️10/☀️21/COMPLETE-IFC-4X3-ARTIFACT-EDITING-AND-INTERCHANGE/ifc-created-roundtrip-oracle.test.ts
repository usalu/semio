import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-created-roundtrip-oracle.schema.json";
import { requireCreatedWallReadbackV1 } from "./ifc-created-roundtrip-oracle";

test("created wall readback contract rejects changed identity or duplicate roots", () => {
  const ajv = new Ajv(), expected = { schema: "IFC4X3_ADD2" as const, expressId: 7, globalId: "0BBBBBBBBBBBBBBBBBBBBB" };
  const row = { ...expected, type: "IFCWALL", matches: 1 };
  expect(ajv.validate(schema, expected)).toBe(true);
  expect(() => requireCreatedWallReadbackV1(expected, row, row)).not.toThrow();
  for (const bad of [{ ...row, schema: "IFC4" }, { ...row, expressId: 8 }, { ...row, globalId: "1BBBBBBBBBBBBBBBBBBBBB" }, { ...row, type: "IFCSLAB" }, { ...row, matches: 2 }]) {
    expect(() => requireCreatedWallReadbackV1(expected, row, bad)).toThrow("created-wall.identity");
  }
  expect(ajv.validate(schema, { ...expected, globalId: "4BBBBBBBBBBBBBBBBBBBBB" })).toBe(false);
  expect(() => requireCreatedWallReadbackV1({ ...expected, globalId: "4BBBBBBBBBBBBBBBBBBBBB" }, row, row)).toThrow("created-wall.expected");
});
