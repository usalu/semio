import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json";
import { parseProcess3dSnapshot } from "../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import fixture from "./🔣️.json";

const validate = new Ajv({ schemaId: "$id", strict: false }).addSchema(schema).compile({ $ref: schema.$id });
const word = (value: number) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return { bits: view.getBigUint64(0) };
};
function nativeNumbers(value: unknown): unknown {
  if (typeof value === "number") return word(value);
  if (Array.isArray(value)) return value.map(nativeNumbers);
  if (value !== null && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, nativeNumbers(member)]));
  return value;
}

test("the authored snapshot schema and TypeScript retain the complete native step", () => {
  expect(validate(fixture)).toBe(true);
  const native = nativeNumbers(fixture);
  expect(parseProcess3dSnapshot(native)).toEqual(native);
  const missingInput = structuredClone(fixture);
  delete (missingInput.stepPayloads[0] as Partial<(typeof fixture.stepPayloads)[number]>).input;
  expect(validate(missingInput)).toBe(false);
  expect(() => parseProcess3dSnapshot(nativeNumbers(missingInput))).toThrow();
});
