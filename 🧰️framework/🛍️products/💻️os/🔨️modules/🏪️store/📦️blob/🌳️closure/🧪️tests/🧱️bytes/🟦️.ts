/** 🧪️ The closure of byte files: trees built with `@noble/hashes` against the walk over the shared byte tree format. */
import { expect, test } from "bun:test";

import { byteLink } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { walkContentClosure } from "../../🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../🧱️bytes/🟦️.ts";
import { contentWorld, treeFiles } from "../🌳️tree/🟦️.ts";

const read = (store: Map<string, Uint8Array>) => async (link: { hash: string }) => store.get(link.hash);

test("60 MB in 30 byte files: the walk yields every file's bytes in order", async () => {
  const { store } = contentWorld(), files = treeFiles(30, 2 * 1024 * 1024, store);
  for (const file of files) {
    const chunks: Uint8Array[] = [];
    const root = byteLink({ root: file.root.hash, byteSize: file.bytes.length })!;
    await walkContentClosure([root], BYTE_CONTENT_TREE, read(store), { onBlob: async (link, bytes) => void (link.kind === "chunk" && chunks.push(bytes)) });
    expect(Buffer.concat(chunks).equals(Buffer.from(file.bytes))).toBe(true);
  }
});

test("a reference that states another size than the tree holds is refused", async () => {
  const { store } = contentWorld(), [file] = treeFiles(1, 200_000, store);
  const lying = byteLink({ root: file!.root.hash, byteSize: 400_000 })!;
  await expect(walkContentClosure([lying], BYTE_CONTENT_TREE, read(store))).rejects.toMatchObject({ code: "content.corrupt" });
});
