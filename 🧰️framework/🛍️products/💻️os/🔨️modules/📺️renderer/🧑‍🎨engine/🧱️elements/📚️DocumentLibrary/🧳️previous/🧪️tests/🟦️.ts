/** 🧳️ An example switch at the level of the stored entries: the entry keeps the example it was born from, work stays, an untouched example goes. */
import { describe, expect, it } from "vitest";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { settlePreviousDocumentV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;

describe("the document an example takes the place of", () => {
  for (const row of law.cases) {
    it(row.name, async () => {
      let next = 0;
      const store = await createBrowserStoreV1(memoryRecordStoreV1(), {});
      const library = browserLibraryV1(store, { hold: async () => {}, release: async () => {}, acknowledge: async () => ({released:0,retained:0}) } as never, () => `id-${next++}`, locks);
      const id = await library.create(row.born, law.schema, row.origin ?? undefined);
      await withActiveBrowserCustodyV1(store, locks, id, (scope) => store.write(id, new TextEncoder().encode("born"), null, { schema: law.schema, references: [], custody: scope.custody }));
      if (row.renamed) await library.rename(id, row.renamed);
      for (let write = 0; write < row.writes; write++) await withActiveBrowserCustodyV1(store, locks, id, async (scope) => store.write(id, new TextEncoder().encode(`write ${write}`), (await store.read(id))!.revision, { references: [], custody: scope.custody }));
      const entry = (await library.list()).find((held) => held.id === id);
      expect(entry?.origin ?? null).toBe(row.renamed ? null : row.origin);
      const settled = await settlePreviousDocumentV1({ entry, revision: (await store.read(id))?.revision, edits: row.edits }, async (gone) => { await library.remove(gone); await library.purge(gone); });
      expect(settled.kept).toBe(row.kept);
      expect((await library.list()).some((held) => held.id === id)).toBe(row.kept);
    });
  }
});
