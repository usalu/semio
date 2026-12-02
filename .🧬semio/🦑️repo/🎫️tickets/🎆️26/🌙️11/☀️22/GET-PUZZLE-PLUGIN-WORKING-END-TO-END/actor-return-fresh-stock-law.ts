/** 🧾️ Checks the source-bound return laws independently with SQLite. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./actor-return-fresh-stock-law.json";

type Receipt = { phase: string; source: string | null; destination: string | null; owner: number | null; fresh: number };

test("written returns consume prepaid authority under a zero fresh item grant", () => {
  using db = new Database(":memory:");
  db.run("create table slot (phase text not null, source text, destination text, owner integer, prepaid integer not null, fresh integer not null check (fresh=0))");
  const rules = {
    prepare: db.query("update slot set phase='preparing' where phase='home' and source=$source and destination=$destination"),
    lend: db.query("update slot set phase='borrowed', prepaid=1 where phase='home' and source=$source and destination=$destination"),
    write: db.query("update slot set phase='written' where phase='borrowed' and prepaid=1 and source=$source and destination=$destination"),
    receive: db.query("update slot set phase=case when owner is null then 'empty' else 'home' end, source=case when owner is null then null else source end, destination=case when owner is null then null else destination end, prepaid=0 where phase='written' and prepaid=1 and source=$source and destination=$destination"),
    cancel: db.query("update slot set phase='home' where phase='preparing' and source=$source and destination=$destination"),
  };
  const read = db.query<Receipt, []>("select phase, source, destination, owner, fresh from slot");
  for (const { steps } of fixture.cases) {
    db.run("delete from slot");
    for (const [event, caller, destination, phase, owner] of steps) {
      if (event === "own") {
        db.run("insert into slot values ('home', ?, ?, ?, 0, 0)", [caller, destination, owner]);
      } else {
        expect(Object.hasOwn(rules, event)).toBe(true);
        rules[event as keyof typeof rules].run({ $source: caller, $destination: destination });
      }
      expect(read.get()).toEqual({
        phase,
        source: phase === "empty" ? null : "a",
        destination: phase === "empty" ? null : "slot",
        owner,
        fresh: 0,
      });
    }
  }
});
