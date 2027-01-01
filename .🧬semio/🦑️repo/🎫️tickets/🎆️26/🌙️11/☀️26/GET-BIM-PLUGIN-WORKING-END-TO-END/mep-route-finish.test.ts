import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import cases from "./mep-route-finish.cases.json";

test("finishing an incomplete or unavailable route preserves its points", () => {
  using db = new Database(":memory:");
  const transition = db.query("select case when ?1 = 'point' then ?2+1 when ?1 = 'finish' and ?2 >= 2 and ?3 = 1 then 0 else ?2 end as count, case when ?1 = 'finish' and ?2 >= 2 and ?3 = 1 then 1 else 0 end as written");
  for (const row of cases) {
    let count = 0;
    const counts: number[] = [], writes: number[] = [];
    row.events.forEach((event, index) => {
      const result = transition.get(event, count, row.storeys[index]!) as {count:number;written:number};
      count = result.count; counts.push(count); writes.push(result.written);
    });
    expect(counts).toEqual(row.counts);
    expect(writes).toEqual(row.writes);
  }
  const review = JSON.parse(readFileSync(new URL("./🗑️generated/mep-route-finish-review.json", import.meta.url), "utf8"));
  const source = readFileSync(new URL("./🗑️generated/sheet-objects/" + review.changes[0].after, import.meta.url), "utf8");
  const commit = source.split("fn commit(&mut self,")[1]!.split("fn add(&mut self,")[0]!;
  expect(commit.indexOf("self.vertices.len() < 2")).toBeGreaterThan(-1);
  expect(commit.indexOf("self.vertices.len() < 2")).toBeLessThan(commit.indexOf("std::mem::take(&mut self.vertices)"));
  expect(commit.indexOf("ctx.storey()")).toBeLessThan(commit.indexOf("std::mem::take(&mut self.vertices)"));
});
