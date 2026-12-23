/** Writes the blob folder fixture with `@noble/hashes` alone: `bun blob-folder-fixture.ts`. */
import { writeFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const blobs = [[0, 0], [1, 1], [2, 5], [3, 8448], [4, 65536], [5, 200000]].map(([seed, length]) => {
  const address = Buffer.from(blake3(noise(seed!, length!))).toString("hex");
  return { seed, length, address, path: `.semio/blobs/${address.slice(0, 2)}/${address.slice(2)}` };
});
type Node = { seed?: number; length?: number; children?: string[] };
const tree: Record<string, Node> = {
  a: { seed: 7, length: 64 },
  b: { seed: 8, length: 65536 },
  c: { seed: 9, length: 1 },
  junk: { seed: 10, length: 40 },
  inner: { children: ["a", "b"] },
  root: { children: ["inner", "c"] },
  broken: { children: ["a", "!junk"] },
};
const bytesOf = (name: string): Uint8Array => {
  const node = tree[name]!;
  if (!node.children) return noise(node.seed!, node.length!);
  return Uint8Array.from([78, ...node.children.flatMap(child => {
    const isNode = child.startsWith("!") || !!tree[child]!.children, target = child.replace("!", "");
    return [isNode ? 1 : 0, ...blake3(bytesOf(target))];
  })]);
};
const all = ["a", "b", "c", "inner", "root"];
const walks = [
  { name: "a whole tree is copied from the staging folder", root: "root", staged: all, held: [], damaged: [], outcome: "secured" },
  { name: "what the folder already holds needs no source", root: "root", staged: ["b", "c", "root"], held: ["a", "inner"], damaged: [], outcome: "secured" },
  { name: "a damaged copy in the folder is replaced from staging", root: "root", staged: all, held: ["b"], damaged: ["held:b"], outcome: "secured" },
  { name: "a missing tile refuses the log", root: "root", staged: ["a", "c", "inner", "root"], held: [], damaged: [], outcome: "missing", blob: "b" },
  { name: "a missing root refuses the log", root: "root", staged: ["a", "b", "c", "inner"], held: [], damaged: [], outcome: "missing", blob: "root" },
  { name: "bytes under the wrong address refuse the log", root: "root", staged: all, held: [], damaged: ["staged:a"], outcome: "corrupt", blob: "a" },
  { name: "a blob that is not a node where one is named refuses the log", root: "broken", staged: ["a", "junk", "broken"], held: [], damaged: [], outcome: "malformed", blob: "junk" },
];
const addresses = Object.fromEntries(Object.keys(tree).map(name => [name, Buffer.from(blake3(bytesOf(name))).toString("hex")]));
writeFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url), `${JSON.stringify({ schema: "semio.filesystem.blob-folder-fixture/v1", noise: "state = seed; per byte state = (state * 1664525 + 1013904223) mod 2^32, byte = state >> 24", blobs, nodeFormat: "'N', then per child one byte (1 node, 0 leaf) and its 32-byte address; a child written !name is named as a node", tree, addresses, walks }, null, 1)}\n`);
