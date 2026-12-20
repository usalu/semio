import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../🧫️fixtures/🧹️retirement.json" with { type: "json" };
import rules from "../../🧬️generation/🧹️retirement/🧬️schema/🔣️.json" with { type: "json" };
import protocol from "../../🧬️schema/🧬️generation.json" with { type: "json" };

const recordFile = (key: string): string => (protocol.$defs.Protocol.const as Record<string, unknown>)[key] as string;

test("the retirement rules name only record files the installation protocol declares", () => {
  expect(rules.references.length).toBeGreaterThan(0);
  for (const key of rules.references) expect(recordFile(key)).toMatch(/\.json$/);
  expect(rules.references.map(recordFile).sort()).toEqual(["current.json", "dispatch-native.json", "dispatch-pending.json", "dispatch.json"]);
  expect(rules.graceSeconds).toBe(fixture.graceSeconds);
});

test("SQLite replays every neutral retirement case with the same removals and reasons", () => {
  const database = new Database(":memory:");
  try {
    database.run("create table generation (id text, age integer, running integer)");
    database.run("create table record (key text, rank integer, id text)");
    for (const row of fixture.cases) {
      database.run("delete from generation");
      database.run("delete from record");
      for (const generation of row.generations) database.run("insert into generation values (?, ?, ?)", [generation.id, generation.ageSeconds, (row.running as string[]).includes(generation.id) ? 1 : 0]);
      for (const [key, id] of Object.entries(row.records)) database.run("insert into record values (?, ?, ?)", [key, rules.references.indexOf(key), id]);
      const verdicts = database.query(
        `select id,
           case
             when exists (select 1 from record where record.id = generation.id) then 'referenced:' || (select key from record where record.id = generation.id order by rank limit 1)
             when running = 1 then 'in-use'
             when age < ? then 'recent'
             else 'removed'
           end as verdict
         from generation order by id`,
      ).all(rules.graceSeconds) as { id: string; verdict: string }[];
      const removed = verdicts.filter((verdict) => verdict.verdict === "removed").map((verdict) => verdict.id);
      const kept = Object.fromEntries(verdicts.filter((verdict) => verdict.verdict !== "removed").map((verdict) => [verdict.id, verdict.verdict]));
      expect({ name: row.name, removed, kept }).toEqual({ name: row.name, removed: row.expect.removed, kept: row.expect.kept as Record<string, string> });
    }
  } finally {
    database.close();
  }
});

test("SQLite resolves the shared generation marker across successive process exits", () => {
  const database = new Database(":memory:");
  try {
    expect(rules.holdFile).toBe(fixture.sharedHold.marker);
    const observe = database.query<{verdict:string;markers:number}, [string,string]>(`
      with held as (select value as holder, ?2 as marker from json_each(?1))
      select case when count(holder) > 0 then 'in-use' else 'removed' end as verdict,
             count(distinct marker) as markers from held`);
    for (const {holders, verdict, markers} of fixture.sharedHold.checkpoints) {
      expect(observe.get(JSON.stringify(holders), rules.holdFile)).toEqual({verdict, markers});
    }
  } finally { database.close(); }
});
