import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("source witness vectors require every held-source property", () => {
  const data = JSON.parse(readFileSync(new URL("./cad-fresh-source-cases.json", import.meta.url), "utf8"));
  const schema = { type: "object", required: ["cases"], properties: { cases: { type: "array", minItems: 7, items: { type: "object", required: ["name", "consistent", "digestMatches", "ownerPresent", "sourceMatches", "liveRootMatches", "ownerAlive", "accepted"], properties: { name: {type: "string"}, consistent: {type: "boolean"}, digestMatches: {type: "boolean"}, ownerPresent: {type: "boolean"}, sourceMatches: {type: "boolean"}, liveRootMatches: {type: "boolean"}, ownerAlive: {type: "boolean"}, accepted: {type: "boolean"} } } } } };
  expect(new Ajv().validate(schema, data)).toBe(true);
  for (const row of data.cases) expect(row.consistent && row.digestMatches && row.ownerPresent && row.sourceMatches && row.liveRootMatches && row.ownerAlive).toBe(row.accepted);
});
