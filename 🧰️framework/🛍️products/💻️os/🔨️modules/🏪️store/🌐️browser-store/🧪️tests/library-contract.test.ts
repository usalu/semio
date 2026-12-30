import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { browserLibraryV1, documentFileV1, storedDocumentFileV1, type BrowserBlobsV1 } from "../📚️library/🟦️.ts";

const locks = {
  request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" }),
} as Pick<LockManager, "request">;
const blobs: BrowserBlobsV1 = {
  async get() { return undefined; },
  async pin() {},
  async hold() { return []; },
  async acknowledge() { return { released: 0, retained: 0 }; },
};

test("a portable Block file enters the current store and its thumbnail carries the saved revision and image bytes", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const library = browserLibraryV1(store, blobs, () => "restored", locks);
  const bytes = Uint8Array.of(9, 8, 7);
  const archive = await documentFileV1({ name: "Tetra", schema: "s.block.5d" }, bytes, []);
  const id = await library.open(archive);
  expect(await library.file(id)).toEqual(archive);
  const saved = await store.savedSnapshot(id);
  expect(saved?.bytes).toEqual(bytes);
  const thumbnail = Uint8Array.of(137, 80, 78, 71);
  expect(await store.setThumbnailForHead(id, saved!.head, thumbnail)).toBe(true);
  expect(await library.thumbnail(id)).toEqual({revision:saved!.head.revision,bytes:thumbnail});
});

test("emergency backup uses the declared read policy and retains available attachments", async () => {
  const bytes = Uint8Array.of(1, 2, 3);
  const image = { hash: "z", bytes: Uint8Array.of(137, 80, 78, 71), mediaType: "image/png", encoding: "identity" };
  const entry = { id: "stored", name: "Tetra", schema: "s.block.5d", createdAt: 0, changedAt: 0, deleted: false };
  const backup = await storedDocumentFileV1({
    async readBackup() { return { document: { bytes, revision: 1, savedAt: 0, recovered: false }, entry, references: [image.hash] }; },
  }, {
    async get(hash) { return hash === image.hash ? image : undefined; },
  }, entry.id, "Fallback");
  const expected = await documentFileV1(entry, bytes, [image]);
  expect(backup).toEqual({ name: entry.name, bytes: expected, complete: true });
});
