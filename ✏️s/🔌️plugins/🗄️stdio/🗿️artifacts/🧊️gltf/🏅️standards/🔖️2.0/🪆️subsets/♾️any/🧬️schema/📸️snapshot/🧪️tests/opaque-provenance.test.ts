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
