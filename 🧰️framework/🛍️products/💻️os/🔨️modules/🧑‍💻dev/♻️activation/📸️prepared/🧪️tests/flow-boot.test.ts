import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./flow-boot.json" with {type:"json"};
import {preparedActivationCompleteV1, preparedBootCompleteV1} from "../📋️held-policy.ts";

test("the held Flow activation requires all ten current components", () => {
  const database = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const session = fixture.components.filter(id => id !== row.missing);
      const states = session.map(id => id === row.stale ? "stale" : "current");
      const oracle = database.query("select ? = 0 as boot, not exists (select value from json_each(?) except select value from json_each(?)) and not exists (select 1 from json_each(?) where value != 'current') as activation")
        .get(row.failed, JSON.stringify(fixture.components), JSON.stringify(session), JSON.stringify(states)) as {boot: number; activation: number};
      expect({boot: Boolean(oracle.boot), activation: Boolean(oracle.activation)}).toEqual({boot: row.boot, activation: row.activation});
      expect(preparedBootCompleteV1("flow", row.failed)).toBe(row.boot);
      expect(preparedActivationCompleteV1("flow", fixture.components, session, session, states)).toBe(row.activation);
    }
  } finally {
    database.close();
  }
});
