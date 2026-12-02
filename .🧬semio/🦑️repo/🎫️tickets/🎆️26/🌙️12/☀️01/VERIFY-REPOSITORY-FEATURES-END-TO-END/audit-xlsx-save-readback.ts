import { strict as assert } from "node:assert";
import { awaitVerifiedReadbackV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/💾️acknowledgment/🟦️.ts";
let listener: Parameters<Parameters<typeof awaitVerifiedReadbackV1<Uint8Array>>[0]["subscribe"]>[0];
const expected = new Uint8Array([37, 80, 68, 70]);
let reads = 0;
const result = awaitVerifiedReadbackV1<Uint8Array>({
  accepts: value => Buffer.compare(value, expected) === 0,
  signal: new AbortController().signal,
  current: () => true,
  timeoutMs: 200,
  subscribe: active => { listener = active; return () => {}; },
  submit: () => { listener.status(true); },
  probe: () => {},
  read: async () => ++reads === 1 ? new Uint8Array(0) : expected.slice(),
});
assert.deepEqual(await result, expected);
assert.equal(reads, 2);
