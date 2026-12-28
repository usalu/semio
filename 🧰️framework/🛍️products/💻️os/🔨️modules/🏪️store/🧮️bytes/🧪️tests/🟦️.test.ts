import { expect, test } from "bun:test";
import { equalByteArrays } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("byte views preserve exact extent and contents", ({ left, offset, length, right, equal }) => {
  const view = Uint8Array.from(left).subarray(offset, offset + length);
  const bytes = Uint8Array.from(right);
  expect(Buffer.compare(Buffer.from(view), Buffer.from(bytes)) === 0).toBe(equal);
  expect(equalByteArrays(view, bytes)).toBe(equal);
});
