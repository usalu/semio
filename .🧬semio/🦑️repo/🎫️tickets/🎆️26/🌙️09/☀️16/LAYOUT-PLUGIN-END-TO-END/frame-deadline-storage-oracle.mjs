import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const root = new URL("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖌️render/", import.meta.url);
const { ordinary } = JSON.parse(readFileSync(new URL("🧪️tests/🧫️fixtures/⏱️deadline/🔣️.json", root), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE pending (due INTEGER, reason INTEGER)");
  database.run("CREATE TABLE dirty (reason INTEGER PRIMARY KEY)");
  for (const { dueMs, reason } of ordinary.deadlines) database.run("INSERT INTO pending VALUES (?, ?)", [dueMs, reason]);
  for (const { nowMs, visible, mask, nextMs } of ordinary.steps) {
    database.run("INSERT OR IGNORE INTO dirty SELECT reason FROM pending WHERE due <= ?", [nowMs]);
    database.run("DELETE FROM pending WHERE due <= ?", [nowMs]);
    assert.deepEqual(database.query("SELECT CASE WHEN ? THEN coalesce(sum(reason), 0) ELSE 0 END AS mask, (SELECT min(due) FROM pending) AS nextMs FROM dirty").get(Number(visible)), { mask, nextMs });
    if (visible) database.run("DELETE FROM dirty");
  }
  const source = readFileSync(new URL("⏱️schedule/🦀️.rs", root), "utf8");
  assert.match(source, /self\.deadlines\.retain\(/u);
  assert.doesNotMatch(source, /self\.deadlines\.drain\(/u);
} finally {
  database.close();
}
console.log("6 deadline decisions matched SQLite; source preserves pending allocation");
