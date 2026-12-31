import { expect, test } from "bun:test";
import { createArchiveProgressWitnessV1 } from "./🟦️.ts";
import { createNoProgressWatchV1 } from "../⏱️command-stall/🟦️.ts";

test("only advancing live owned archive status changes the drain witness", () => {
  let live = true;
  const activation = { actorId: "a", activationGeneration: 1n, assertActive: () => { if (!live) throw Error("retired"); } };
  const witness = createArchiveProgressWitnessV1(() => live);
  const first = witness.begin(7, activation);
  expect(witness.read(7, activation)).toBe(0n);
  first.observe({ operation: 9, completed: 0 });
  first.observe({ operation: 9, completed: 3 });
  first.observe({ operation: 9, completed: 3 });
  first.observe({ operation: 10, completed: 100 });
  expect(witness.read(7, activation)).toBe(1n);
  const second = witness.begin(7, activation);
  second.observe({ operation: 10, completed: 2 });
  expect(witness.read(7, activation)).toBe(2n);
  first.end();
  first.observe({ operation: 9, completed: 4 });
  expect(witness.read(7, activation)).toBe(2n);
  live = false;
  second.observe({ operation: 10, completed: 3 });
  expect(witness.read(7, activation)).toBe(0n);
  live = true;
  const next = { ...activation, activationGeneration: 2n };
  expect(witness.read(7, next)).toBe(0n);
  const replacement = witness.begin(7, next);
  second.observe({ operation: 10, completed: 4 });
  replacement.observe({ operation: 11, completed: 1 });
  expect(witness.read(7, next)).toBe(1n);
  expect(witness.read(8, next)).toBe(0n);
});


test("only delivered forward progress resets the existing quiet watch", () => {
  let now = 0;
  const activation = { actorId: "a", activationGeneration: 1n, assertActive: () => {} };
  const witness = createArchiveProgressWitnessV1(() => true);
  const owner = witness.begin(7, activation);
  const watch = createNoProgressWatchV1(() => now, 300, 100);
  let observed = witness.read(7, activation);
  const poll = () => { const next = witness.read(7, activation); const result = watch.observe(next > observed); observed = next; return result; };
  now += 100; expect(poll()).toBeUndefined();
  owner.observe({ operation: 9, completed: 1 });
  now += 100; expect(poll()).toBeUndefined();
  owner.observe({ operation: 9, completed: 1 });
  now += 100; expect(poll()).toBeUndefined();
  owner.end(); owner.observe({ operation: 9, completed: 2 });
  now += 100; expect(poll()).toBeUndefined();
  now += 100; expect(poll()).toBe(300);
});
