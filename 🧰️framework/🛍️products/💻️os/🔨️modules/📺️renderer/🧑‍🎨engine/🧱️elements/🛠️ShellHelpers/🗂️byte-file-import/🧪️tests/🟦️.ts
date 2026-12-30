/** 🧪️ A model above the inline size is kept in the browser store and named by URL, survives a new page and is released when
 * cancelled; a smaller one stays a data URL. Over an in-repo IndexedDB double, with `@noble/hashes` as the address oracle. */
import assert from "node:assert/strict";
import { test } from "node:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { parseByteFileUrl } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { byteFileSources } from "../../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts";
import { readSelectedFilesBoundedV1 } from "../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { BYTE_FILE_ABOVE_ARG, appDeclaresByteFilesV1, byteFileAboveV1, createByteFileStagingV1, fileCatalogSchemaV1, retireSavedByteFilesV1, trackSubmittedByteFileV1 } from "../🟦️.ts";
import handoff from "./handoff.json" with { type: "json" };

const ABOVE = 193_512;
const SIZE = 40_000_000;

function model(size: number) {
  const bytes = new Uint8Array(size);
  for (let at = 0; at < size; at += 1) bytes[at] = (at + Math.floor(at / 65536) * 7) % 251;
  return bytes;
}

test("a command declares the size above which its file is kept beside the document", () => {
  const app = { commands: [{ id: "importAsset", args: [{ id: BYTE_FILE_ABOVE_ARG, schema: { max: ABOVE } }] }], modes: [{ commands: [{ id: "other" }] }] };
  assert.equal(byteFileAboveV1(app as never, "importAsset"), ABOVE);
  assert.equal(byteFileAboveV1(app as never, "other"), undefined);
});

test("a 40 MB model is kept, reported, and read back by a new page", { timeout: 300_000 }, async () => {
  const bytes = model(SIZE);
  const factory = new IndexedDbDouble().factory;
  const seen: number[] = [];
  const [small, large] = await readSelectedFilesBoundedV1([new File([bytes.subarray(0, ABOVE)], "small.glb", { type: "model/gltf-binary" }), new File([bytes], "large.glb")], "dataUrl", 128 * 1024 * 1024, {
    signal: new AbortController().signal,
    progress: (completed, total) => seen.push(completed / total),
    reference: { above: ABOVE, keep: createByteFileStagingV1(browserBlobStore({ factory })).keep },
  });
  assert.equal(small!.contents, `data:model/gltf-binary;base64,${Buffer.from(bytes.subarray(0, ABOVE)).toString("base64")}`);
  const layer: Buffer[] = [];
  for (let at = 0; at < SIZE; at += 65536) layer.push(Buffer.from(blake3(bytes.subarray(at, at + 65536))));
  assert.deepEqual(parseByteFileUrl(large!.contents), { root: Buffer.from(blake3(Buffer.concat(layer))).toString("hex"), byteSize: SIZE });
  assert.equal(seen.at(-1), 1);
  assert.ok(seen.every((value, at) => at === 0 || value >= seen[at - 1]!));
  const reopened = byteFileSources(() => ({ store: browserBlobStore({ factory }), missing: async () => undefined }));
  const loaded = new Uint8Array(await (await fetch(await reopened.load(large!.contents))).arrayBuffer());
  assert.ok(Buffer.from(loaded).equals(Buffer.from(bytes)));
});

test("a cancelled import leaves nothing pinned", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const controller = new AbortController();
  await assert.rejects(createByteFileStagingV1(store).keep(new Blob([model(12_000_000)]), { signal: controller.signal, progress: () => controller.abort() }), { name: "AbortError" });
  assert.deepEqual(await store.holders(), []);
});

test("releases undelivered and duplicate file holders without freeing a handed-off URL", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const control = { signal: new AbortController().signal, progress: () => undefined };
  const transaction = createByteFileStagingV1(store);
  const bytes = model(handoff.retainedBytes);
  const retained = await transaction.keep(new Blob([bytes]), control);
  assert.equal(await transaction.keep(new Blob([bytes]), control), retained);
  const withdrawn = await transaction.keep(new Blob([model(handoff.withdrawnBytes)]), control);
  assert.equal((await store.holders()).length, handoff.holdersBeforeDispatch);
  assert.equal(transaction.submit("unrelated"), undefined);
  const otherPick = createByteFileStagingV1(store);
  assert.throws(() => otherPick.submit(retained), /byte-file\.unowned-picker-reference/u);
  assert.throws(() => transaction.submit("semio-blob:malformed"), /byte-file\.unowned-picker-reference/u);
  const forgetRetained = transaction.submit(retained);
  assert.ok(forgetRetained);
  assert.equal(transaction.submit(retained), undefined);
  await transaction.release();
  assert.throws(() => transaction.submit(retained), /byte-file\.unowned-picker-reference/u);
  assert.equal((await store.holders()).length, handoff.holdersAfterCleanup);
  assert.equal((await store.get(parseByteFileUrl(retained)!.root))?.pinned, true);
  assert.equal((await store.get(parseByteFileUrl(withdrawn)!.root))?.pinned ?? false, false);
  await forgetRetained.release();
  assert.deepEqual(await store.holders(), []);
});

test("an acknowledged document retires its pick only when the persisted roster covers every chunk", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory, budget: 0 });
  const control = { signal: new AbortController().signal, progress: () => undefined };
  const transaction = createByteFileStagingV1(store);
  const bytes = model(handoff.durablySavedBytes);
  const url = await transaction.keep(new Blob([bytes]), control);
  const file = transaction.submit(url)!;
  await transaction.release();
  const owner = {}, replacement = {};
  trackSubmittedByteFileV1(owner, file);
  const hashes = [...file.hashes];
  assert.ok(hashes.length > 1);
  const expected = new Set<string>();
  const leaves: Buffer[] = [];
  for (let at = 0; at < bytes.length; at += 65536) {
    const leaf = Buffer.from(blake3(bytes.subarray(at, at + 65536)));
    leaves.push(leaf);
    expected.add(leaf.toString("hex"));
  }
  expected.add(Buffer.from(blake3(Buffer.concat(leaves))).toString("hex"));
  assert.deepEqual(new Set(hashes), expected);
  await retireSavedByteFilesV1(replacement, async () => hashes, () => true);
  await retireSavedByteFilesV1(owner, async () => hashes.slice(1), () => true);
  let live = true;
  await retireSavedByteFilesV1(owner, async () => { live = false; return hashes; }, () => live);
  assert.equal((await store.holders()).length, 1);
  assert.deepEqual(await store.hold("browser:doc", hashes), []);
  await Promise.all([
    retireSavedByteFilesV1(owner, async () => hashes, () => true),
    retireSavedByteFilesV1(owner, async () => hashes, () => true),
  ]);
  assert.deepEqual(await store.holders(), ["browser:doc"]);
  for (const hash of hashes) assert.ok((await store.get(hash))?.pinned);
});

test("a portable catalog declaration registers durable byte trees for its action", () => {
  const marker = { id: "fileCatalog", schema: { kind: "string", options: [{ value: "manifest" }] } };
  const assets = { id: "fileCatalogAssets", schema: { kind: "string" } };
  const app = { modes: [{ commands: [{ id: "importSnapshot", args: [marker, assets] }, { id: "unbound", args: [marker] }] }] } as never;
  assert.equal(fileCatalogSchemaV1(app, "importSnapshot"), "manifest");
  assert.equal(fileCatalogSchemaV1(app, "unbound"), undefined);
  assert.equal(appDeclaresByteFilesV1(app), true);
  assert.equal(byteFileAboveV1(app, "importSnapshot"), undefined);
});

test("a catalog hands off all its selected meshes and only the attached save can retire their trees", async () => {
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory, budget: 0 });
  const control = { signal: new AbortController().signal, progress: () => undefined };
  const transaction = createByteFileStagingV1(store);
  const a = await transaction.keep(new Blob([model(handoff.retainedBytes)]), control);
  const b = await transaction.keep(new Blob([model(handoff.withdrawnBytes)]), control);
  const unknown = "semio-blob:" + "a".repeat(64) + ":24b";
  assert.throws(() => transaction.submitMany([a, unknown, b]), /byte-file\.unowned-picker-reference/u);
  const files = transaction.submitMany([a, b, a]);
  assert.deepEqual(files.map(file => file.url), [a, b]);
  await transaction.release();
  const owner = {};
  for (const file of files) trackSubmittedByteFileV1(owner, file);
  const hashes = [...new Set(files.flatMap(file => [...file.hashes]))];
  await retireSavedByteFilesV1({}, async () => hashes, () => true);
  assert.equal((await store.holders()).length, 2);
  assert.deepEqual(await store.hold("browser:catalog", hashes), []);
  await retireSavedByteFilesV1(owner, async () => hashes, () => true);
  assert.deepEqual(await store.holders(), ["browser:catalog"]);
  for (const hash of hashes) assert.ok((await store.get(hash))?.pinned);
});
