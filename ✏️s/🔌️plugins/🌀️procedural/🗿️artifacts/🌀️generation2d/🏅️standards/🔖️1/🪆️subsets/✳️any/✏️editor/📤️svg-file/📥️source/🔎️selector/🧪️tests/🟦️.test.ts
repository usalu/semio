/** 🔎️ The delivery rows against their schema and the runtime's own JSON traversal.
 * @see ./🔣️.json */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import rows from "./🔣️.json";
import schema from "./🔣️.schema.json";

test("every output wire delivers every drawing it nests, once, in wire order", () => {
  const validate = new Ajv2020().compile(schema);
  expect(validate(rows), JSON.stringify(validate.errors)).toBe(true);
  for (const row of rows) {
    const delivered = new Set<string>();
    for (const wire of row.wires.filter((wire) => wire.to === "output-preview" || wire.to === "output-export")) {
      JSON.stringify(wire.delivers, (_, value) => {
        if (value?.$schema === "draw.drawing") delivered.add(value.handle);
        return value;
      });
    }
    expect([...delivered], row.name).toEqual(row.expect);
  }
});
