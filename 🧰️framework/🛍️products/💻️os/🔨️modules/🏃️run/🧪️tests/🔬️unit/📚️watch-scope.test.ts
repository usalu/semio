import { expect, test } from "bun:test";
import Ajv from "ajv";
import equal from "fast-deep-equal";
import cases from "./📚️watch-scope.json";

test("scope capture agrees with independent deep equality and required members", () => {
  const member = { type: "object", additionalProperties: { type: ["string", "null"] } };
  const valid = new Ajv().compile({ type: "array", items: { type: "object", additionalProperties: false, required: ["first", "second", "required", "accepted"], properties: { first: member, second: member, required: { type: "array", items: { type: "string" } }, accepted: { type: "boolean" } } } });
  expect(valid(cases)).toBe(true);
  for (const row of cases) {
    const first = row.first as Record<string, string | null>, second = row.second as Record<string, string | null>;
    const stable = equal(first, second);
    const complete = Object.entries(first).every(([path, value]) => !path.endsWith(".pack") || value !== null) && row.required.every(path => first[path] != null);
    expect(stable && complete).toBe(row.accepted);
  }
});
