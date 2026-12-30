/** 🧪️ Desired atomic save-outcome law; this fixture does not claim a production implementation. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🧫️save-outcome-law.json";
import schema from "./🧫️save-outcome-law.schema.json";

test("only a matching settled current owner can clear a save refusal", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  for (const row of fixture.cases) {
    const accepted = row.active && row.writable && row.persisted && row.pending === 0 && row.failure === null && row.current.every((value, index) => value === row.outcome[index]);
    const oracle = db.query("select ?1 and ?2 and ?3 and ?4=0 and ?5 is null and ?6=?7 as accepted").get(row.active, row.writable, row.persisted, row.pending, row.failure, JSON.stringify(row.current), JSON.stringify(row.outcome)) as { accepted: number };
    expect([row.name, accepted, oracle.accepted === 1]).toEqual([row.name, row.accept, row.accept]);
  }
  db.close();
});
