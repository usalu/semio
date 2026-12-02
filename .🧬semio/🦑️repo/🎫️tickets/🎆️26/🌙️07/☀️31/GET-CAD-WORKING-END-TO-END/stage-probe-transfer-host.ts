import { strict as assert } from "node:assert";
import { createOriginalMediaExchange } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-exchange.ts";
import { pickOriginalMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
const body = new TextEncoder().encode("o tri\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
const request = { kind: 1, maximumFileBytes: 8388608, loan: { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "cad", baseRevision: "3".repeat(64) } };
const phases: string[] = [];
const exchange = createOriginalMediaExchange(request, 1n, 1n, {
  current: () => true, retired: () => false, assertOriginalActivation() {}, serialize: run => run(),
  async turn(crossing) {
    assert.ok(crossing);
    phases.push(crossing.identity.phase);
    if (crossing.page) assert.deepEqual(crossing.page.bytes, body);
    return { ingress: { tag: "original-media-ack", val: { ...crossing.identity, result: "accepted" } } };
  },
  async settle() {}, async yieldTurn() {}, now: () => Date.now(),
});
const source = { name: "triangle.obj", type: "", size: body.length, slice: (start: number, end: number) => ({ arrayBuffer: async () => body.slice(start, end).buffer }) };
const progress: number[] = [];
const result = await pickOriginalMedia(request, exchange, async () => [source], () => true, () => ({ signal: new AbortController().signal, progress: done => progress.push(done), finish() {} }));
assert.equal(result, "complete"); assert.deepEqual(phases, ["begin", "page", "complete"]); assert.deepEqual(progress, [body.length]);
console.log("Synthetic host transfer passed:", phases.join(", "), body.length, "bytes");
