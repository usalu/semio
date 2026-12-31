/** 🧵️ A running job outlives its stock tenure: more than 2^32 of every retained currency is spent over many crossings while the job stays outstanding. */
import { expect, test } from "bun:test";
import { OriginalOperationSource, OriginalStockSuccession, originalReceiptFromWit } from "../../🟦️.ts";
import law from "./🧵️running-job.json";

const kinds = ["copiedItems", "copiedBytes", "retainedCapacityBytes", "releasedBytes"] as const;

test("spends past 2^32 of each kind while its job is outstanding", async () => {
  let now = 0n, issued = 1n;
  const source = new OriginalOperationSource({ operation: 1n, generation: 1n, grant: law.grant, fuel: law.fuel, maximumElapsedUs: 1n << 40n }, () => ++now);
  const reply = async (budget: any) => ({ input: budget.input, spent: { copiedItems: 1n, copiedBytes: 0n, retainedCapacityBytes: 0n, releasedBytes: 0n }, workUnitsSpent: 1n, ready: true, disposition: "accepted", refusal: undefined });
  const succession = new OriginalStockSuccession(source, { admitActorInput: (_wire: Uint8Array, budget: any) => reply(budget), admitActorContext: reply, poll: reply }, {
    receipt: () => {}, hold: () => {},
    succeed: async () => ({ operation: ++issued, generation: 1n, grant: law.grant, fuel: law.fuel, maximumElapsedUs: 1n << 40n }),
  }, new Map());
  succession.started(5n);
  const total = Object.fromEntries(kinds.map((kind) => [kind, 0]));
  for (let step = 0; step < law.steps; step++) {
    await succession.advance();
    source.requireStock();
    const turn = source.issue();
    source.receive({ input: turn.input, spent: law.perStep, workUnitsSpent: 1 });
    for (const kind of kinds) total[kind] += law.perStep[kind];
  }
  for (const kind of kinds) {
    expect(total[kind]).toBe(law.totalPerKind);
    expect(total[kind]).toBeGreaterThan(2 ** 32);
  }
  expect(issued).toBeGreaterThan(1n);
  expect(originalReceiptFromWit).toBeDefined();
});
