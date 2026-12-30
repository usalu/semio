import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-retirement.cases.json";
const db = new Database(":memory:");
const check = db.query(`SELECT NOT EXISTS (SELECT value FROM json_each(?1) WHERE value NOT IN (SELECT value FROM json_each(?3)) OR value IN (SELECT value FROM json_each(?4))) AND NOT EXISTS (SELECT value FROM json_each(?2) WHERE value IN (SELECT value FROM json_each(?3)) OR value NOT IN (SELECT value FROM json_each(?5)) OR value IN (SELECT value FROM json_each(?4))) AS accepted`);
for (const row of cases) {
  const result = check.get(JSON.stringify(row.resident), JSON.stringify(row.absent), JSON.stringify(row.mounted), JSON.stringify(row.pending), JSON.stringify(row.known)) as { accepted: number };
  assert.equal(Boolean(result.accepted), row.accepted, row.name);
}
db.close();
console.log("PASS six portable retirement cases against SQLite");
