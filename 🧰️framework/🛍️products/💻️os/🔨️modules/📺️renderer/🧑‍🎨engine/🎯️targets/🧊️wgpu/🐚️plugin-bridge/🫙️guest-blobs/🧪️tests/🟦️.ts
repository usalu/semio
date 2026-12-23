/** 🧪️ A wgpu web turn's blob effects are served and completed on the instance that raised them, with `@noble/hashes` as
 * the address oracle. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { registerWgpuGuestBlobOwner, takeWgpuGuestBlobEffects } from "../🟦️.ts";

test("blob effects leave the turn and are answered on their instance", async () => {
  const double = new IndexedDbDouble(), store = browserBlobStore({ factory: double.factory });
  const bytes = Uint8Array.from({ length: 4_096 }, (_, at) => (at * 31) & 255);
  const answers: { instance: number; req: bigint; text: string }[] = [];
  let done: () => void = () => undefined;
  const answered = new Promise<void>((resolve) => (done = resolve));
  registerWgpuGuestBlobOwner("fixture", {
    instanceOf: (actorId) => (actorId === "fixture#7" ? 7 : undefined),
    complete: async (instance, req, outcome) => {
      answers.push({ instance, req, text: "ok" in outcome ? new TextDecoder().decode(outcome.ok) : "fault" });
      done();
    },
    report: (_, error) => {
      throw error;
    },
  });
  const turn = { effects: [{ tag: "blob-write", val: { req: 3n, params: { bytes } } }, { tag: "set-timer" }] };
  expect(takeWgpuGuestBlobEffects("fixture#7", turn, () => store).effects).toEqual([{ tag: "set-timer" }]);
  await answered;
  expect(answers).toEqual([{ instance: 7, req: 3n, text: Buffer.from(blake3(bytes)).toString("hex") }]);
  expect(takeWgpuGuestBlobEffects("other#1", turn, () => store)).toBe(turn);
});
