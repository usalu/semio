import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const { sameTickDrafts: law } = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/✍️text-commit.json", import.meta.url), "utf8"));
const names = { type: "array", items: { type: "string" } };
const schema = {
  type: "object",
  required: ["epoch", "first", "second", "outcomeOrders", "before", "afterFirst"],
  properties: {
    epoch: { type: "integer", minimum: 1 }, first: { type: "string" }, second: { type: "string" },
    outcomeOrders: { type: "array", minItems: 2, uniqueItems: true, items: { type: "array", minItems: 2, maxItems: 2, uniqueItems: true, items: { enum: ["first", "second"] } } },
    before: names, afterFirst: names,
  },
};
assert(new Ajv().validate(schema, law));
assert.notEqual(law.first, law.second);
for (const order of law.outcomeOrders) {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE edits(id TEXT PRIMARY KEY, submitted_at INTEGER, receipt TEXT)");
    const insert = db.query("INSERT INTO edits VALUES(?, ?, 'pending')");
    insert.run(law.first, law.epoch);
    insert.run(law.second, law.epoch);
    const update = db.query("UPDATE edits SET receipt = ? WHERE id = ?");
    const visible = () => db.query("SELECT id FROM edits WHERE receipt = 'refused' ORDER BY id").all().map(row => row.id);
    assert.deepEqual(visible(), law.before);
    update.run(order[0] === "first" ? "refused" : "applied", law[order[0]]);
    assert.deepEqual(visible(), order[0] === "first" ? law.afterFirst : law.before);
    update.run(order[1] === "first" ? "refused" : "applied", law[order[1]]);
    assert.deepEqual(visible(), law.afterFirst);
  } finally { db.close(); }
}
console.log("SQLite independently settles both same-deadline submission orders.");
