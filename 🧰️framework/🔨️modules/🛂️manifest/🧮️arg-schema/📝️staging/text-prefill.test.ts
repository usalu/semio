/** 🧫️ Checks source-owned text prefill against neutral fixtures and the platform UTF-8 encoder. */
import { expect, it } from "vitest";
import fixture from "./text-prefill-cases.json" with { type: "json" };
import { stagedTextPrefill } from "./text-prefill.ts";
import { STAGED_FORM_LIMITS } from "./limits.ts";

it.each(fixture)("$id", row => {
  const parts = row.repeat === undefined ? row.parts : [String((row.parts as string[])[0]).repeat(row.repeat)];
  const text = stagedTextPrefill(parts);
  if (row.textBytes === undefined) expect(text).toBe(row.text);
  else expect(new TextEncoder().encode(text).length).toBe(row.textBytes);
  if (text !== undefined) expect(new TextEncoder().encode(JSON.stringify(parts)).length).toBeLessThanOrEqual(STAGED_FORM_LIMITS.utf8Bytes);
});

it("refuses sparse entries, custom properties and accessors without invoking them", () => {
  const getter = () => { throw new Error("Prefill must never evaluate source getters"); };
  const accessor = Object.defineProperty(["value"], "0", { get: getter, enumerable: true });
  const sparse = Array(1);
  expect(stagedTextPrefill(accessor)).toBeUndefined();
  expect(stagedTextPrefill(sparse)).toBeUndefined();
  expect(stagedTextPrefill(Object.assign(["value"], { other: true }))).toBeUndefined();
});
