import { afterEach, expect, it, vi } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { settleProgramRetirementsV1 } from "../../🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import cases from "./retirement-wait.json";
afterEach(() => vi.useRealTimers());
it.each(cases)("refuses opening when retirement is interrupted: $cause", async ({ cause, expected }) => {
  vi.useFakeTimers();
  const abort = new AbortController();
  const stuck = new Promise<void>(() => {});
  let outcome = "pending";
  void settleProgramRetirementsV1(new Set([stuck]), { signal: abort.signal, timeoutMs: 25 }).then(() => { outcome = "opened"; }, error => { outcome = error.message; });
  if (cause === "cancel") abort.abort();
  await vi.advanceTimersByTimeAsync(30);
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select case ? when 'cancel' then 'program-retirement.cancelled' else 'program-retirement.timeout' end as result").get(cause) as { result: string };
  expect(oracle.result).toBe(expected);
  expect(outcome).toBe(expected);
});

it("waits for retirements added during the wait and clears its timer", async () => {
  vi.useFakeTimers();
  const inFlight = new Set<Promise<void>>();
  let firstDone!: () => void, secondDone!: () => void;
  const first = new Promise<void>(resolve => { firstDone = resolve; });
  const second = new Promise<void>(resolve => { secondDone = resolve; });
  inFlight.add(first);
  void first.then(() => inFlight.delete(first));
  void second.then(() => inFlight.delete(second));
  let opened = false;
  const work = settleProgramRetirementsV1(inFlight, { timeoutMs: 100 }).then(() => { opened = true; });
  inFlight.add(second); firstDone();
  await vi.advanceTimersByTimeAsync(0);
  expect(opened).toBe(false);
  secondDone(); await work;
  expect(opened).toBe(true);
  expect(vi.getTimerCount()).toBe(0);
});
