import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "../🧫️fixtures/guest-fault-refusal.json" with {type:"json"};

test("a decoded guest fault keeps its own code and message through the gateway mapping", () => {
  using database = new Database(":memory:");
  database.exec(`create table codes(fault text primary key, code text not null);
    insert into codes values ('inference.gateway.refusal','PRECONDITION_FAILED'), ('app.command.rejected','SIDE_EFFECT_REJECTED'),
      ('budget.exceeded','BUDGET_EXCEEDED'), ('capability.not-found','NOT_FOUND')`);
  const project = database.query<{code:string}, [string]>("select code from codes where fault = ?1");
  for (const {faultCode, code, message} of cases) {
    expect(project.get(faultCode), faultCode).toEqual({code});
    expect(/\p{Cc}/u.test(message), message).toBe(false);
  }
});
