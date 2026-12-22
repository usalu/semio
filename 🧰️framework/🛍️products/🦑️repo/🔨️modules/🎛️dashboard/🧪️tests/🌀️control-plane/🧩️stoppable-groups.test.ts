import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🌀️control-plane/stoppable-group-counts.json";

test("stoppable group vectors agree with SQLite", () => {
  const database = new Database(":memory:");
  database.run("create table task (id text primary key, status text, grouped text)");
  const archive = database.query("insert into task values (?1, 'exited', ?2)");
  for (let index = 0; index < fixture.archivedRows; index += 1) archive.run(`archive-${index}`, `old-${index}`);
  for (const event of fixture.events) {
    if (event.status === null) database.query("delete from task where id = ?1").run(event.id);
    else database.query("insert or replace into task values (?1, ?2, ?3)").run(event.id, event.status, event.group);
    const rows = database.query<{ grouped: string; count: number }, []>("select grouped, count(*) as count from task where status in ('pending', 'running') and grouped is not null group by grouped").all();
    expect(Object.fromEntries(rows.map((row) => [row.grouped, row.count])), JSON.stringify(event)).toEqual(event.groups as Record<string, number>);
  }
});
