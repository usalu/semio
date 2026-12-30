/** ⏳️ Input queued behind slower work is unconfirmed only after a whole watchdog period without progress ahead of it. */
import { expect, vi, test } from "vitest";
import { OPERATION_SETTLE_WATCHDOG_MS, operationProgressedV1, watchOperationStallV1 } from "../../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the watchdog measures silence ahead of an operation, not its own wait", () => {
  expect(OPERATION_SETTLE_WATCHDOG_MS).toBe(law.watchdogMs);
  for (const row of law.cases) {
    vi.useFakeTimers();
    const operations = row.operations as [string, number][], stalled: number[] = [];
    const stops = operations.map(([lane, operation], index) => watchOperationStallV1(lane, BigInt(operation), () => stalled.push(index)));
    let now = 0;
    for (const [at, index] of row.completions as [number, number][]) {
      vi.advanceTimersByTime(at - now);
      now = at;
      stops[index]!();
      operationProgressedV1(operations[index]![0], BigInt(operations[index]![1]));
    }
    vi.advanceTimersByTime(row.at - now);
    expect([row.name, stalled]).toEqual([row.name, row.stalled]);
    for (const stop of stops) stop();
    vi.useRealTimers();
  }
});
