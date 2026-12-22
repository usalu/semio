import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/process-lookup.json";

test("the run of a process vectors agree with SQLite", () => {
  const database = new Database(":memory:");
  database.run("create table run (id text, pid integer, started integer)");
  for (const record of fixture.records) database.query("insert into run values (?1, ?2, ?3)").run(record.id, record.pid, record.startedAtMs);
  const query = database.query<{ id: string }, [number, number]>("select id from run where pid = ?1 and started >= ?2 order by started limit 1");
  for (const row of fixture.lookups) expect(query.get(row.pid, row.startedMs - fixture.toleranceMilliseconds)?.id ?? null, row.name).toBe(row.expected);
});
