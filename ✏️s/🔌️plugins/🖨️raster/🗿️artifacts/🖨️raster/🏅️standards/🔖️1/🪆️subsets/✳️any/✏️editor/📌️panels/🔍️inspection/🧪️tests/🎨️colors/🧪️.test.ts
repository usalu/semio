import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "../🧫️fixtures/🎨️colors/🔣️.json";

const color = { type: "string", pattern: "^#[0-9a-f]{6}$" };

test("🎨️ ajv admits the neutral colour cases and every offered colour", () => {
  const schema = {
    type: "object",
    required: ["config", "swatches", "labels", "inputs", "activations"],
    properties: {
      config: { type: "object", properties: { foreground: color, background: color, recent: { type: "string", pattern: "^#[0-9a-f]{6}( #[0-9a-f]{6}){0,7}$" } } },
      swatches: { type: "array", items: color, uniqueItems: true, minItems: 8, maxItems: 8 },
      inputs: { type: "array", items: { type: "object", properties: { value: color, triggers: { type: "array", items: { enum: ["change", "commit"] }, uniqueItems: true } } } },
    },
  };
  const validate = new Ajv2020().compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(Object.keys(fixture.labels.de)).toEqual(Object.keys(fixture.labels.en));
  const recent = fixture.config.recent.split(" ");
  for (const { key, value } of fixture.inputs) {
    const [row, index] = key.split(".");
    if (row === "swatch") expect(fixture.swatches[Number(index)]).toBe(value);
    if (row === "recent") expect(recent[Number(index)]).toBe(value);
  }
});
