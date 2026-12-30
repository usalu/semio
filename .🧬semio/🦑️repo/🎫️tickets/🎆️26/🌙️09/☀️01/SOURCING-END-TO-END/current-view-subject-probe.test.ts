import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./current-view-subject-vectors.json";

test("subject identities use exact UTF-8 byte lengths and separate colliding slash pairs", () => {
  const valid = new Ajv().compile({ type: "object", required: ["cases"], additionalProperties: false, properties: { cases: { type: "array", minItems: 4, items: { type: "object", required: ["object", "representation", "subject"], additionalProperties: false, properties: { object: { type: "string", minLength: 1 }, representation: { type: ["string", "null"] }, subject: { type: "string", minLength: 1 } } } } } });
  expect(valid(fixture)).toBe(true);
  const seen = new Set<string>();
  for (const row of fixture.cases) {
    const representation = row.representation ?? "";
    const actual = `${Buffer.byteLength(row.object, "utf8")}:${row.object}${Buffer.byteLength(representation, "utf8")}:${representation}`;
    expect(actual).toBe(row.subject); expect(seen.has(actual)).toBe(false); seen.add(actual);
  }
});
