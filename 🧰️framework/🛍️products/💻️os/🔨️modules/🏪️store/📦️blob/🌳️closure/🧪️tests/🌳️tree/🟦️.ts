/** 🌳️ Test trees of the agreed byte file format, built with `@noble/hashes`: chunks of 65,536 bytes, one level of nodes of
 * raw 32-byte child addresses above them. */
import { blake3 } from "@noble/hashes/blake3.js";

export type TreeLink = Readonly<{ hash: string; level: number }>;
const CHUNK = 65_536;
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");

export const TREE = {
  links: (link: TreeLink, blob: Uint8Array): TreeLink[] =>
    link.level === 0 ? [] : Array.from({ length: blob.length / 32 }, (_, at) => ({ hash: hex(blob.subarray(at * 32, at * 32 + 32)), level: link.level - 1 })),
};

export function contentWorld() {
  const store = new Map<string, Uint8Array>(), reads: string[] = [];
  const read = async (link: TreeLink): Promise<Uint8Array | undefined> => (reads.push(link.hash), store.get(link.hash));
  return { store, reads, read };
}

export function treeFiles(count: number, size: number, store: Map<string, Uint8Array>): { root: TreeLink; bytes: Uint8Array }[] {
  return Array.from({ length: count }, (_, file) => {
    let state = file + 1;
    const bytes = Uint8Array.from({ length: size }, () => (state = (Math.imul(state, 1664525) + 1013904223) | 0) >>> 24);
    const addresses: Uint8Array[] = [];
    for (let offset = 0; offset < size; offset += CHUNK) {
      const chunk = bytes.subarray(offset, offset + CHUNK), address = blake3(chunk);
      store.set(hex(address), chunk);
      addresses.push(address);
    }
    if (addresses.length === 1) return { root: { hash: hex(addresses[0]!), level: 0 }, bytes };
    const node = Uint8Array.from(addresses.flatMap(address => [...address]));
    store.set(hex(blake3(node)), node);
    return { root: { hash: hex(blake3(node)), level: 1 }, bytes };
  });
}
