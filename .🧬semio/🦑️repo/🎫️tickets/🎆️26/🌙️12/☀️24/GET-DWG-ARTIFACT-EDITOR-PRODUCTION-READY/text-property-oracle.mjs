import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE property (kind TEXT PRIMARY KEY, value TEXT NOT NULL COLLATE BINARY)");
const insert = db.prepare("INSERT INTO property VALUES (?, ?) ON CONFLICT(kind) DO UPDATE SET value = excluded.value");
const update = db.prepare("UPDATE property SET value = ? WHERE kind = ? AND value <> ?");
const read = db.prepare("SELECT value FROM property WHERE kind = ?");
const cases = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const { property, before, after } of cases) {
  insert.run(property, before);
  assert.equal(update.run(after, property, after).changes, 1);
  assert.equal(read.get(property).value, after);
  assert.equal(update.run(after, property, after).changes, 0);
  assert.equal(update.run(before, property, before).changes, 1);
  assert.equal(read.get(property).value, before);
  assert.equal(update.run(after, property, after).changes, 1);
  assert.equal(read.get(property).value, after);
}
console.log("SQLite verified exact property edits and replay for " + cases.length + " cases");
