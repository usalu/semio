import { deepStrictEqual, equal, rejects } from "node:assert/strict";
import { createHash } from "node:crypto";
import { withWgpuPickedNaturalSourceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/📥️natural-action-range/🟦️.ts";

const payload = Buffer.from([9, 0, 3, 5, 211, 255, 0]);
const calls: string[] = [];
const source = {
  size: payload.length,
  read: async (start: number, end: number) => {
    calls.push("read " + start + " " + end);
    return payload.subarray(start, end);
  },
  release: async () => { calls.push("release"); },
};
await withWgpuPickedNaturalSourceV1(source, () => false, async file => {
  await rejects(file.slice(2, 8).arrayBuffer(), /wgpu-natural-source.range/);
  const a = await file.slice(0, 3).arrayBuffer();
  const b = await file.slice(3, 7).arrayBuffer();
  const actual = createHash("sha256").update(new Uint8Array(a)).update(new Uint8Array(b)).digest("hex");
  equal(actual, createHash("sha256").update(payload).digest("hex"));
});
deepStrictEqual(calls, ["read 0 3", "read 3 7", "release"]);

let cancelled = false;
let allowRead!: (value: Uint8Array) => void;
let releaseCount = 0;
const waiting = withWgpuPickedNaturalSourceV1({
  size: payload.length,
  read: () => new Promise(resolve => { allowRead = resolve; }),
  release: async () => { releaseCount++; },
}, () => cancelled, async file => file.slice(0, payload.length).arrayBuffer());
cancelled = true;
equal(releaseCount, 0);
allowRead(payload);
await rejects(waiting, /aborted/i);
equal(releaseCount, 1);
console.log("WGPU borrowed source exact ranges, original SHA-256, bounds, and cancelled release verified.");
