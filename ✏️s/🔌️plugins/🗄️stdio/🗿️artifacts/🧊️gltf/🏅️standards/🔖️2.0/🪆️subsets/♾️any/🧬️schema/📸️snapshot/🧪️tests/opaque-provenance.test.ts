import Ajv from "ajv";
import snapshotSchema from "../🔣️.json";
import { expect, test } from "bun:test";
import { parseGltfSnapshot as schema } from "../🟦️.ts";
import { parseGltfSnapshot as wire } from "../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import fixture from "./opaque-provenance.json";

test("both snapshot readers preserve explicit GLB omission provenance", () => {
  expect(schema(fixture).omittedOpaqueGlbChunks).toBe(true);
  expect(wire(fixture).omittedOpaqueGlbChunks).toBe(true);
  const { omittedOpaqueGlbChunks, ...missing } = fixture;
  expect(() => schema(missing)).toThrow();
  expect(() => wire(missing)).toThrow();
});

test("snapshot schema and readers require an explicit boolean provenance", () => {
  const validate = new Ajv({ strict: false }).compile(snapshotSchema);
  for (const value of [true, false]) { const sample = { ...fixture, omittedOpaqueGlbChunks: value }; expect(validate(sample)).toBe(true); expect(schema(sample).omittedOpaqueGlbChunks).toBe(value); expect(wire(sample).omittedOpaqueGlbChunks).toBe(value); }
  for (const value of [null, 0, "false"]) { const sample = { ...fixture, omittedOpaqueGlbChunks: value }; expect(validate(sample)).toBe(false); expect(() => schema(sample)).toThrow(); expect(() => wire(sample)).toThrow(); }
  const { omittedOpaqueGlbChunks, ...missing } = fixture; expect(validate(missing)).toBe(false); expect(() => schema(missing)).toThrow(); expect(() => wire(missing)).toThrow();
});
