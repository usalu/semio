/** 👣️ The retained export case against its schema, the runtime's own traversal and the fill rule of its samples.
 * @see ./🔣️.json */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";

test("the case is valid, delivers its drawings once in wire order and names every scene", () => {
  const validate = new Ajv2020().compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  const delivered = new Set<string>();
  for (const wire of fixture.wires.filter((wire) => wire.to === "output-preview" || wire.to === "output-export")) {
    JSON.stringify(wire.delivers, (_, value) => {
      if (value?.$schema === "draw.drawing") delivered.add(value.handle);
      return value;
    });
  }
  expect([...delivered]).toEqual(fixture.delivered);
  expect(Object.keys(fixture.scenes)).toEqual(fixture.delivered);
  for (const sample of fixture.samples) expect(sample.at.every((value, axis) => value >= 0 && value < fixture.page[axis]!), sample.name).toBe(true);
});
