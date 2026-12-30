import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const fixture = JSON.parse(await readFile(new URL("./🧫️archive-frontier.json", import.meta.url), "utf8"));
const token = { type: "string", minLength: 1, maxLength: 160 };
const validate = new Ajv().compile({
  type: "object",
  additionalProperties: false,
  required: ["identity", "cases"],
  properties: {
    identity: {
      type: "object",
      additionalProperties: false,
      required: ["owner", "snapshot"],
      properties: { owner: token, snapshot: token },
    },
    cases: {
      type: "array",
      minItems: 1,
      items: {
        type: "object",
        additionalProperties: false,
        required: ["name", "terminals", "included", "expect"],
        properties: {
          name: token,
          terminals: {
            type: "array",
            minItems: 1,
            items: {
              type: "array",
              minItems: 2,
              additionalItems: false,
              items: [
                { enum: ["applied", "provisional", "refused", "superseded", "view"] },
                { anyOf: [token, { type: "null" }] },
              ],
            },
          },
          included: { type: "array", uniqueItems: true, items: token },
          displayRevisionMatches: { type: "boolean" },
          liveOwner: token,
          readbackOwner: token,
          readbackSnapshot: token,
          sameBytes: { type: "boolean" },
          cancelled: { type: "boolean" },
          expect: { enum: ["saved", "unconfirmed", "pending", "retired", "no-document-edit"] },
        },
      },
    },
  },
});
assert.ok(validate(fixture), JSON.stringify(validate.errors));

const database = new Database(":memory:");
const query = database.query([
  "WITH input AS (SELECT json(?1) data), transactions AS (",
  " SELECT json_extract(t.value, '$[0]') state, json_extract(t.value, '$[1]') event",
  " FROM input, json_each(data, '$.terminals') t",
  ") SELECT CASE",
  " WHEN json_extract(data, '$.cancelled') = 1 OR coalesce(json_extract(data, '$.liveOwner'), ?2) != ?2 THEN 'retired'",
  " WHEN EXISTS (SELECT 1 FROM transactions WHERE state != 'view' AND (state != 'applied' OR event IS NULL)) THEN 'unconfirmed'",
  " WHEN NOT EXISTS (SELECT 1 FROM transactions WHERE state = 'applied') THEN 'no-document-edit'",
  " WHEN coalesce(json_extract(data, '$.readbackOwner'), ?2) != ?2",
  " OR coalesce(json_extract(data, '$.readbackSnapshot'), ?3) != ?3",
  " OR json_extract(data, '$.sameBytes') = 0",
  " OR EXISTS (SELECT 1 FROM transactions WHERE state = 'applied'",
  " AND NOT EXISTS (SELECT 1 FROM json_each(data, '$.included') i WHERE i.value = event)) THEN 'pending'",
  " ELSE 'saved' END as result FROM input",
].join("\n"));
for (const row of fixture.cases) {
  const observed = query.get(JSON.stringify(row), fixture.identity.owner, fixture.identity.snapshot);
  assert.equal(observed.result, row.expect, row.name);
}
database.close();
console.log(fixture.cases.length + " proposed save decisions passed Ajv and the independent SQLite oracle.");
