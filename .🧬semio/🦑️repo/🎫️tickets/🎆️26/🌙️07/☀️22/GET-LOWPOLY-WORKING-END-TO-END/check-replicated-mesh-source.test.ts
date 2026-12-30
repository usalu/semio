import assert from "node:assert/strict";
import { test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

const { byteFileUrl } = await import(new URL("../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts", import.meta.url).href);
const { worldGlbProgress, resetWorldGlbCache, retainWorldGlbSource } = await import(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🟦️.tsx", import.meta.url).href);
const payload = new Uint8Array([0, 27, 128, 255]);
const reference = byteFileUrl({ root: Buffer.from(blake3(payload)).toString("hex"), byteSize: payload.length });
assert.ok(reference);

test("an unopened replicated mesh can report progress and release its consumer", () => {
  assert.equal(worldGlbProgress.active(reference), undefined);
  resetWorldGlbCache(reference);
  const release = retainWorldGlbSource(reference);
  assert.equal(typeof release, "function");
  release();
});
