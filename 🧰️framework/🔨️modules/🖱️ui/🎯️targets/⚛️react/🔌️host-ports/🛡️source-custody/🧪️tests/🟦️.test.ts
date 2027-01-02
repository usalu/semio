import Ajv from "ajv";
import { expect, test } from "bun:test";
import type { Payload } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { sourceDisplayPayload } from "../🟦️.ts";
import fixture from "./display-payload.json";

const validate = new Ajv().compile({
  type: "object",
  additionalProperties: false,
  required: ["version", "edges"],
  properties: { version: { enum: fixture.versions }, edges: { const: [fixture.edge] } },
});

for (const version of fixture.versions) test(`native source keeps version ${version} linework without adopting display hints`, () => {
  const edges = [fixture.edge] as Payload["edges"];
  const hints = Object.fromEntries(fixture.hints.map(name => [name, { source: "display" }]));
  const input = { version: version as Payload["version"], edges, ...hints };
  const display = sourceDisplayPayload(input);
  expect(validate(input)).toBe(false);
  expect(validate(display)).toBe(true);
  expect(display.edges).toBe(edges);
  expect(fixture.hints.every(name => Object.hasOwn(input, name) && !Object.hasOwn(display, name))).toBe(true);
});
