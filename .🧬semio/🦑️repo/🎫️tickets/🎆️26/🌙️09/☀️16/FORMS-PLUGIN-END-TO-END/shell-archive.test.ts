import { expect, test } from "bun:test";
import { archiveDeclaresByteFilesV1, inspectPortableArchiveV1, inspectArchiveByteReferencesV1, PortableArchiveReadbackErrorV1 } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";

test("portable export reads back even without external byte files", async () => {
  const events: string[] = [];
  const handle = { createApp: async () => { events.push("create"); return 8; }, loadAppDocumentArchive: async () => { events.push("load"); }, destroyApp: async () => { events.push("destroy"); } };
  const app = { id: "forms", commands: [] }, archive = { members: [] }, control = { signal: new AbortController().signal };
  expect(archiveDeclaresByteFilesV1(app as never)).toBe(false);
  expect(await inspectArchiveByteReferencesV1(handle as never, app as never, archive as never, control)).toEqual([]);
  expect(await inspectPortableArchiveV1(handle as never, app as never, archive as never, control)).toEqual([]);
  expect(events).toEqual(["create", "load", "destroy"]);
});

test("readback refusal has a distinct error and always destroys the instance", async () => {
  let destroyed = false;
  const handle = { createApp: async () => 1, loadAppDocumentArchive: async () => { throw Error("bad archive"); }, destroyApp: async () => { destroyed = true; } };
  await expect(inspectPortableArchiveV1(handle as never, { id: "forms", commands: [] } as never, { members: [] } as never, { signal: new AbortController().signal })).rejects.toBeInstanceOf(PortableArchiveReadbackErrorV1);
  expect(destroyed).toBe(true);
});

