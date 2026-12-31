import { expect, test } from "bun:test";
import { isBrepSourceCarrier, MAX_BREP_SOURCE_PREFIX_BYTES, MAX_BREP_SOURCE_BYTES } from "./glb-attachments.ts";

test("bounded carrier prefixes validate the claim and exact declared extent", () => {
  const bytes = new Uint8Array([83, 66, 82, 80, 1, 1, 1, 1, 0, 3, 0, 0, 0, 65, 1, 2, 3]);
  expect(MAX_BREP_SOURCE_PREFIX_BYTES).toBe(13 + 1024);
  expect(MAX_BREP_SOURCE_BYTES).toBe(MAX_BREP_SOURCE_PREFIX_BYTES + 4 * 1024 * 1024);
  expect(isBrepSourceCarrier(bytes)).toBe(true);
  expect(isBrepSourceCarrier(bytes.subarray(0, 14), bytes.length)).toBe(true);
  expect(() => isBrepSourceCarrier(bytes.subarray(0, 13), bytes.length)).toThrow();
  expect(() => isBrepSourceCarrier(bytes.subarray(0, 14), bytes.length + 1)).toThrow();
  const invalid = bytes.slice(); invalid[13] = 255;
  expect(() => isBrepSourceCarrier(invalid.subarray(0, 14), invalid.length)).toThrow();
});
