/** 🧪️ A guest's blob round trip through the browser host, over the blob folder fixture the native store reads, with
 * `@noble/hashes` as the address oracle and an in-repo IndexedDB double. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import fixture from "../../../../../../../../../🔨️modules/📁️filesystem/🫙️blob-folder/🧪️tests/🧫️fixtures/🔣️.json";
import { answerGuestBlob, GUEST_BLOB_MAXIMUM_BYTES, type GuestBlobEffect } from "../../🛰️runtime-singletons/guest-blob-effect.ts";

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const write = (bytes: Uint8Array): GuestBlobEffect => ({ tag: "blob-write", val: { req: 1n, params: { bytes } } });
const load = (hash: string): GuestBlobEffect => ({ tag: "blob-load", val: { req: 2n, params: { hash } } });

test("a guest reads back what it wrote, across a reload", async () => {
  const double = new IndexedDbDouble();
  const open = () => browserBlobStore({ factory: double.factory });
  for (const blob of fixture.blobs.filter(blob => blob.length <= GUEST_BLOB_MAXIMUM_BYTES)) {
    const bytes = noise(blob.seed, blob.length);
    expect(Buffer.from(blake3(bytes)).toString("hex")).toBe(blob.address);
    const written = await answerGuestBlob(open(), "guest:actor", write(bytes));
    expect("ok" in written && new TextDecoder().decode(written.ok)).toBe(blob.address);
    const read = await answerGuestBlob(open(), "guest:actor", load(blob.address));
    expect("ok" in read && Array.from(read.ok)).toEqual(Array.from(bytes));
  }
});

test("an oversized write and an absent blob are refused with a fault", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  for (const effect of [write(new Uint8Array(GUEST_BLOB_MAXIMUM_BYTES + 1)), load("0".repeat(64))]) {
    const answer = await answerGuestBlob(store, "guest:actor", effect, async () => undefined);
    expect("fault" in answer && answer.fault.length > 0).toBe(true);
  }
});

test("a load of a blob this device lacks answers what a shared source holds", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const bytes = noise(7, 1024), hash = Buffer.from(blake3(bytes)).toString("hex");
  const answer = await answerGuestBlob(store, "guest:actor", load(hash), async (wanted) => (wanted === hash ? bytes : undefined));
  expect("ok" in answer && Array.from(answer.ok)).toEqual(Array.from(bytes));
});

test("a guest load refuses an oversized or unauthenticated result from a missing source", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const oversized = noise(10, GUEST_BLOB_MAXIMUM_BYTES + 1);
  const hash = Buffer.from(blake3(oversized)).toString("hex");
  expect("fault" in await answerGuestBlob(store, "guest:actor", load(hash), async () => oversized)).toBe(true);
  const small = noise(12, 12);
  expect("fault" in await answerGuestBlob(store, "guest:actor", load(hash), async () => small)).toBe(true);
});
