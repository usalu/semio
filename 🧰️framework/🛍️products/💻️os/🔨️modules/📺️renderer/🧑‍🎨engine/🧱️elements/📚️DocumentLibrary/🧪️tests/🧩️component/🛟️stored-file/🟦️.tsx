// @vitest-environment node
import { describe, expect, it } from "vitest";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withBrowserCustodyV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import corpus from "../../🧫️fixtures/🔣️.json" with { type: "json" };
import { storedDocumentFileV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";

describe("saving the stored file of a drawing that does not open", () => {
  const store = async (held: boolean, references = ["h"]) => {
    const current = await createBrowserStoreV1(memoryRecordStoreV1());
    if (held) {
      const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
      await withBrowserCustodyV1(locks, "a", async permit => {
        const { generation } = await current.reserveCustody("a", permit);
        await current.createReserved("a", "Plan", "s", undefined, generation, permit);
        await current.write("a", new TextEncoder().encode("ARCHIVE"), null, { references, custody: { permit, generation } });
      });
    }
    return current;
  };
  const text = (bytes: Uint8Array) => new TextDecoder().decode(bytes);
  it("needs the store alone, no program", async () => {
    const file = await storedDocumentFileV1(await store(true), { get: async () => ({ hash: "h", mediaType: "image/png", encoding: "identity", bytes: new TextEncoder().encode("IMAGE") }) }, "a", "Untitled");
    expect([file.name, file.complete, text(file.bytes).includes("ARCHIVE"), text(file.bytes).includes("IMAGE")]).toEqual(["Plan", true, true, true]);
  });
  it("saves the drawing without an image that never comes, and says so", async () => {
    const file = await storedDocumentFileV1(await store(true), { get: () => new Promise(() => {}) }, "a", "Untitled", 5);
    expect([file.complete, text(file.bytes).includes("ARCHIVE")]).toEqual([false, true]);
  });
  it("bounds image reads while still returning every available image", async () => {
    const { references, concurrency } = corpus.storedBackupReads;
    const hashes = Array.from({ length: references }, (_, index) => `h-${index}`);
    const current = await store(true, hashes);
    const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    let running = 0, maximum = 0;
    const processing = storedDocumentFileV1(current, { get: async hash => {
      running += 1;
      maximum = Math.max(maximum, running);
      started.resolve();
      await finish.promise;
      running -= 1;
      return { hash, mediaType: "image/png", encoding: "identity", bytes: new TextEncoder().encode(hash) };
    } }, "a", "Untitled");
    try {
      await started.promise;
      expect(maximum).toBe(concurrency);
      finish.resolve();
      const result = await processing;
      expect([result.complete, maximum]).toEqual([true, concurrency]);
      expect(hashes.every(hash => text(result.bytes).includes(hash))).toBe(true);
    } finally {
      finish.resolve();
      await processing.catch(() => undefined);
      current.close();
    }
  });
  it("writes the archive and stops starting image reads when their shared deadline expires", async () => {
    const { references, concurrency } = corpus.storedBackupReads;
    const hashes = Array.from({ length: references }, (_, index) => `h-${index}`);
    const current = await store(true, hashes);
    const started: string[] = [];
    try {
      const file = await storedDocumentFileV1(current, { get: hash => {
        started.push(hash);
        return new Promise(() => {});
      } }, "a", "Untitled", 5);
      expect(file.complete).toBe(false);
      expect(text(file.bytes)).toContain("ARCHIVE");
      expect(started).toEqual(hashes.sort().slice(0, concurrency));
    } finally { current.close(); }
  });
  it("refuses a drawing the store cannot give, so the panel can say it", async () => {
    await expect(storedDocumentFileV1(await store(false), { get: async () => undefined }, "a", "Untitled")).rejects.toThrow();
  });
});
