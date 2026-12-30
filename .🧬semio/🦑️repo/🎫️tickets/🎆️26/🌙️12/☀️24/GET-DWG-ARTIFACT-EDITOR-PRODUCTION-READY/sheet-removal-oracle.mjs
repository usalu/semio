import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE sheet (name TEXT PRIMARY KEY)");
const insert = db.prepare("INSERT INTO sheet VALUES (?), (?)");
const remove = db.prepare("DELETE FROM sheet WHERE name = ?");
const visible = db.prepare("SELECT coalesce((SELECT name FROM sheet WHERE name = ?), 'Model') AS name");
const [header, ...rows] = (await readFile(process.argv[2], "utf8")).trim().split("\n");
assert.match(header, /^case,active,/);
for (const row of rows) {
  const [, active, removed, expected, commits] = row.split(",");
  insert.run("Drawing Sheet", "Working Sheet");
  remove.run(removed);
  const { name } = visible.get(active);
  assert.equal(name, expected);
  assert.equal(name === active, commits === "true");
  db.exec("DELETE FROM sheet");
}
console.log("SQLite verified " + rows.length + " active-sheet transitions");
