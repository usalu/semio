import { expect, it } from "vitest";
import { ActorMutationBarrierV1 } from "../🟦️.ts";
import cases from "./capacity.json";

it.each(cases)("bounds concurrent actions and retires once at capacity $capacity", ({ capacity }) => {
  const barrier = new ActorMutationBarrierV1(capacity);
  const holds = Array.from({ length: capacity }, () => barrier.admit()!);
  expect(holds.every(Boolean)).toBe(true);
  expect(barrier.admit()).toBeNull();
  holds[0]!.finish(true);
  holds[0]!.finish(true);
  const next = barrier.admit();
  expect(next).not.toBeNull();
  expect(barrier.admit()).toBeNull();
  expect(next!.current()).toBe(true);
  barrier.close();
  expect(next!.current()).toBe(false);
  next!.finish(true);
  holds.forEach(hold => hold.finish(true));
  expect(barrier.admit()).toBeNull();
});
