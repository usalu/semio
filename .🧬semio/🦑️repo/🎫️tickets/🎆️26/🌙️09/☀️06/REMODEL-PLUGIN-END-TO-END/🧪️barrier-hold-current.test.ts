import { expect, test } from "bun:test";
import { ActorMutationBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";

test("an admitted hold stays live through a pause and retires on finish or close", () => {
  const barrier = new ActorMutationBarrierV1(4), hold = barrier.admit()!;
  expect(hold.current()).toBe(true);
  const pause = barrier.pause()!;
  expect(hold.current()).toBe(true);
  hold.finish(true); expect(hold.current()).toBe(false); pause.release();
  const next = barrier.admit()!; expect(next.current()).toBe(true);
  barrier.close(); expect(next.current()).toBe(false); next.finish(false);
});
test("a child remains current after its parent finishes", () => {
  const barrier = new ActorMutationBarrierV1(4), parent = barrier.admit()!, child = parent.hold();
  parent.finish(true); expect(parent.current()).toBe(false); expect(child.current()).toBe(true);
  child.finish(true); expect(child.current()).toBe(false);
});
