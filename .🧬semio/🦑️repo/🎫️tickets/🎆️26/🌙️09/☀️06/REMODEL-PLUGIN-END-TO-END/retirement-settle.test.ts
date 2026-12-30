import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import law from "./retirement-settle-law.json" with { type: "json" };
import schema from "./retirement-settle-schema.json" with { type: "json" };
import { settleProgramRetirementsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
test("tracked program retirements never settle while failed or still present", async () => {
  expect(new Ajv({ strict: false }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try { for (const row of law.cases) {
    const oracle = db.query("select case when ? = 'failure' then 'failure' when ? = 'continued-work' then 'pending' else 'settled' end as outcome").get(row.mode, row.mode) as {outcome:string};
    expect(oracle.outcome).toBe(row.expect);
    const inFlight = new Set<Promise<unknown>>();
    if (row.mode === "failure") { const p = Promise.resolve().then(() => { throw Error("retirement failed"); }); inFlight.add(p); void p.then(() => inFlight.delete(p), () => inFlight.delete(p)); }
    if (row.mode === "success") { const p = Promise.resolve(); inFlight.add(p); void p.then(() => inFlight.delete(p)); }
    if (row.mode === "continued-work") { let count = 0; const add = () => { const p = Promise.resolve().then(() => { inFlight.delete(p); if (++count < 1000) add(); }); inFlight.add(p); }; add(); }
    const actual = await settleProgramRetirementsV1(inFlight, row.rounds).then(() => "settled", (error: Error) => error.message === "retirement failed" ? "failure" : error.message === "program-retirement.not-settled" ? "pending" : "other");
    expect(actual).toBe(row.expect);
  } } finally { db.close(); }
});

test("an observed retirement failure preserves its error and fences the waiting open", async () => {
  const failure = new Error("exact retirement failure"), inFlight = new Set<Promise<unknown>>();
  const retired = Promise.resolve().then(() => { throw failure; }); inFlight.add(retired);
  void retired.then(() => inFlight.delete(retired), () => inFlight.delete(retired));
  let opened = false;
  const opening = settleProgramRetirementsV1(inFlight).then(() => { opened = true; });
  await expect(opening).rejects.toBe(failure);
  expect(opened).toBe(false);
});

import cancellation from "./retirement-cancel-law.json" with { type: "json" };
import cancellationSchema from "./retirement-cancel-schema.json" with { type: "json" };
test("cancellation law matches SQLite", () => {
  expect(new Ajv({ strict: false }).compile(cancellationSchema)(cancellation)).toBe(true);
  const db = new Database(":memory:");
  try { for (const row of cancellation.cases) {
    const result = db.query("select case when ? then 'cancelled' else 'settled' end as outcome").get(row.aborted ? 1 : 0) as { outcome: string };
    expect(result.outcome).toBe(row.outcome);
  } } finally { db.close(); }
});

test("cancelling one wait leaves its real retirement fenced for another open", async () => {
  const abort = new AbortController(), reason = Error("open cancelled");
  let finish!: () => void, opened = false;
  const retirement = new Promise<void>(resolve => { finish = resolve; });
  const inFlight = new Set<Promise<unknown>>([retirement]);
  void retirement.then(() => inFlight.delete(retirement));
  const cancelled = settleProgramRetirementsV1(inFlight, 64, abort.signal).then(() => "settled", error => error === reason ? "cancelled" : "wrong");
  abort.abort(reason);
  expect(await cancelled).toBe("cancelled");
  expect(inFlight.has(retirement)).toBe(true);
  const next = settleProgramRetirementsV1(inFlight).then(() => { opened = true; });
  await Promise.resolve();
  expect(opened).toBe(false);
  finish();
  await next;
  expect(opened).toBe(true);
});

test("a pre-aborted open never proceeds even with an empty set", async () => {
  const abort = new AbortController(), reason = Error("cancelled"); abort.abort(reason);
  await expect(settleProgramRetirementsV1(new Set(), 64, abort.signal)).rejects.toBe(reason);
});

test("a cancelled waiter does not conceal the original retirement failure from another waiter", async () => {
  const abort = new AbortController(), cancelled = Error("cancelled"), failure = Error("retirement failed later");
  let reject!: (reason: unknown) => void;
  const retirement = new Promise<void>((_, fail) => { reject = fail; });
  const inFlight = new Set<Promise<unknown>>([retirement]);
  void retirement.then(() => inFlight.delete(retirement), () => inFlight.delete(retirement));
  const first = settleProgramRetirementsV1(inFlight, 64, abort.signal);
  const other = settleProgramRetirementsV1(inFlight);
  abort.abort(cancelled);
  await expect(first).rejects.toBe(cancelled);
  expect(inFlight.has(retirement)).toBe(true);
  reject(failure);
  await expect(other).rejects.toBe(failure);
});
