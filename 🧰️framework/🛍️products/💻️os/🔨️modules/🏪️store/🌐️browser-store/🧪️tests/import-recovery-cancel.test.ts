import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { browserLibraryV1, documentFileV1 } from "../📚️library/🟦️.ts";
import cases from "./import-recovery-cancel.json" with { type: "json" };
for (const row of cases) test(`import custody cancellation: ${row.phase}`, async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const entered = Promise.withResolvers<void>(), resume = Promise.withResolvers<void>();
  const controller = new AbortController(), reason = new Error("import cancelled");
  let reserves = 0, reads = 0;
  const wrapped = { ...store, readCustody: async (...args: Parameters<typeof store.readCustody>) => {
    if (++reads === 1 && row.phase === "recovery") { entered.resolve(); await resume.promise; }
    return store.readCustody(...args);
  }, reserveCustody: async (...args: Parameters<typeof store.reserveCustody>) => { reserves++; return store.reserveCustody(...args); } };
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
  const library = browserLibraryV1(wrapped, blobs, () => "copy", locks);
  const file = await documentFileV1({ name: "Drawing", schema: "drawing" }, new Uint8Array([5, 6]), []);
  if (row.phase === "before") controller.abort(reason);
  const pending = library.open(file, controller.signal);
  if (row.phase === "recovery") { await entered.promise; controller.abort(reason); resume.resolve(); }
  if (row.published) expect(await pending).toBe("copy"); else await expect(pending).rejects.toBe(reason);
  using db = new Database(":memory:");
  const oracle = db.query("select case when ? = 'normal' then 1 else 0 end as reserves, ? = 'normal' as published").get(row.phase, row.phase) as { reserves: number; published: number };
  expect([reserves, row.published]).toEqual([oracle.reserves, Boolean(oracle.published)]);
  expect(reserves).toBe(row.reserves);
  expect((await library.list()).some(entry => entry.id === "copy")).toBe(row.published);
  expect((await store.read("copy"))?.bytes ?? null).toEqual(row.published ? new Uint8Array([5, 6]) : null);
  expect((await store.custodyRecoveryPage(undefined, 64)).items.filter(entry => entry.id === "copy" && entry.state !== "active")).toEqual([]);
  store.close();
});
