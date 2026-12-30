import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🔣️world.schema.json";
import rows from "./🔣️world.json";

test("captured world pairs satisfy the shared schema", () => {
  const validate = new Ajv2020().compile(schema);
  for (const row of Object.values(rows)) expect(validate(row)).toBe(true);
  expect(validate({ worldX: 1 })).toBe(false);
  expect(validate({ worldSamples: [[1, 2]] })).toBe(false);
  expect(validate({ worldX: 1, worldY: 2, worldSamples: [[1]] })).toBe(false);
});
