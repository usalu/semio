import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import rows from "./🔣️invalidation.json";
import schema from "./🔣️invalidation.schema.json";

test("contribution session invalidation preserves settled changes through waits", () => {
  expect(new Ajv2020().compile(schema)(rows)).toBe(true);
  for (const row of rows) {
    const settled = row.steps.filter(step => step.result !== "wait");
    expect(settled.length).toBe(row.cursor);
    expect(settled.some(step => step.result === "changed")).toBe(row.changed);
  }
});
