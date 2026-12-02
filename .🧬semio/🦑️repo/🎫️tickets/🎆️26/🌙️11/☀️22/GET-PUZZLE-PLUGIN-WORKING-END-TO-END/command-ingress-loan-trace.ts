/** 🧪️ SQLite checks the required donor custody transitions independently of the Rust slot. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./command-ingress-loan-trace.json";

test("durable ingress donor retains its source through partial lend, return and cancellation", () => {
  const db = new Database(":memory:");
  db.run("create table lane (state text not null, source text, donor text)");
  for (const scenario of fixture.cases) {
    db.run("delete from lane");
    db.run("insert into lane values ('empty', null, null)");
    const observed: string[] = [];
    for (const event of scenario.events) {
      switch (event) {
        case "prepare": db.run("update lane set state='preparing', source=?, donor=? where state in ('empty','idle','preparing') and (source is null or source=?) and (donor is null or donor=?)", [scenario.source, scenario.donor, scenario.source, scenario.donor]); break;
        case "borrow": db.run("update lane set state='borrowed' where state='preparing' and source=? and donor=?", [scenario.source, scenario.donor]); break;
        case "return": db.run("update lane set state='returned' where state='borrowed' and source=? and donor=?", [scenario.source, scenario.donor]); break;
        case "cancel": db.run("update lane set state='returning' where state='preparing' and source=? and donor=?", [scenario.source, scenario.donor]); break;
        case "settle": db.run("update lane set state='idle' where state in ('returned','returning') and source=? and donor=?", [scenario.source, scenario.donor]); break;
        case "release": db.run("update lane set state='empty', source=null, donor=null where state='idle' and source=? and donor=?", [scenario.source, scenario.donor]); break;
        case "foreign": db.run("update lane set state='borrowed' where state='preparing' and source='foreign' and donor=?", [scenario.donor]); break;
        default: throw new Error(`unknown event ${event}`);
      }
      const lane = db.query("select state, source, donor from lane").get() as {state:string;source:string|null;donor:string|null};
      observed.push(lane.state);
      if (lane.state !== "empty") expect([lane.source, lane.donor]).toEqual([scenario.source, scenario.donor]);
    }
    expect(observed).toEqual(scenario.states);
  }
  db.close();
});
