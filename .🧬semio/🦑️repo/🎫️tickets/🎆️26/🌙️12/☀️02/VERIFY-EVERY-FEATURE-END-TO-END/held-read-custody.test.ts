import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./held-read-custody.json";

test("bounded read custody agrees with SQLite and drains on cancellation", async () => {
  const db = new Database(":memory:");
  const oracle = db.query(`with a as (select cast(key as integer) i, value action from json_each(?)), stop as (select coalesce(min(i), 2147483647) i from a where action in ('cancel','change')) select cast(not exists(select 1 from a, stop where action='check' and a.i>stop.i) as integer) accepted, (select count(*) from a, stop where action='check' and a.i<stop.i) checks, 0 writer_during`);
  try {
    for (const row of cases) {
      let held = false, checks = 0, writer = false, cancelled = false, identity = "original";
      const run = async () => {
        held = true;
        try {
          for (const action of row.actions) {
            if (action === "writer") { writer = !held; continue; }
            if (action === "cancel") { cancelled = true; continue; }
            if (action === "change") { identity = "changed"; continue; }
            if (cancelled || identity !== "original") throw Error("scope invalid");
            checks++;
          }
        } finally { held = false; }
      };
      let accepted = true;
      try { await run(); } catch { accepted = false; }
      const actual = { accepted: Number(accepted), checks, writer_during: Number(writer) };
      expect(actual).toEqual(oracle.get(JSON.stringify(row.actions)));
      expect(held).toBe(false);
    }
  } finally { db.close(); }
});