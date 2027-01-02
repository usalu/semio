/** 🧫️ Checks source-owned text prefill against neutral fixtures and the platform UTF-8 encoder. */
import Ajv from "ajv/dist/2020";
import { expect, it } from "vitest";
import fixture from "./text-prefill-cases.json" with { type: "json" };
import { stagedTextPrefill } from "./text-prefill.ts";
import schema from "./🔣️.json" with { type: "json" };

const admitted = new Ajv({ strict: true }).compile({ $schema: schema.$schema, $defs: schema.$defs, $ref: "#/$defs/TextPrefill" });

it.each(fixture.values)("$id", row => {
  const parts = row.repeat === undefined ? row.parts : [String((row.parts as string[])[0]).repeat(row.repeat)];
  const text = stagedTextPrefill(parts);
  if (row.textBytes === undefined) expect(text).toBe(row.text);
  else expect(new TextEncoder().encode(text).length).toBe(row.textBytes);
  if (text !== undefined) expect(admitted(parts)).toBe(true);
});

it("refuses sparse entries, custom properties and accessors without invoking them", () => {
  const getter = () => { throw new Error("Prefill must never evaluate source getters"); };
  const accessor = Object.defineProperty(["value"], "0", { get: getter, enumerable: true });
  const sparse = Array(1);
  expect(stagedTextPrefill(accessor)).toBeUndefined();
  expect(stagedTextPrefill(sparse)).toBeUndefined();
  expect(stagedTextPrefill(Object.assign(["value"], { other: true }))).toBeUndefined();
  expect(stagedTextPrefill(Object.setPrototypeOf(["value"], { foreign: true }))).toBeUndefined();
  expect(stagedTextPrefill(Object.setPrototypeOf(["value"], null))).toBe("value");
});
