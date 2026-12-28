import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";

const [fixturePath, sourcePath] = process.argv.slice(2);
const { toolChoiceForShellV1 } = await import(resolve(sourcePath));
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const sql = new Database(":memory:");
sql.run("create table choice (slot text, value text, stamp integer)");
const latest = sql.query("select value from choice where slot = ?1 and stamp > ?2 order by stamp desc limit 1");
for (const row of fixture) {
  sql.run("delete from choice");
  sql.run("insert into choice values (?1, ?2, 1)", [row.window, row.before]);
  sql.run("insert into choice values (?1, ?2, 3)", [row.sibling, row.siblingChoice]);
  sql.run("insert into choice values (?1, ?2, 4)", [row.window, row.after]);
  const handle = toolChoiceForShellV1({});
  const other = toolChoiceForShellV1({});
  handle.chose(row.window, row.before);
  const mark = handle.released(row.window);
  handle.chose(row.sibling, row.siblingChoice);
  handle.chose(row.window, row.after);
  handle.delivers(row.sequence, mark);
  assert.equal(handle.meant(row.window), latest.get(row.window, 2).value);
  assert.equal(handle.meant(row.sibling), latest.get(row.sibling, 0).value);
  assert.equal(handle.outdated(row.window, row.before, row.sequence), true);
  assert.equal(other.outdated(row.window, row.before, row.sequence), false);
  handle.retireWindows((id) => id === row.window);
  sql.run("delete from choice where slot = ?1", [row.window]);
  assert.equal(handle.meant(row.window), latest.get(row.window, 0)?.value ?? "");
  assert.equal(handle.meant(row.sibling), latest.get(row.sibling, 0).value);
}
sql.close();
console.log("Scoped tool ordering agrees with SQLite");
