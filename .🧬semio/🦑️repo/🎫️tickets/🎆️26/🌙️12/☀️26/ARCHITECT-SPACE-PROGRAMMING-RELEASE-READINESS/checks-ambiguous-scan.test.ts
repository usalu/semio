import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🩺️checks";
const fixture = JSON.parse(readFileSync(`${root}/🧪️tests/ambiguous-scan.json`, "utf8"));
test("duplicate identity is unavailable and terminates the mounted scan", () => {
  const db = new Database(":memory:");
  db.run("create table entries (id text)");
  const insert = db.prepare("insert into entries values (?)");
  for (let i = 0; i < fixture.rows; i++) insert.run(i < 2 ? fixture.entity : `tail-${i}`);
  expect(db.query("select case when count(*)=1 then min(id) else null end as result from entries where id=?").get(fixture.entity)).toEqual({result: fixture.navigation});
  expect(db.query("select case when count(*)=1 then min(id) else null end as result from entries where id=?").get(fixture.unique)).toEqual({result: fixture.unique});
  const source = readFileSync(`${root}/🦀️.rs`, "utf8");
  const body = source.slice(source.indexOf("fn entry_places"), source.indexOf("fn entry_group"));
  expect(body).toMatch(/for index in 0\.\.register_len\(program, register\) \{\s*if ambiguous\.len\(\) == targets\.len\(\) \{ break; \}/);
  expect(fixture.examined).toBe(2);
  db.close();
});
