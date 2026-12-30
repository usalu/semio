import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { browserBlobStore } from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { withTemporaryBrowserImagesV1 } from "../🫧️images/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { documentFileV1, browserLibraryV1, BROWSER_DOCUMENT_FILE_V1 } from "../📚️library/🟦️.ts";
import row from "./temporary-no-storage.json" with { type: "json" };
test("an image-free recovery file does not require available browser storage", async () => {
  const blobs = browserBlobStore({ factory: undefined });
  const file = await withTemporaryBrowserImagesV1(blobs, [], new AbortController().signal, hashes => documentFileV1({ name: row.name, schema: row.schema }, Uint8Array.from(row.archive), hashes.map(() => { throw new Error("unexpected image"); })));
  const magic = new TextEncoder().encode(BROWSER_DOCUMENT_FILE_V1.magic);
  expect([...file.slice(0, magic.length)]).toEqual([...magic]);
  const end = file.indexOf(10, magic.length), size = Number(new TextDecoder().decode(file.slice(magic.length, end)));
  const header = JSON.parse(new TextDecoder().decode(file.slice(end + 1, end + 1 + size)));
  using db = new Database(":memory:");
  const expected = db.query("select ? as name, ? as schema, ? as images").get(row.name, row.schema, row.images) as { name: string; schema: string; images: number };
  expect([header.name, header.schema, header.blobs.length]).toEqual([expected.name, expected.schema, expected.images]);
  expect([...file.slice(end + 1 + size)]).toEqual(row.archive);
});
test("an already cancelled image-free recovery does not deliver a file", async () => {
  const signal = AbortSignal.abort(new Error("cancelled")); let delivered = false;
  await expect(withTemporaryBrowserImagesV1(browserBlobStore({ factory: undefined }), [], signal, async () => { delivered = true; })).rejects.toThrow("cancelled");
  expect(delivered).toBe(false);
});

test("the unstored shell binds the recovery file to the active app schema", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx", "utf8");
  const start = source.indexOf("async function presentFile(locale: string)");
  const finish = source.indexOf("const { store, library, references } = await browserSession()", start);
  expect(start).toBeGreaterThan(-1);
  const unstored = source.slice(start, finish);
  expect(unstored.includes("shown.app.io.artifactSchema") && unstored.includes("documentFileV1({ name, schema }, archive, parts)")).toBe(true);
});

test("the recovery file retains its schema and bytes when reopened into storage", async () => {
  const file = await withTemporaryBrowserImagesV1(browserBlobStore({ factory: undefined }), [], undefined, () => documentFileV1({ name: row.name, schema: row.schema }, Uint8Array.from(row.archive), []));
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
  const library = browserLibraryV1(store, blobs, () => "recovered", locks);
  const id = await library.open(file);
  expect((await library.list()).find(entry => entry.id === id)?.schema).toBe(row.schema);
  expect([...(await store.read(id))!.bytes]).toEqual(row.archive);
  store.close();
});
