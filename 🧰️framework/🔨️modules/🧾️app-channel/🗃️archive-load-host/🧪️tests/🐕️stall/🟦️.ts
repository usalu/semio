import { describe, expect, it } from "bun:test";
import { archiveStallWatchV1, DocumentArchiveStalledError } from "../../🟦️.ts";

describe("a load that stands still", () => {
  it("is given up after the patience and not while its count moves", () => {
    let at = 0;
    const watch = archiveStallWatchV1(100, () => at);
    for (const completed of [1, 2, 3]) { at += 90; watch.observe({ completed, total: 9 }); }
    at += 99;
    watch.observe({ completed: 3, total: 9 });
    at += 1;
    expect(() => watch.observe({ completed: 3, total: 9 })).toThrow(new DocumentArchiveStalledError(3, 9));
  });
  it("is given up when a progress request never answers", async () => {
    await expect(archiveStallWatchV1(20, Date.now, 20).bound(new Promise<never>(() => {}))).rejects.toBeInstanceOf(DocumentArchiveStalledError);
  });
  it("answers a request that returns in time", async () => {
    expect(await archiveStallWatchV1(1_000).bound(Promise.resolve("reply"))).toBe("reply");
  });
});
