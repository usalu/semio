import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";
import { toolRunPanelTerminalV1 } from "../../🟦️.ts";

test("terminal run identities request one history refresh per observation", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  db.run("create table prior (id integer primary key)");
  let previous = new Set<bigint>();
  for (const step of fixture.steps) {
    const nodes = step.runs.map(([id, terminal]) => ({ key: `framework.toolRun.${id}`, children: terminal ? [{ key: `framework.toolRun.${id}.toolRunDismiss`, children: [] }] : [] }));
    const result = toolRunPanelTerminalV1(previous, { children: nodes } as never);
    const terminal = step.runs.filter(([, done]) => done).map(([id]) => Number(id));
    const oracle = terminal.some((id) => !db.query("select id from prior where id = ?").get(id));
    expect(result.refresh).toBe(oracle);
    expect(result.refresh).toBe(step.refresh);
    db.run("delete from prior");
    for (const id of terminal) db.run("insert into prior values (?)", [id]);
    previous = result.terminal;
  }
  db.close();
});
