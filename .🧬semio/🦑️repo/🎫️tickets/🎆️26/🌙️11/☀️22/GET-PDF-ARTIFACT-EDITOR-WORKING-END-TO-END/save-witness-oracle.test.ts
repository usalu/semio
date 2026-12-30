import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./save-witness-fixture.json";

test("frontier changes distinguish real progress from repeated fuel charges", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table rows(n integer, phase text, cursor integer, fuel integer, work integer)");
    const insert = db.prepare("insert into rows values(?, ?, ?, ?, ?)");
    fixture.rows.forEach((row, i) => insert.run(i, row.phase, row.cursor, row.fuel, row.work));
    const result = db.query(`select case when n=0 then 'initial'
      when phase != lag(phase) over w then 'phase'
      when cursor != lag(cursor) over w then 'advance'
      else 'unchanged' end as kind from rows window w as (order by n) order by n`).all();
    expect(result).toEqual(fixture.expected.map(kind => ({ kind })));
    expect(fixture.rows.length).toBeLessThanOrEqual(fixture.maxSamples);
  } finally { db.close(); }
});
