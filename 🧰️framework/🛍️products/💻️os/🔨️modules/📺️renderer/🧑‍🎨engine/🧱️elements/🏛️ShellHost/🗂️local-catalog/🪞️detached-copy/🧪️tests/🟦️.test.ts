/** 🪞️ A detached copy is saved from its own archive; only a live holder of the same identity makes a document detached. */
import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { documentHeldByAnotherInstanceV1, readDetachedDocumentArchiveV1 } from "../🟦️.ts";

const plugin = {}, other = {};
const entry = (owner: unknown, instanceId: number, documentId: string) => ({ plugin: owner, documentId, session: { instanceId } });
const pack = (byte: number): DocumentArchivePack => ({ parent_pack: new Uint8Array([byte]), parent_spr: new Uint8Array([byte, byte]), members: [] });

test("an imported copy of an open document is held by the original instance", () => {
  expect(documentHeldByAnotherInstanceV1([entry(plugin, 3, "x")], plugin, 4, "x")).toBe(true);
  expect(documentHeldByAnotherInstanceV1([entry(other, 4, "x")], plugin, 4, "x")).toBe(true);
});

test("the instance itself, another document and no session hold nothing", () => {
  expect(documentHeldByAnotherInstanceV1([entry(plugin, 4, "x")], plugin, 4, "x")).toBe(false);
  expect(documentHeldByAnotherInstanceV1([entry(plugin, 3, "y")], plugin, 4, "x")).toBe(false);
  expect(documentHeldByAnotherInstanceV1([], plugin, 4, "x")).toBe(false);
});

test("the detached archive is the instance's own encoded archive", async () => {
  const bytes = await readDetachedDocumentArchiveV1({ readAppDocumentArchive: async () => pack(7), readAppDocumentIdentity: async (id) => ({ app_instance_id: id, parent_document_id: "x" }) }, 4, "x", new AbortController().signal, () => true);
  expect(bytes).toEqual(encodeDocumentArchiveBytes(pack(7)));
});

test("an identity that changes during the read yields no archive", async () => {
  let reads = 0;
  const bytes = await readDetachedDocumentArchiveV1({ readAppDocumentArchive: async () => pack(7), readAppDocumentIdentity: async (id) => ({ app_instance_id: id, parent_document_id: ++reads === 1 ? "x" : "y" }) }, 4, "x", new AbortController().signal, () => true);
  expect(bytes).toBeNull();
});

test("a plugin without readers is refused by name", async () => {
  await expect(readDetachedDocumentArchiveV1({}, 4, "x", new AbortController().signal, () => true)).rejects.toThrow("document-backbone.archive-reader-unavailable");
});
