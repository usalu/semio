/** 🧪️ The portable document archive: its bytes against an independent encoding of the schema's layout, and the round trip
 * of 60 MB of content in 30 files. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { CONTENT_FAULT_TEXTS, ContentClosureFault } from "../../../../../🏪️store/📦️blob/🌳️closure/🟦️.ts";
import { contentWorld, treeFiles, TREE, type TreeLink } from "../../../../../🏪️store/📦️blob/🌳️closure/🧪️tests/🌳️tree/🟦️.ts";
import type { PagedBlobSource } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { isPortableArchiveHeader, openPortableArchive, publishPortableArchive, stagePortableArchive } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const source = (bytes: Uint8Array): PagedBlobSource => ({ size: bytes.length, current: () => true, read: async (offset, length) => bytes.slice(offset, offset + length) });
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const document = Uint8Array.from({ length: 70_000 }, (_, at) => (at * 13) & 255);
const signal = () => new AbortController().signal;

async function staged(roots: readonly TreeLink[], read: (link: TreeLink) => Promise<Uint8Array | undefined>, progress: number[] = []): Promise<Buffer> {
  const chunks: Uint8Array[] = [];
  await stagePortableArchive(source(document), roots, TREE, read, signal(), async chunk => void chunks.push(chunk.slice()), written => progress.push(written.bytes));
  return Buffer.concat(chunks);
}

async function restored(file: Uint8Array, roots: readonly TreeLink[], into = new Map<string, Uint8Array>()) {
  const opened = await openPortableArchive(source(file), signal());
  const archive = await opened.restoreAuthorizedContent(roots, TREE, {
    put: async (hash, bytes) => void into.set(hash, bytes.slice()),
    get: async hash => into.get(hash),
  }, signal());
  return { archive, into };
}

const refusal = async (pending: Promise<unknown>) => pending.then(() => undefined, (error: unknown) => error as Error);

test("the bytes are magic, archive length, archive, then each blob once in walk order", async () => {
  const { store, read } = contentWorld(), files = treeFiles(2, 100_000, store);
  const head = Buffer.alloc(16);
  head.write(schema.magic);
  head.writeBigUInt64BE(BigInt(document.length), 8);
  const expected = [head, Buffer.from(document)];
  for (const file of files) {
    const node = store.get(file.root.hash)!;
    for (const blob of [node, ...TREE.links(file.root, node).map(child => store.get(child.hash)!)]) {
      const length = Buffer.alloc(4);
      length.writeUInt32BE(blob.length);
      expected.push(length, Buffer.from(blob));
    }
  }
  const file = await staged(files.map(entry => entry.root), read);
  expect(file.equals(Buffer.concat(expected))).toBe(true);
  expect(isPortableArchiveHeader(file)).toBe(true);
});

test("save, reopen and download keep 60 MB in 30 files", async () => {
  const { store, read } = contentWorld(), files = treeFiles(30, 2 * 1024 * 1024, store), roots = files.map(entry => entry.root), progress: number[] = [];
  const first = await staged(roots, read, progress);
  expect(first.length).toBeGreaterThan(60 * 1024 * 1024);
  expect(progress.at(-1)).toBe([...store.values()].reduce((sum, blob) => sum + blob.length, 0));
  const { archive, into } = await restored(first, roots);
  expect(Buffer.from(await archive.read(0, archive.size, signal())).equals(Buffer.from(document))).toBe(true);
  expect(archive.contentHashes.size).toBe(store.size);
  for (const [hash, bytes] of into) expect(hex(blake3(bytes))).toBe(hash);
  expect((await staged(roots, async link => into.get(link.hash))).equals(first)).toBe(true);
});

test("a blob missing at download is a readable refusal and nothing is published", async () => {
  const { store, read } = contentWorld(), files = treeFiles(2, 100_000, store), roots = files.map(entry => entry.root);
  store.delete(TREE.links(roots[1]!, store.get(roots[1]!.hash)!)[0]!.hash);
  const calls: string[] = [];
  const fault = await refusal(publishPortableArchive(source(document), roots, TREE, read, signal(), { write: async () => undefined, close: async () => void calls.push("close"), abort: async () => void calls.push("abort") }));
  expect(fault).toBeInstanceOf(ContentClosureFault);
  expect((fault as ContentClosureFault).text).toEqual(CONTENT_FAULT_TEXTS["content.missing"]);
  expect(calls).toEqual(["abort"]);
});

test("a changed, cut off or extended file is refused", async () => {
  const { store, read } = contentWorld(), files = treeFiles(2, 100_000, store), roots = files.map(entry => entry.root);
  const file = await staged(roots, read);
  const changed = Buffer.from(file);
  changed[changed.length - 1]! ^= 1;
  expect(await refusal(restored(changed, roots))).toMatchObject({ code: "content.corrupt" });
  expect((await refusal(restored(file.subarray(0, file.length - 1), roots)))?.message).toBe("Truncated portable archive");
  expect((await refusal(restored(Buffer.concat([file, Buffer.alloc(1)]), roots)))?.message).toBe("Unreferenced portable archive content");
  expect((await refusal(restored(file, roots.slice(0, 1))))?.message).toBe("Unreferenced portable archive content");
});
