import { expect, test } from "bun:test";
import { shardWorkerMessageHandlerSource } from "../../📨️message-handler/🟦️.ts";
import { isGuestTrapV1 } from "../🟦️.ts";

const TRAPPING_GUEST = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 7, 8, 1, 4, 116, 114, 97, 112, 0, 0, 10, 5, 1, 3, 0, 0, 11]);

test("a trapping guest is recognized, alone and as a cause", async () => {
  const { instance } = await WebAssembly.instantiate(TRAPPING_GUEST);
  let trap: unknown;
  try { (instance.exports["trap"] as () => void)(); } catch (error) { trap = error; }
  expect(trap).toBeInstanceOf(WebAssembly.RuntimeError);
  expect(isGuestTrapV1(trap)).toBe(true);
  expect(isGuestTrapV1(new Error("original-turn.refused", { cause: trap }))).toBe(true);
});

test("guest faults and host errors are not traps", () => {
  for (const value of [undefined, null, "unreachable", new Error("actor-poll.terminal"), { code: "plugin.internal", message: "unreachable" }]) expect(isGuestTrapV1(value)).toBe(false);
});

test("the shard worker reports a trap of a turn to the host", () => {
  const source = shardWorkerMessageHandlerSource();
  expect(source).toContain("const isGuestTrap = ");
  expect(source).toContain('self.postMessage({ kind: "trap", actorId, activationGeneration: requestActor.activationGeneration');
});
