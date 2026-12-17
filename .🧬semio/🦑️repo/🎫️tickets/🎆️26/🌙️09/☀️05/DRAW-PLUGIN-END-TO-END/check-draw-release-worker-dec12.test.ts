/** 📨 Exercises the coordinator-based worker codec over an actual transferable wire. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { resolve } from "node:path";
import { MessageChannel } from "node:worker_threads";
import { test } from "bun:test";

const sources = await Bun.file(new URL("./🗑️generated/draw-release-independent-syntax.json", import.meta.url)).json();
const filename = "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
assert.equal(new Bun.CryptoHasher("sha256").update(sources[filename]).digest("hex"),
  "9ddcf25e47d22201464a224e6ee5f394f97540077cbd07e75f03227dbbe9ee3d");
const absolute = resolve(filename);
Bun.plugin({ name: "Exact coordinator Draw worker codec", setup(builder) {
  builder.onLoad({filter: new RegExp("^" + RegExp.escape(absolute) + "$")}, () =>
    ({contents: sources[filename], loader: "ts"}));
}});
const codec = await import(absolute);
const pack = await import(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const digest = "a".repeat(64);
const mounted = {
  kind: "browser-actor-ui-mounted",
  scope: {spaceId: "draw-space", documentId: "draw-document"},
  clientInstanceId: "00000000-0000-4000-8000-000000000001",
  activationGeneration: "1",
  instanceId: 7,
  verifiedSurfaceId: "drawing-editor",
  windowKindId: "editor",
  catalogGenerationId: digest,
  componentSha256: digest,
  descriptorSha256: digest,
  browserActorSha256: digest,
  activeCheckpointId: digest,
  descriptorDigestV1: digest,
  frontier: {documentId: "draw-document", headEditId: "", headEditOrdinal: 0, lastCommitSeq: 0, chainHash: Array(32).fill(0)},
  uiRevision: 1,
  treeRange: true,
  typedOperationCancel: true,
};

test("the actual composed worker wire transfers mounted capabilities and rejects invalid flags", async () => {
  const packed = pack.encodePackValue(mounted);
  const bytes = codec.encodeBackboneWorkerResponse(mounted);
  assert.deepEqual(Buffer.from(bytes), Buffer.concat([Buffer.of(codec.BACKBONE_WORKER_WIRE_MAGIC), Buffer.from(packed)]));
  const {port1, port2} = new MessageChannel();
  try {
    const event = once(port2, "message");
    port1.postMessage(bytes, [bytes.buffer]);
    assert.equal(bytes.byteLength, 0);
    const [transferred] = await event;
    assert.deepEqual(codec.decodeBackboneWorkerResponse(transferred), mounted);
    for (const flag of ["treeRange", "typedOperationCancel"]) {
      const bad = pack.encodePackValue({...mounted, [flag]: false});
      assert.throws(() => codec.decodeBackboneWorkerResponse(Buffer.concat([Buffer.of(1), Buffer.from(bad)])),
        /invalid mounted/);
    }
  } finally {
    port1.close();
    port2.close();
  }
});
