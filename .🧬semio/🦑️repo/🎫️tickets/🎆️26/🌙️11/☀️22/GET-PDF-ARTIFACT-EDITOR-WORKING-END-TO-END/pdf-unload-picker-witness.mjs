import { strict as assert } from "node:assert";
import { pickOriginalMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 7, documentId: "pdf-test", baseRevision: "ab".repeat(32) };
const request = { loan, kind: 1, maximumFileBytes: 8192 };
const file = { name: "attachment.pdf", type: "application/pdf", size: 4097, slice: (start, end) => ({ arrayBuffer: async () => new Uint8Array(end - start).buffer }) };
async function run(stale) {
  let current = true, release, transferCount = 0, finished = 0;
  const progress = [], events = [];
  const selected = new Promise(resolve => { release = resolve; });
  const result = pickOriginalMedia(request, {
    current: () => current,
    cross: async (frame, bytes, valid) => {
      events.push({ kind: frame.kind, loan: frame.loan, bytes: bytes?.length ?? 0 });
      assert(valid());
    },
  }, () => selected, () => current, () => {
    transferCount++;
    return { signal: new AbortController().signal, progress: (done, total) => progress.push([done, total]), finish: () => finished++ };
  });
  if (stale) current = false;
  release([file]);
  return { status: await result, events, transferCount, progress, finished };
}
const live = await run(false);
assert.equal(live.status, "complete");
assert.deepEqual(live.events.map(event => [event.kind, event.bytes]), [["begin",0],["page",4096],["page",1],["complete",0]]);
assert.deepEqual(live.progress, [[4096,4097],[4097,4097]]);
assert.equal(live.finished, 1);
const stale = await run(true);
assert.equal(stale.status, "cancelled");
assert.deepEqual(stale.events, [{kind:"cancel", loan, bytes:0}]);
assert.equal(stale.transferCount, 0);
assert.deepEqual(stale.progress, []);
assert.equal(stale.finished, 0);
console.log("Actual picker helper: a late stale selection sends only its exact-loan cancellation; the live control sends bounded pages and finishes once.");
