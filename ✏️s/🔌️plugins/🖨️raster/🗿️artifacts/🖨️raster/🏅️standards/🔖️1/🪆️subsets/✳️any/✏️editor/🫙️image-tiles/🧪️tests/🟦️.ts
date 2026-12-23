/** 🧪️ The image tile fixture through the browser guest host: the image's tiles written one by one, cancelled midway, then
 * completed and read back by walking the tree, with `@noble/hashes` as the address oracle and an in-repo IndexedDB double. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { blobLinks, EncodeJob, imageLink, type TileLink } from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { browserBlobStore } from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { answerGuestBlob, type GuestBlobEffect } from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const pixels = () => {
  let state = fixture.image.seed >>> 0;
  return Uint8Array.from({ length: fixture.image.width * fixture.image.height * 4 }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};

test("tiles written are read back; after a cancel the walk finds one missing", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const send = (effect: GuestBlobEffect) => answerGuestBlob(store, "guest:tiles", effect);
  const blobs = new Map<string, Uint8Array>();
  const job = new EncodeJob(fixture.image.width, fixture.image.height);
  while (!job.step(pixels(), blobs, 1).done);
  const write = async (bytes: Uint8Array) => {
    const answer = await send({ tag: "blob-write", val: { req: 1n, params: { bytes } } });
    expect("ok" in answer && new TextDecoder().decode(answer.ok)).toBe(Buffer.from(blake3(bytes)).toString("hex"));
  };
  const walk = async () => {
    const pending: TileLink[] = [imageLink(job.result!)];
    for (let link = pending.pop(); link; link = pending.pop()) {
      const answer = await send({ tag: "blob-load", val: { req: 2n, params: { hash: link.hash } } });
      if ("fault" in answer) return false;
      expect(Array.from(answer.ok)).toEqual(Array.from(blobs.get(link.hash)!));
      pending.push(...blobLinks(link, answer.ok));
    }
    return true;
  };
  const all = [...blobs.values()];
  for (const bytes of all.slice(0, fixture.cancelAfterWrites)) await write(bytes);
  expect(await walk()).toBe(false);
  for (const bytes of all) await write(bytes);
  expect(await walk()).toBe(true);
});
