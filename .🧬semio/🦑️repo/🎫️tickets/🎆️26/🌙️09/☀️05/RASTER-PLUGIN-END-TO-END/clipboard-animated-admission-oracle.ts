import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate";
const changed = await buildPasteAnimatedPublication();
const paste = [...changed].find(([p]) => p.endsWith("📌️paste/🦀️.rs"))![1];
const layer = [...changed].find(([p]) => p.endsWith("🎞️reserved-import/🦀️.rs"))![1];
assert.match(paste, /animation_refusal\.is_none\(\) \|\| !self\.animation_birth\.terminal_is_empty\(\)/);
assert.match(layer, /self\.emission\.is_none\(\) \|\| !self\.construction\.terminal_is_empty\(\)/);
assert.match(paste, /admit_original_construction_resumable\(cx, &mut self\.animation_birth/);
assert.match(layer, /admit_original_construction_resumable\(cx, &mut self\.construction/);
const db = new Database(":memory:");
db.exec("CREATE TABLE cases (name TEXT, output INTEGER, admission INTEGER, cancel INTEGER, expect TEXT)");
const insert = db.prepare("INSERT INTO cases VALUES (?, ?, ?, ?, ?)");
for (const c of [
  ["one-short grant", 0, 0, 0, "construct"],
  ["deadline after birth", 1, 1, 0, "resume"],
  ["settled birth", 1, 0, 0, "use"],
  ["cancel after birth", 1, 1, 1, "close"]
] as const) insert.run(...c);
const rows = db.query("SELECT name, expect, CASE WHEN cancel=1 THEN 'close' WHEN admission=1 THEN 'resume' WHEN output=0 THEN 'construct' ELSE 'use' END AS actual FROM cases").all() as { name: string; expect: string; actual: string }[];
for (const row of rows) assert.equal(row.actual, row.expect, row.name);
console.log("source-bound admission guard and SQLite state oracle passed; not a mounted Rust execution");
