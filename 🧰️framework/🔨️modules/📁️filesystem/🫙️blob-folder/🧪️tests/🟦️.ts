/** 🧪️ The layout fixture against `@noble/hashes`, and, when `SEMIO_BLOB_FOLDER_OUTPUT` names the folder the Rust fixture
 * test wrote, the files on disk. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";

import { blobRelativePath } from "../🧬️schema/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const address = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");

test("fixture addresses and paths", () => {
  for (const blob of fixture.blobs) {
    expect(address(noise(blob.seed, blob.length))).toBe(blob.address);
    expect(blobRelativePath(blob.address)).toBe(blob.path);
  }
  expect(() => blobRelativePath("A".repeat(64))).toThrow();
});

const written = process.env.SEMIO_BLOB_FOLDER_OUTPUT;
test.skipIf(!written)("the files the native store wrote are the raw blobs at their addresses", () => {
  const found = readdirSync(written!, { recursive: true, withFileTypes: true }).filter(entry => entry.isFile()).map(entry => join(entry.parentPath, entry.name));
  expect(found.map(path => relative(written!, path).replaceAll("\\", "/")).sort()).toEqual(fixture.blobs.map(blob => blob.path).sort());
  for (const blob of fixture.blobs) expect(address(readFileSync(join(written!, blob.path)))).toBe(blob.address);
});

const tree: Record<string, { seed?: number; length?: number; children?: string[] }> = fixture.tree;
const addresses: Record<string, string> = fixture.addresses;
const bytesOf = (name: string): Uint8Array => {
  const node = tree[name]!;
  if (!node.children) return noise(node.seed!, node.length!);
  return Uint8Array.from([78, ...node.children.flatMap(child => [child.startsWith("!") || tree[child]?.children ? 1 : 0, ...blake3(bytesOf(child.replace("!", "")))])]);
};

/** 🌳️ An independent walk of one case: the first refusal, or nothing when every reachable blob is good somewhere. */
function walk(spec: (typeof fixture.walks)[number]): { outcome: string; blob?: string } {
  const names = new Map(Object.keys(tree).map(name => [address(bytesOf(name)), name]));
  const read = (folder: string, names_: readonly string[], name: string) => {
    if (!names_.includes(name)) return undefined;
    return (spec.damaged as string[]).includes(`${folder}:${name}`) ? Uint8Array.of(0) : bytesOf(name);
  };
  const pending = [{ hex: addresses[spec.root]!, node: true }];
  while (pending.length > 0) {
    const { hex, node } = pending.pop()!, name = names.get(hex)!;
    const copies = [read("held", spec.held, name), read("staged", spec.staged, name)].filter(copy => copy !== undefined);
    if (copies.length === 0) return { outcome: "missing", blob: name };
    const good = copies.find(copy => address(copy) === hex);
    if (!good) return { outcome: "corrupt", blob: name };
    if (!node) continue;
    if (good[0] !== 78 || (good.length - 1) % 33 !== 0) return { outcome: "malformed", blob: name };
    for (let at = 1; at < good.length; at += 33) pending.push({ hex: Buffer.from(good.subarray(at + 1, at + 33)).toString("hex"), node: good[at] === 1 });
  }
  return { outcome: "secured" };
}

test("fixture tree addresses and walk outcomes", () => {
  for (const name of Object.keys(tree)) expect(address(bytesOf(name))).toBe(addresses[name]!);
  for (const spec of fixture.walks) expect({ name: spec.name, ...walk(spec) }).toEqual({ name: spec.name, outcome: spec.outcome, ...(spec.blob ? { blob: spec.blob } : {}) });
});
