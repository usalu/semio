import Ajv from "ajv";
import { expect,test } from "bun:test";
import registry from "../🔣️.json" with { type: "json" };
import schema from "../schema.json" with { type: "json" };
import cases from "./capabilities.json" with { type: "json" };

test("worksheet function capabilities are valid, complete for the fixture and sorted", () => {
  const oracle = new Ajv({ strict: true }).compile(schema);
  expect(oracle(registry)).toBe(true);
  expect(Object.keys(registry)).toEqual(Object.keys(registry).sort());
  for (const { name, missing, ...flags } of cases) {
    const row = registry[name as keyof typeof registry];
    if (missing) expect(row).toBeUndefined();
    else expect(row).toEqual(Object.entries(flags).filter(([, value]) => value).map(([flag]) => flag));
  }
});
