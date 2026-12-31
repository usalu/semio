import { expect, test } from "bun:test";
import { FolderArchivePersistenceV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { readOwnedDocumentArchiveV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts";

test("an archive read across a suspended folder lease cannot be posted", async () => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const sent: number[] = [];
  let reads = 0;
  const plugin = {
    readAppDocumentIdentity: async () => ({ app_instance_id: 7, parent_document_id: "doc" }),
    readAppDocumentArchive: async () => {
      const read = ++reads;
      if (read === 1) await gate;
      return { parent_pack: [read], parent_spr: [], members: [] };
    },
  };
  const sessions = new Map();
  const persistence = new FolderArchivePersistenceV1(async current => {
    const archive = await readOwnedDocumentArchiveV1(plugin, entry, "doc", sessions, current);
    if (archive && current() && sessions.get("doc") === entry) sent.push(archive.parent_pack[0]!);
  }, { now: () => 0, wait: async () => {} });
  const entry = { documentId: "doc", session: { pluginId: "plugin", instanceId: 7 }, persistence };
  sessions.set("doc", entry);
  const saving = persistence.published();
  for (let i = 0; i < 10 && reads === 0; i++) await Promise.resolve();
  expect(reads).toBe(1);
  persistence.suspend();
  await persistence.resume();
  release();
  await saving;
  expect(reads).toBe(2);
  expect(sent).toEqual([2]);
});

test("a replaced session cannot post its pending archive", async () => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  let reading = false, posts = 0;
  const plugin = {
    readAppDocumentIdentity: async () => ({ app_instance_id: 7, parent_document_id: "doc" }),
    readAppDocumentArchive: async () => { reading = true; await gate; return { parent_pack: [1], parent_spr: [], members: [] }; },
  };
  const sessions = new Map();
  const persistence = new FolderArchivePersistenceV1(async current => {
    const archive = await readOwnedDocumentArchiveV1(plugin, entry, "doc", sessions, current);
    if (archive && current() && sessions.get("doc") === entry) posts++;
  }, { now: () => 0, wait: async () => {} });
  const entry = { documentId: "doc", session: { pluginId: "plugin", instanceId: 7 }, persistence };
  sessions.set("doc", entry);
  const saving = persistence.published();
  for (let i = 0; i < 10 && !reading; i++) await Promise.resolve();
  expect(reading).toBe(true);
  sessions.set("doc", { ...entry });
  release();
  await saving;
  expect(posts).toBe(0);
});
