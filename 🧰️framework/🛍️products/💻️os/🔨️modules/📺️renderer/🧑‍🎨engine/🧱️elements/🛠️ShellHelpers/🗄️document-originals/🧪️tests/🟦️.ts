/** 🧪️ Originals kept in the browser store and read back through the canvas original port and the guest's read frames.
 * `@noble/hashes` is the address oracle, the store runs over the in-repo IndexedDB double. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { createOriginalReadHost } from "../../../🔌️PluginRuntime/🛰️runtime-singletons/local-original-effect.ts";
import { browserDocumentOriginals, DOCUMENT_ORIGINAL_GRACE_MS, DOCUMENT_ORIGINAL_MISSING, type DocumentOriginalOwners, type DocumentOriginals } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

const bytesOf = (length: number, seed: number) => Uint8Array.from({ length }, (_, at) => (seed * 31 + at * 7 + (at >> 8) + (at >> 16) * 13) & 255);
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const nobody: DocumentOriginalOwners = { saved: async () => [], open: async () => [], claim: () => undefined };
const at = (double: IndexedDbDouble, owners = nobody, now: () => number = () => 0): DocumentOriginals => browserDocumentOriginals(() => browserBlobStore({ factory: double.factory, now }), owners, now);
const world = () => {
  const double = new IndexedDbDouble();
  return { double, originals: at(double) };
};
const control = (signal = new AbortController().signal, progress: (done: number) => void = () => undefined) => ({ signal, progress });

for (const row of fixture.originals) {
  test(`${row.name} is kept under its BLAKE3 address and read back in pages by a new page`, async () => {
    const { double, originals } = world();
    const bytes = bytesOf(row.length, row.seed);
    const done: number[] = [];
    const address = await originals.keeperFor(undefined).keep(new Blob([bytes]), "image/jpeg", control(undefined, (value) => done.push(value)));
    assert.equal(address, hex(blake3(bytes)));
    assert.equal(done.at(-1), row.length);
    const later = at(double);
    const request = await later.portFor(undefined).open({ linkId: "link", hash: `blake3:${address}` }, new AbortController().signal);
    assert.equal(request.length, row.length);
    for (const [offset, length] of row.pages) assert.deepEqual(await request.read(offset!, length!, new AbortController().signal), bytes.slice(offset!, offset! + length!));
  }, 300_000);
}

test("an original this browser does not hold is refused as missing", async () => {
  const { originals } = world();
  await assert.rejects(originals.portFor(undefined).open({ linkId: "link", hash: `blake3:${"0".repeat(64)}` }, new AbortController().signal), { message: DOCUMENT_ORIGINAL_MISSING });
}, 300_000);

test("a cancelled or refused write keeps no original", async () => {
  const bytes = bytesOf(9 * 1024 * 1024, 11);
  const selector = { linkId: "link", hash: `blake3:${hex(blake3(bytes))}` };
  const cancelled = world();
  const abort = new AbortController();
  await assert.rejects(cancelled.originals.keeperFor(undefined).keep(new Blob([bytes]), "image/png", control(abort.signal, () => abort.abort())));
  await assert.rejects(cancelled.originals.portFor(undefined).open(selector, new AbortController().signal), { message: DOCUMENT_ORIGINAL_MISSING });
  const full = world();
  full.double.quota = 1024 * 1024;
  await assert.rejects(full.originals.keeperFor(undefined).keep(new Blob([bytes]), "image/png", control()));
  await assert.rejects(full.originals.portFor(undefined).open(selector, new AbortController().signal), { message: DOCUMENT_ORIGINAL_MISSING });
}, 300_000);

test("a guest reads a kept original in the frames a hub answers with", async () => {
  const { originals } = world();
  const bytes = bytesOf(40_000, 13);
  const address = await originals.keeperFor(undefined).keep(new Blob([bytes]), "image/png", control());
  const read = createOriginalReadHost(() => originals.portFor(undefined));
  const opened = await read({ tag: "document-original-open", val: { req: 1n, link: "link", expectedHash: blake3(bytes) } });
  const view = new DataView(opened.buffer);
  assert.deepEqual([opened[0], opened.length, view.getBigUint64(9, true), hex(opened.subarray(17))], [1, 49, 40_000n, address]);
  const owner = view.getBigUint64(1, true);
  const page = await read({ tag: "document-original-read", val: { req: 2n, owner, offset: 16_384n, length: 16_384 } });
  assert.deepEqual([page[0], new DataView(page.buffer).getUint16(17, true)], [2, 16_384]);
  assert.deepEqual(page.subarray(19), bytes.slice(16_384, 32_768));
  assert.equal((await read({ tag: "document-original-close", val: { req: 3n, owner } }))[0], 4);
  assert.equal((await read({ tag: "document-original-read", val: { req: 4n, owner, offset: 0, length: 1 } }))[0], 5);
  assert.deepEqual([...(await read({ tag: "document-original-open", val: { req: 5n, link: "link", expectedHash: new Uint8Array(32) } }))], [3, 1]);
}, 300_000);


const openable = async (originals: DocumentOriginals, address: string, side?: number) => {
  const request = await originals.portFor(undefined).open({ linkId: "link", hash: `blake3:${address}`, ...(side === undefined ? {} : { side }) }, new AbortController().signal).catch(() => undefined);
  return request?.length;
};

test("a canvas reads the working preview up to its side and the original beyond it", async () => {
  const { originals } = world();
  const bytes = bytesOf(200_000, 17), preview = bytesOf(5_000, 19);
  const address = await originals.keeperFor("a").keep(new Blob([bytes]), "image/jpeg", { ...control(), preview });
  assert.deepEqual([await openable(originals, address, 1024), await openable(originals, address, 4000), await openable(originals, address)], [5_000, 200_000, 200_000]);
});

test("an original is collected only after every document that named it is gone for the grace period", async () => {
  const double = new IndexedDbDouble();
  let saved = ["a", "b"], open: string[] = [], clock = 1;
  const originals = at(double, { saved: async () => saved, open: async () => open, claim: () => undefined }, () => clock);
  const address = await originals.keeperFor("a").keep(new Blob([bytesOf(100_000, 23)]), "image/png", { ...control(), preview: bytesOf(900, 29) });
  const unnamed = await originals.keeperFor(undefined).keep(new Blob([bytesOf(70_000, 31)]), "image/png", control());
  await originals.portFor("b").open({ linkId: "link", hash: `blake3:${address}` }, new AbortController().signal);
  const later = async () => {
    await originals.collect();
    clock += DOCUMENT_ORIGINAL_GRACE_MS + 1;
    await originals.collect();
    return [await openable(originals, address), await openable(originals, unnamed)];
  };
  saved = ["b"];
  assert.deepEqual(await later(), [100_000, 70_000]);
  saved = [];
  open = ["a"];
  assert.deepEqual(await later(), [100_000, 70_000]);
  open = [];
  await originals.collect();
  clock += DOCUMENT_ORIGINAL_GRACE_MS - 1;
  await originals.collect();
  assert.equal(await openable(originals, address), 100_000);
  clock += 2;
  await originals.collect();
  assert.deepEqual([await openable(originals, address), await openable(originals, address, 1024), await openable(originals, unnamed)], [undefined, undefined, 70_000]);
}, 300_000);
