import { expect, test } from "bun:test";
import fixture from "./cases.json" with { type: "json" };
import { advanceProgramBatch, RETAINED_BATCH_RESERVE_BYTES, RETAINED_BATCH_SOFT_BYTES, retainedBatchLimit } from "./🟦️.ts";

function* program(costs: readonly number[]): Generator<number, string, void> { for (const cost of costs) yield cost; return "end"; }

for (const row of fixture.cases) test(row.name, () => {
  const moves = program(row.costs);
  const actual: { done: boolean; bytes: number }[] = [];
  for (let call = 0; call < 64; call++) { const step = advanceProgramBatch(moves, row.grant, "grant"); actual.push({ done: step.done, bytes: step.bytes }); if (step.done) break; }
  expect(actual).toEqual(row.batches);
  expect(actual.reduce((sum, step) => sum + step.bytes, 0)).toBe(row.costs.reduce((sum, cost) => sum + cost, 0));
});

test("every batch spends the exact move sequence of the unbatched program, in order, under every grant", () => {
  const costs = Array.from({ length: 997 }, (_, index) => 16 + (index * 37) % 544);
  const reference = Iterator.from(program(costs)).toArray();
  for (const grant of [{ maxItems: 1, maxBytes: 4096 }, { maxItems: 7, maxBytes: 4096 }, { maxItems: 256, maxBytes: 4096 }, { maxItems: 256, maxBytes: 65536 }, { maxItems: 4096, maxBytes: 1 << 20 }]) {
    const moves = program(costs); const seen: number[] = []; let calls = 0;
    const spy = { next: () => { const current = moves.next(); if (!current.done) seen.push(current.value); return current; } } as unknown as Generator<number, string, void>;
    for (;;) { calls++; const step = advanceProgramBatch(spy, grant); expect(step.bytes).toBeLessThanOrEqual(retainedBatchLimit(grant) + 560); if (step.done) break; }
    expect(seen).toEqual(reference);
    expect(calls).toBeGreaterThanOrEqual(Math.ceil(costs.length / grant.maxItems));
  }
});

test("a move above the grant is refused exactly as the unbatched advance refused it", () => {
  const row = fixture.overspend;
  expect(() => advanceProgramBatch(program(row.costs), row.grant, row.fault)).toThrow(row.fault);
  expect(() => advanceProgramBatch(program(row.costs), row.grant)).not.toThrow();
});

test("the byte limit never exceeds the soft cap and always leaves the reserve of the grant", () => {
  for (const maxBytes of [4096, 8192, 65536, 1 << 20]) expect(retainedBatchLimit({ maxItems: 256, maxBytes })).toBe(Math.min(RETAINED_BATCH_SOFT_BYTES, maxBytes - RETAINED_BATCH_RESERVE_BYTES));
});
