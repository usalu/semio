import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./🔣️.json";

test("the run retention vectors agree with SQLite", () => {
  for (const row of fixture.updates) {
    const database = new Database(":memory:");
    database.run("create table task (id text primary key, incarnation text, started integer, run text)");
    const upsert = database.query(
      "insert into task values ('task', ?1, ?2, ?3) on conflict (id) do update set run = coalesce(excluded.run, case when task.incarnation = excluded.incarnation and task.started = excluded.started then task.run end), incarnation = excluded.incarnation, started = excluded.started",
    );
    for (const update of [row.previous, row.next]) upsert.run(update.incarnation, update.startedMs, update.runId);
    expect(database.query<{ run: string | null }, []>("select run from task").get()?.run ?? null, row.name).toBe(row.expected);
  }
});
