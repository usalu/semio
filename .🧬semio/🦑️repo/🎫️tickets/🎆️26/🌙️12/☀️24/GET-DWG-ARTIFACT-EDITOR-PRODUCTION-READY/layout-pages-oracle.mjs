import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const { layouts, cases } = JSON.parse(await readFile(process.argv[2], "utf8"));
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE layouts (tab INTEGER NOT NULL, name TEXT NOT NULL)");
const insert = db.prepare("INSERT INTO layouts VALUES (?, ?)");
for (const layout of layouts) insert.run(...layout);
const names = db.prepare("SELECT name FROM layouts WHERE name <> 'model' COLLATE NOCASE AND instr(lower(name), lower(trim(?))) > 0 ORDER BY tab");
for (const row of cases) {
  const ordered = names.all(row.filter).map(layout => layout.name);
  const pages = Math.max(1, Math.ceil(ordered.length / 6));
  const page = Math.min(row.page, pages - 1);
  assert.equal(pages, row.pages);
  assert.equal(page, row.effective);
  assert.deepEqual(ordered.slice(page * 6, (page + 1) * 6), row.names);
}
console.log("SQLite verified " + cases.length + " paper-space page cases");
