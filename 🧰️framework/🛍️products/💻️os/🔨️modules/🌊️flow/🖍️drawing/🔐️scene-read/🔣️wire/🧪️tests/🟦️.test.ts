import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import stableStringify from "fast-json-stable-stringify";
import law from "./🔣️.json";
import schema from "./🔣️.schema.json";
import wireSchema from "../🧬️schema/🔣️.json";

const validate = new Ajv2020().compile(wireSchema);
const canonical = (wire: string) => wire.replace(/(\d)\.0(?=[,\]}])/g, "$1") === stableStringify(JSON.parse(wire));
const admitted = (wire: string) => {
  try {
    return new TextEncoder().encode(wire).length <= law.maxBytes && validate(JSON.parse(wire)) && canonical(wire);
  } catch {
    return false;
  }
};

test("portable wire cases agree with the schema and an independent canonical encoder", () => {
  expect(new Ajv2020({ allowUnionTypes: true }).compile(schema)(law)).toBe(true);
  for (const row of law.cases) {
    expect(admitted(row.wire)).toBe(true);
    expect(JSON.parse(row.wire)).toEqual(Object.fromEntries(Object.entries(row.view).filter(([, value]) => value !== null)));
  }
});

test("every non-canonical wire is refused", () => {
  for (const wire of law.refused) expect(admitted(wire)).toBe(false);
});
