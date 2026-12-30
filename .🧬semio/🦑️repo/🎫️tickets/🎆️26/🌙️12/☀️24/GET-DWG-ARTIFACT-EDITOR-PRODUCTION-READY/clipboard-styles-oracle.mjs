import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const existing of [false, true]) {
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE source_style (id INTEGER PRIMARY KEY, name TEXT UNIQUE COLLATE NOCASE, font TEXT NOT NULL)");
  db.exec("CREATE TABLE target_style (id INTEGER PRIMARY KEY, name TEXT UNIQUE COLLATE NOCASE, font TEXT NOT NULL)");
  db.exec("CREATE TABLE record (name TEXT NOT NULL, owner INTEGER NOT NULL REFERENCES source_style(id), text TEXT)");
  db.prepare("INSERT INTO source_style VALUES (?, ?, ?)").run(423, fixture.textStyle, fixture.font);
  db.exec("INSERT INTO target_style VALUES (5, 'Standard', 'txt.shx')");
  const insertStyle = db.prepare("INSERT INTO target_style (name, font) VALUES (?, ?) ON CONFLICT(name) DO NOTHING");
  if (existing) insertStyle.run(fixture.textStyle.toLowerCase(), "existing.shx");
  const insertRecord = db.prepare("INSERT INTO record VALUES (?, ?, ?)");
  insertRecord.run(fixture.dimensionStyle, 423, null);
  insertRecord.run(fixture.linetype, 423, fixture.text);
  const owners = db.prepare("SELECT DISTINCT source_style.name, font FROM record JOIN source_style ON owner = source_style.id").all();
  for (const owner of owners) insertStyle.run(owner.name, owner.font);
  const remapped = db.prepare("SELECT record.name, target_style.id, target_style.font, record.text FROM record JOIN source_style ON owner = source_style.id JOIN target_style ON target_style.name = source_style.name ORDER BY record.name").all();
  assert.deepEqual(remapped.map(row => row.name), [fixture.dimensionStyle, fixture.linetype]);
  assert.equal(remapped[0].id, remapped[1].id);
  assert.notEqual(remapped[0].id, 423);
  assert.notEqual(remapped[0].id, 5);
  assert.equal(remapped[0].font, existing ? "existing.shx" : fixture.font);
  assert.equal(remapped[1].text, fixture.text);
}
console.log("SQLite verified destination style dependencies with both a new and an existing style");
