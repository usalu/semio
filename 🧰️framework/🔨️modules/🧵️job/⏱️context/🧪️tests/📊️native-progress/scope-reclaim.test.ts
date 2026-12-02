import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { Database } from "bun:sqlite";
import law from "./🧫️fixtures/scope-reclaim.json";
import schema from "./🧫️fixtures/scope-reclaim.schema.json";

test("acknowledged scope rows can be recycled across successive owners", () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.run("create table scope_row (id integer primary key, acknowledged integer not null)");
    let turns = 0;
    for (let completed = 0; completed < law.successes; completed++) {
      if ((db.query("select count(*) as n from scope_row").get() as { n: number }).n === law.cells) {
        db.run("delete from scope_row where id = (select min(id) from scope_row where acknowledged = 1)");
        turns++;
      }
      db.query("insert into scope_row (id, acknowledged) values (?, 1)").run(completed);
      turns++;
    }
    expect(turns).toBeLessThanOrEqual(law.maximumTurns);
  } finally {
    db.close();
  }
});
