/** 📥️ An import at the level of the stored entries: its own library id and a free name even where the archive carries the open document's internal id, and nothing left behind where it cannot be stored. */
import { describe, expect, it } from "vitest";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { importedDocumentNameV1, keepShownProgramV1, storeImportedDocumentV1, type ImportedDocumentPortsV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;

const bytes = (content: string) => new TextEncoder().encode(JSON.stringify({ documentId: law.documentId, content }));

async function shell() {
  let next = 0;
  const store = await createBrowserStoreV1(memoryRecordStoreV1(), {});
  const library = browserLibraryV1(store, { hold: async () => {}, release: async () => {}, acknowledge: async () => ({released:0,retained:0}) } as never, () => `id-${next++}`, locks);
  const open = await library.create(law.open.name, law.schema);
  await withActiveBrowserCustodyV1(store, locks, open, (scope) => store.write(open, bytes(law.open.content), null, { schema: law.schema, references: [], custody: scope.custody }));
  let published = 0;
  const ports = (over: Partial<ImportedDocumentPortsV1> = {}): ImportedDocumentPortsV1 => ({
    list: () => library.list(),
    create: (name) => library.create(name, law.schema),
    archive: async () => bytes(law.imported.content),
    references: async () => [],
    write: (key, archive, references) => withActiveBrowserCustodyV1(store, locks, key, (scope) => store.write(key, archive, null, { schema: law.schema, references, custody: scope.custody })),
    publish: async () => ((published += 1), true),
    discard: async (key) => { await library.remove(key); await library.purge(key); },
    ...over,
  });
  const entries = async () => Promise.all((await library.list()).filter((entry) => !entry.deleted).map(async (entry) => [entry.name, new TextDecoder().decode((await store.read(entry.id))!.bytes)]));
  return { ports, entries, published: () => published };
}

const held = (name: string, content: string) => [name, new TextDecoder().decode(bytes(content))];

describe("an imported document", () => {
  it("is an entry of its own with a free name and leaves the one with the same internal id as it was", async () => {
    const { ports, entries } = await shell();
    await storeImportedDocumentV1(ports(), importedDocumentNameV1(law.imported.file));
    expect((await entries()).sort()).toEqual([held(law.open.name, law.open.content), held(law.imported.name, law.imported.content)].sort());
  });

  for (const [failure, over] of [["cannot be written", { write: async () => ({ ok: false as const, reason: "quota" }) }], ["cannot be shown", { publish: async () => false }]] as const) {
    it(`that ${failure} leaves the entries as they were`, async () => {
      const { ports, entries, published } = await shell();
      await expect(storeImportedDocumentV1(ports(over), "Own drawing")).rejects.toThrow();
      expect(await entries()).toEqual([held(law.open.name, law.open.content)]);
      expect(published()).toBe(0);
    });
  }

  it("keeps the dots inside its file name", () => {
    for (const [file, name] of law.names) expect(importedDocumentNameV1(file!)).toBe(name);
  });
});

describe("a program that comes to be kept and shown", () => {
  const run = async (library: boolean, held: boolean) => {
    const done: string[] = [];
    await keepShownProgramV1({ library, held: () => held, keepInLibrary: async (publish) => { done.push("library"); await publish(); }, keepInFolder: async () => { done.push("folder"); return true; }, publish: async () => { done.push("shown"); return true; }, unattached: () => {} });
    return done;
  };

  it("never goes to the folder store where the page has the library", async () => {
    expect(await run(true, false)).toEqual(["library", "shown"]);
    expect(await run(true, true)).toEqual(["shown"]);
    expect(await run(false, false)).toEqual(["folder"]);
  });

  it("keeps a new document without a name, not with a number", async () => {
    const { ports, entries } = await shell();
    await storeImportedDocumentV1(ports({ archive: async () => bytes("born") }), "");
    await storeImportedDocumentV1(ports({ archive: async () => bytes("born again") }), "");
    expect((await entries()).filter(([name]) => name === "")).toHaveLength(2);
  });
});

describe("a program shown but not attached", () => {
  it("stays shown, says so and can be tried again", async () => {
    let attempts = 0, retry = () => {};
    const shown = await keepShownProgramV1({ library: true, held: () => false, keepInFolder: async () => true, publish: async () => true, unattached: (_, again) => { retry = again; },
      keepInLibrary: async (publish) => { attempts += 1; await publish(); if (attempts === 1) throw new Error("attach"); } });
    expect(shown).toBe(true);
    retry();
    await Promise.resolve();
    expect(attempts).toBe(2);
  });
});
