/** 🧪️ The blob port fixture through the browser guest host: tiles written one after another, cancelled midway, read back,
 * with `@noble/hashes` as the address oracle and an in-repo IndexedDB double. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { answerGuestBlob, type GuestBlobEffect } from "../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { browserBlobStore } from "../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};

test("tiles written before a cancel are readable, the ones never sent are absent", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const send = (effect: GuestBlobEffect) => answerGuestBlob(store, "guest:port", effect);
  for (const blob of fixture.blobs) expect(Buffer.from(blake3(noise(blob.seed, blob.length))).toString("hex")).toBe(blob.address);
  for (const blob of fixture.blobs.slice(0, fixture.cancelAfter)) {
    const answer = await send({ tag: "blob-write", val: { req: 1n, params: { bytes: noise(blob.seed, blob.length) } } });
    expect("ok" in answer && new TextDecoder().decode(answer.ok)).toBe(blob.address);
  }
  for (const [index, blob] of fixture.blobs.entries()) {
    const answer = await send({ tag: "blob-load", val: { req: 2n, params: { hash: blob.address } } });
    if (index < fixture.cancelAfter) expect("ok" in answer && Array.from(answer.ok)).toEqual(Array.from(noise(blob.seed, blob.length)));
    else expect("fault" in answer).toBe(true);
  }
});
