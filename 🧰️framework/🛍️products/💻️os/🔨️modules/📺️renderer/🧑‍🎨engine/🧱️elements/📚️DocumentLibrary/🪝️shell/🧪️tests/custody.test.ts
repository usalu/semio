import { expect, test } from "bun:test";
import { commitBrowserArchiveV1 } from "../🟦️.tsx";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserCustodyHolderV1, withBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { EncodeJob } from "../../../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { imageReferenceLines } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import cases from "./custody.json" with { type: "json" };

test.each(cases)("$name pins and writes inside one exact custody scope", async (row) => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  let locked = false, holder = "", prepared = false, writes = 0, generation = 0;
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => { locked = true; try { return await run({ name, mode: "exclusive" }); } finally { locked = false; } } } as unknown as Pick<LockManager, "request">;
  await withBrowserCustodyV1(locks, "doc", async permit => { const current = await store.reserveCustody("doc", permit); await store.createReserved("doc", "D", "s.draw", undefined, current.generation, permit); });
  const epoch = row.writer ? await store.claim("doc") : undefined;
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async (value: string) => { expect(locked).toBe(true); holder = value; return []; } };
  const observed = { ...store, write: async (...args: Parameters<typeof store.write>) => { expect(locked).toBe(true); expect(args[3]?.custody).toBeDefined(); generation = args[3]!.custody!.generation; writes++; return store.write(...args); } };
  const task = commitBrowserArchiveV1({ store: observed, locks, id: "doc", archive: new Uint8Array([1]), blobs, epoch: row.stale ? (epoch! + 1) : epoch, prepare: async () => { expect(locked).toBe(false); prepared = true; return { lines: [], additional: ["hash"] }; } });
  if (row.written) { expect((await task).ok).toBe(true); expect(holder).toBe(browserCustodyHolderV1("doc", generation)); expect(writes).toBe(1); }
  else { await expect(task).rejects.toThrow(); expect(writes).toBe(0); expect(holder).toBe(""); }
  expect(prepared).toBe(true);
});

test("captured image tree is pinned and committed under the same generation", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  let locked = false, holder = "", writtenGeneration = 0;
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => { locked = true; try { return await run({ name, mode: "exclusive" }); } finally { locked = false; } } } as unknown as Pick<LockManager, "request">;
  await withBrowserCustodyV1(locks, "doc", async permit => { const current = await store.reserveCustody("doc", permit); await store.createReserved("doc", "D", "s.draw", undefined, current.generation, permit); });
  const encoded = new Map<string, Uint8Array>(), job = new EncodeJob(1, 1);
  job.step(Uint8Array.of(1, 2, 3, 255), encoded, Number.MAX_SAFE_INTEGER);
  const lines = imageReferenceLines([job.result!]), pinned: string[] = [];
  const blobs = { get: async (hash: string) => { const value = encoded.get(hash); return value === undefined ? undefined : { hash, bytes: value, mediaType: "application/octet-stream", encoding: "identity" as const }; }, pin: async (value: string, rows: readonly { hash: string }[]) => { expect(locked).toBe(true); holder = value; pinned.push(...rows.map(row => row.hash)); }, hold: async () => [] };
  const observed = { ...store, write: async (...args: Parameters<typeof store.write>) => { expect(locked).toBe(true); writtenGeneration = args[3]!.custody!.generation; return store.write(...args); } };
  const result = await commitBrowserArchiveV1({ store: observed, locks, id: "doc", archive: new Uint8Array([9]), blobs, prepare: async () => { expect(locked).toBe(false); return { lines }; } });
  expect(result.ok).toBe(true);
  expect(pinned.length).toBeGreaterThan(0);
  expect(holder).toBe(browserCustodyHolderV1("doc", writtenGeneration));
  expect(await store.references("doc")).toEqual([...pinned].sort());
});

test("retirement during capture or cancellation during pin cannot commit", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  let locked = false, writes = 0, current = true;
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => { locked = true; try { return await run({ name, mode: "exclusive" }); } finally { locked = false; } } } as unknown as Pick<LockManager, "request">;
  await withBrowserCustodyV1(locks, "doc", async permit => { const held = await store.reserveCustody("doc", permit); await store.createReserved("doc", "D", "s.draw", undefined, held.generation, permit); });
  const observed = { ...store, write: async (...args: Parameters<typeof store.write>) => { writes++; return store.write(...args); } };
  const cancel = new AbortController();
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => { expect(locked).toBe(true); cancel.abort(); return []; } };
  await expect(commitBrowserArchiveV1({ store: observed, locks, id: "doc", archive: new Uint8Array([1]), blobs, current: () => current, prepare: async () => { current = false; return { lines: [] }; } })).rejects.toThrow("program-retired");
  expect(locked).toBe(false); expect(writes).toBe(0);
  await expect(commitBrowserArchiveV1({ store: observed, locks, id: "doc", archive: new Uint8Array([1]), blobs, signal: cancel.signal, prepare: async () => ({ lines: [], additional: ["hash"] }) })).rejects.toThrow();
  expect(locked).toBe(false); expect(writes).toBe(0);
});
