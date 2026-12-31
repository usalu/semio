/** 🧪️ A guest's blob round trip through the browser host, over the blob folder fixture the native store reads, with
 * `@noble/hashes` as the address oracle and an in-repo IndexedDB double. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import fixture from "../../../../../../../../../🔨️modules/📁️filesystem/🫙️blob-folder/🧪️tests/🧫️fixtures/🔣️.json";
import cancellationFixture from "../../../../../../🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/retained.json";
import wireBytes from "./wire-bytes.json";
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

test("malformed wire bytes are refused before storage", async () => {
  let pins = 0;
  const store = { pin: async () => { pins++; }, get: async () => undefined };
  for (const bytes of [...wireBytes.invalid, [NaN], new Array(1), new Array(GUEST_BLOB_MAXIMUM_BYTES + 1)]) {
    const effect: GuestBlobEffect = { tag: "blob-write", val: { req: 1n, params: { bytes } } };
    expect("fault" in await answerGuestBlob(store, "guest:actor", effect)).toBe(true);
  }
  expect(pins).toBe(0);
});

test("valid wire bytes retain their independently hashed address", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const effect: GuestBlobEffect = { tag: "blob-write", val: { req: 1n, params: { bytes: wireBytes.valid } } };
  const result = await answerGuestBlob(store, "guest:actor", effect);
  expect("ok" in result && new TextDecoder().decode(result.ok)).toBe(Buffer.from(blake3(Uint8Array.from(wireBytes.valid))).toString("hex"));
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

test("a withdrawn queued blob leaves the other instance's request readable", async () => {
  const { instance, otherInstance, payloadBytes } = cancellationFixture.cancelExact;
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const queued = new Uint8Array(payloadBytes).fill(7);
  const surviving = Uint8Array.of(otherInstance);
  const address = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");
  await answerGuestBlob(store, `guest:${otherInstance}`, write(surviving));

  const cancellation = new AbortController();
  const dispatch = Promise.resolve().then(() => {
    if (!cancellation.signal.aborted) return answerGuestBlob(store, `guest:${instance}`, write(queued));
  });
  cancellation.abort();
  expect(await dispatch).toBeUndefined();

  const other = await answerGuestBlob(store, `guest:${otherInstance}`, load(address(surviving)));
  expect("ok" in other && Array.from(other.ok)).toEqual(Array.from(surviving));
  const missing = await answerGuestBlob(store, `guest:${instance}`, load(address(queued)), async () => undefined);
  expect("fault" in missing).toBe(true);
});
