/** 🧪️ The content closure walk against its fixture, with `@noble/hashes` as the address oracle. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { CONTENT_FAULT_TEXTS, ContentClosureFault, walkContentClosure } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import { contentWorld, treeFiles, TREE } from "./🌳️tree/🟦️.ts";

type Walk = { name: string; roots: [string, number][]; order?: string[]; absent?: string; damaged?: string; refused?: string };
const blobs = fixture.blobs as Record<string, { text?: string; children?: string[] }>;
const bytesOf = (name: string): Uint8Array => {
  const { text, children } = blobs[name]!;
  if (text !== undefined) return new TextEncoder().encode(text);
  return Uint8Array.from(children!.flatMap(child => [...blake3(bytesOf(child))]));
};
const address = (name: string) => Buffer.from(blake3(bytesOf(name))).toString("hex");
const named = (hash: string) => Object.keys(blobs).find(name => address(name) === hash)!;

for (const walk of fixture.walks as unknown as Walk[])
  test(walk.name, async () => {
    const { store, read } = contentWorld();
    for (const name of Object.keys(blobs)) if (name !== walk.absent) store.set(address(name), walk.damaged === name ? new TextEncoder().encode("changed") : bytesOf(name));
    const order: string[] = [];
    const pending = walkContentClosure(walk.roots.map(([name, level]) => ({ hash: address(name), level })), TREE, read, { onBlob: async link => void order.push(named(link.hash)) });
    if (walk.refused) {
      const fault = await pending.then(() => undefined, (error: unknown) => error);
      expect(fault).toBeInstanceOf(ContentClosureFault);
      expect((fault as ContentClosureFault).code).toBe(walk.refused as ContentClosureFault["code"]);
    } else {
      expect([...(await pending)].map(named)).toEqual(walk.order!);
      expect(order).toEqual(walk.order!);
    }
  });

test("60 MB in 30 files: every chunk and node is reached, leaves unread when the tree says so", async () => {
  const { store, read, reads } = contentWorld(), files = treeFiles(30, 2 * 1024 * 1024, store);
  const bytes: number[] = [];
  const all = await walkContentClosure(files.map(file => file.root), TREE, read, { onProgress: progress => bytes.push(progress.bytes) });
  expect(all.size).toBe(store.size);
  expect(bytes.at(-1)).toBe([...store.values()].reduce((sum, blob) => sum + blob.length, 0));
  reads.length = 0;
  const listed = await walkContentClosure(files.map(file => file.root), { ...TREE, leaf: link => link.level === 0 }, read);
  expect(listed).toEqual(all);
  expect(reads.length).toBe(30);
});

test("a cancelled walk stops", async () => {
  const { store, read, reads } = contentWorld(), files = treeFiles(2, 200_000, store), control = new AbortController();
  const pending = walkContentClosure(files.map(file => file.root), TREE, read, { signal: control.signal, onProgress: progress => progress.blobs === 2 && control.abort() });
  await expect(pending).rejects.toMatchObject({ name: "AbortError" });
  expect(reads.length).toBe(2);
});

test("refusals carry English and German text", () => {
  expect(CONTENT_FAULT_TEXTS).toEqual(fixture.faults as typeof CONTENT_FAULT_TEXTS);
});
