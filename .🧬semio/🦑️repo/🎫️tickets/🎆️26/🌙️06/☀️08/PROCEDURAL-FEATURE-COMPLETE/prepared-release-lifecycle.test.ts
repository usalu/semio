import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./prepared-release-lifecycle.schema.json";
import fixture from "./prepared-release-lifecycle.json";

test("the neutral lifecycle agrees with SQLite and refuses missing custody transitions", () => {
  const ajv = new Ajv({ allErrors:true });
  expect(ajv.validate(schema, fixture), JSON.stringify(ajv.errors)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE transitions (from_state TEXT, event TEXT, to_state TEXT, PRIMARY KEY(from_state,event))");
    const insert = db.prepare("INSERT INTO transitions VALUES (?1,?2,?3)");
    for (const [from,event,to] of fixture.transitions) insert.run(from!,event!,to!);
    const step = db.prepare("SELECT to_state FROM transitions WHERE from_state=?1 AND event=?2");
    const table = new Map(fixture.transitions.map(([from,event,to]) => [JSON.stringify([from,event]),to]));
    for (const row of fixture.cases) {
      let state = "idle", oracle = "idle";
      for (const event of row.events) {
        state = table.get(JSON.stringify([state,event])) ?? "refused";
        oracle = (step.get(oracle,event) as {to_state:string} | null)?.to_state ?? "refused";
      }
      expect(state).toBe(row.state);
      expect(oracle).toBe(row.state);
    }
  } finally { db.close(); }
});
