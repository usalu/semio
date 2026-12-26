/** 🧪️ The image tile fixture through the browser guest host: the image's tiles written one by one, interrupted midway, then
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

test("tiles written are read back; an interrupted write leaves a missing child", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const requested: string[] = [];
  const send = (effect: GuestBlobEffect) => answerGuestBlob(store, "guest:tiles", effect, async (hash) => { requested.push(hash); return undefined; });
  const blobs = new Map<string, Uint8Array>();
  const job = new EncodeJob(fixture.image.width, fixture.image.height);
  const samples = pixels();
  while (!job.step(samples, blobs, 1).done);
  const write = async (bytes: Uint8Array) => {
    const answer = await send({ tag: "blob-write", val: { req: 1n, params: { bytes } } });
    expect("ok" in answer && new TextDecoder().decode(answer.ok)).toBe(Buffer.from(blake3(bytes)).toString("hex"));
  };
  const walk = async () => {
    const pending: TileLink[] = [imageLink(job.result!)];
    for (let link = pending.pop(); link; link = pending.pop()) {
      const answer = await send({ tag: "blob-load", val: { req: 2n, params: { hash: link.hash } } });
      if ("fault" in answer) return link.hash;
      expect(Array.from(answer.ok)).toEqual(Array.from(blobs.get(link.hash)!));
      pending.push(...blobLinks(link, answer.ok));
    }
    return undefined;
  };
  const all = [...blobs.values()];
  const root = imageLink(job.result!);
  const children = blobLinks(root, blobs.get(root.hash)!);
  expect(children.length).toBeGreaterThan(0);
  const partial = [root, children[0]!];
  expect(partial).toHaveLength(fixture.cancelAfterWrites);
  for (const link of partial) await write(blobs.get(link.hash)!);
  const missing = await walk();
  expect(missing).toBeDefined();
  expect(partial.some((link) => link.hash === missing)).toBe(false);
  expect(blobs.has(missing!)).toBe(true);
  expect(requested).toEqual([missing!]);
  for (const bytes of all) await write(bytes);
  expect(await walk()).toBeUndefined();
});
