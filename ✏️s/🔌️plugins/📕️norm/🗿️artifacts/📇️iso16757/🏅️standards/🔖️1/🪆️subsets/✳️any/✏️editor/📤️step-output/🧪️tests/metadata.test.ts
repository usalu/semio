import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";

test("download metadata pairs match the shared schema", () => {
  const validate = new Ajv().compile({
    type: "object",
    properties: { filename: { type: "string" }, mime: { type: "string" } },
    required: ["filename", "mime"],
    oneOf: [
      { properties: { filename: { const: "geometry.step" }, mime: { const: "application/step" } } },
      { properties: { filename: { const: "geometry.ifc" }, mime: { const: "application/x-step" } } },
    ],
  });
  for (const { filename, mime, accepted } of fixture.metadata) expect(validate({ filename, mime })).toBe(accepted);
});
