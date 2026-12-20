import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🔣️.schema.json";
import fixture from "./🔣️.json";

test("preview scope fixture has independent schema and ordered bodies", () => {
  const validate = new Ajv2020({ allErrors: true }).compile(schema);
  expect(validate(fixture)).toBe(true);
  expect(fixture.windowBodies).toEqual(["preview", "canvas"]);
  expect(fixture.panelBodies).toEqual(["inspector"]);
  expect(new Set([...fixture.windowBodies, ...fixture.panelBodies]).size).toBe(3);
});
