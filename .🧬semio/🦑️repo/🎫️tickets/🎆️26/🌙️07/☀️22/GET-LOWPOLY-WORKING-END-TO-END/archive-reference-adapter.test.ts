import { expect, test } from "bun:test";
import { inspectArchiveByteReferencesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
const root = "979411e4ae460e02805c12d2780aa91820afcb3721fa3395620f3aa8c448dfa7";
const app = { id: "editor", commands: [{ id: "importFile", args: [{ id: "fileReferenceAbove" }] }] } as any;
const archive = { parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] };
const task = { signal: new AbortController().signal, progress: () => {} };
test("inspects the captured archive and retires its instance", async () => {
  const events: unknown[] = [];
  const handle = { createApp: async (id: string) => (events.push(["create", id]), 9), loadAppDocumentArchive: async (id: number, value: unknown) => { events.push(["load", id, value]); }, readDecodedState: async (id: number, query: unknown) => (events.push(["read", id, query]), { version: 1, references: [root + ":21b"] }), destroyApp: async (id: number) => { events.push(["destroy", id]); } } as any;
  expect(await inspectArchiveByteReferencesV1(handle, app, archive, task)).toEqual([{ root, byteSize: 21 }]);
  expect(events).toEqual([["create", "editor"], ["load", 9, archive], ["read", 9, { part: "archive-byte-references-v1" }], ["destroy", 9]]);
  handle.readDecodedState = async () => ({ version: 1, references: ["bad"] });
  await expect(inspectArchiveByteReferencesV1(handle, app, archive, task)).rejects.toThrow();
  expect(events.at(-1)).toEqual(["destroy", 9]);
});
