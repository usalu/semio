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
import { BYTE_FILE_ABOVE_ARG, byteFileAboveV1, keepByteFileV1 } from "../🟦️.ts";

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
    reference: { above: ABOVE, keep: (file, control) => keepByteFileV1(file, control, browserBlobStore({ factory })) },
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
  await assert.rejects(keepByteFileV1(new Blob([model(12_000_000)]), { signal: controller.signal, progress: () => controller.abort() }, store), { name: "AbortError" });
  assert.deepEqual(await store.holders(), []);
});
