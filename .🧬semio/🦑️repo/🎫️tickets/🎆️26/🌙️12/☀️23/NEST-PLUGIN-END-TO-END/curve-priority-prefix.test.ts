import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./curve-priority-prefix-cases.json";

test("priority processing cannot publish a non-authored prefix", () => {
  using db = new Database(":memory:");
  db.run("create table authored(pos integer primary key, copy integer)");
  for (const [pos, copy] of fixture.authored.entries()) db.run("insert into authored values (?,?)", [pos,copy]);
  for (const row of fixture.cases) {
    const ordered = [...row.placed,...row.unplaced];
    const prefix = db.query("select copy from authored where pos < ? order by pos").all(ordered.length) as {copy:number}[];
    const direct = (values: number[]) => values.every((v,i) => prefix.some(x=>x.copy===v) && (i===0 || prefix.findIndex(x=>x.copy===values[i-1]) < prefix.findIndex(x=>x.copy===v)));
    const actual = new Set(ordered).size === ordered.length && direct(row.placed) && direct(row.unplaced);
    expect(actual, row.label).toBe(row.accepted);
  }
});
