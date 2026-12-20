import { expect, test } from "bun:test";
import { HostEffectLedger, hostEffectKey } from "./🟦️.ts";
import fixture from "./🧫️fixtures/🧾️ledger.json" with { type: "json" };

test("cancellation follows one exact token and cannot evict a settled receipt", () => {
  const keys = fixture.sequences.map(sequence => hostEffectKey({
    receiver: fixture.receiver,
    operation: BigInt(fixture.operation),
    generation: BigInt(fixture.generation),
    sequence,
    attempt: fixture.attempt,
  }));
  const [receipt, load, next] = keys as [string, string, string];
  const ledger = new HostEffectLedger(fixture.capacity);
  expect(ledger.claim(receipt)).toBe(true);
  ledger.settle(receipt);
  expect(ledger.admit(load)).toBe(true);
  expect(ledger.signal(receipt).aborted).toBe(false);
  expect(ledger.claim(load)).toBe(true);
  expect(ledger.signal(load).aborted).toBe(true);
  expect(ledger.admit(next)).toBe(false);

  ledger.finish(load);
  expect(ledger.claim(next)).toBe(true);
  expect(ledger.has(load)).toBe(false);
  expect(ledger.settled(receipt)).toBe(true);
  expect(ledger.claim(receipt)).toBe(false);
  const nextSignal = ledger.signal(next);
  expect(nextSignal.aborted).toBe(false);
  ledger.retire();
  expect(nextSignal.aborted).toBe(true);
  expect(ledger.has(receipt)).toBe(false);
});
