import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const row = JSON.parse(readFileSync(new URL("./🔣️brep-labels.fixture.json", import.meta.url), "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["nextLabel", "ids", "labels", "next"], properties: { nextLabel: { type: "integer", minimum: 0 }, ids: { type: "array", items: { type: "string", minLength: 1 } }, labels: { type: "array", items: { type: "integer", minimum: 0 } }, next: { type: "integer", minimum: 0 } } });
assert(valid(row));
const numeric = id => /^[0-9]+$/.test(id) ? BigInt(id) : null;
let next = row.ids.reduce((high, id) => { const n = numeric(id); return n === null ? high : high > n ? high : n + 1n; }, BigInt(row.nextLabel));
const seen = new Map();
const result = row.ids.map(id => { if (!seen.has(id)) { const n = numeric(id); seen.set(id, n === null ? next++ : n); } return Number(seen.get(id)); });
assert.deepEqual(result, row.labels);
assert.equal(Number(next), row.next);
console.log("Ajv and independent BigInt resolver confirm numeric, duplicate, and fresh labels");
