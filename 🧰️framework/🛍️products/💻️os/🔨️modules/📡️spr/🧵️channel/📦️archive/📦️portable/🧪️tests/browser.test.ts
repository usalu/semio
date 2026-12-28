import { expect, test } from "bun:test";
import { contentWorld, treeFiles, TREE } from "../../../../../🏪️store/📦️blob/🌳️closure/🧪️tests/🌳️tree/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../🌐️browser/🟦️.ts";

const signal = () => new AbortController().signal;
test("browser AP1 bytes match the independently assembled schema and restore its authorized closure", async () => {
  const canonical = Uint8Array.of(1, 0, 0, 0), { store, read } = contentWorld();
  const [file] = treeFiles(1, 1000, store), roots = [file!.root];
  const progress: number[] = [];
  const blob = await stagePortableArchiveBlobV1(canonical, roots, TREE, read, { signal: signal(), progress: bytes => progress.push(bytes) });
  const prefix = Buffer.alloc(16), content = store.get(file!.root.hash)!;
  prefix.write("SEMIOAP1"); prefix.writeBigUInt64BE(BigInt(canonical.length), 8);
  const length = Buffer.alloc(4); length.writeUInt32BE(content.length);
  expect(Buffer.from(await blob.arrayBuffer())).toEqual(Buffer.concat([prefix, Buffer.from(canonical), length, Buffer.from(content)]));
  const opened = await openPortableArchiveBlobV1(blob, { signal: signal() });
  expect(opened.archive).toEqual(canonical);
  const received = new Map<string, Uint8Array>();
  await opened.restore(roots, TREE, { put: async (hash, bytes) => { received.set(hash, bytes); }, get: async hash => received.get(hash) }, signal());
  expect(received.get(file!.root.hash)).toEqual(content);
  expect(progress.at(-1)).toBe(content.length);
});
test("a cancelled open or export never completes", async () => {
  const cancelled = new AbortController(); cancelled.abort();
  await expect(openPortableArchiveBlobV1(new Blob([]), { signal: cancelled.signal })).rejects.toBeDefined();
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), [], TREE, async () => undefined, { signal: cancelled.signal })).rejects.toBeDefined();
});
test("failed or cancelled closure staging never returns a Blob", async () => {
  const { store, read } = contentWorld(), [file] = treeFiles(1, 1000, store), roots = [file!.root];
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), roots, TREE, async () => undefined, { signal: signal() })).rejects.toBeDefined();
  const controller = new AbortController();
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), roots, TREE, read, { signal: controller.signal, progress: () => controller.abort() })).rejects.toBeDefined();
});
