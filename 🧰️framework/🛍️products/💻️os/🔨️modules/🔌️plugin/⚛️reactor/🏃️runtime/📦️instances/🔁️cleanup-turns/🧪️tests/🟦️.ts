import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import law from "../pump-cycle-cases.json";
import schema from "../🧬️schema/🔣️.json";

const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");

test("the pump cycle gate agrees with an independent relational reading", () => {
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const gate = db.query("SELECT ?1 = 0 OR (?2 AND NOT ?3 AND NOT ?4 AND ?5 > 0 AND ?6 > 0 AND (?1 < ?7 OR (?8 AND ?1 < ?7 * ?9))) AS open");
    for (const row of law.gate) expect(gate.get(row.event, Number(row.ready), Number(row.cancelled), Number(row.yielding), row.items, row.depth, law.cycle.length, Number(row.further), law.cyclesPerTurn)).toEqual({ open: Number(row.open) });
  } finally {
    db.close();
  }
});

test("a whole cycle per turn costs one turn per maintenance step", () => {
  const db = new Database(":memory:");
  try {
    const turns = db.query("WITH RECURSIVE event(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM event WHERE i < (?2 - 1) * ?3) SELECT max(i / ?1) + 1 AS turns FROM event");
    for (const row of law.turns) expect(turns.get(row.eventsPerTurn, row.steps, law.cycle.length)).toEqual({ turns: row.turns });
  } finally {
    db.close();
  }
});

test("the live cleanup turn drives the whole cycle", () => {
  expect(source).toContain(`pub const RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS: usize = ${law.cycle.length};`);
  expect(source).toContain("runtime_live_cleanup_pump_cycle(cell,generation,&mut pump,cx)");
});
