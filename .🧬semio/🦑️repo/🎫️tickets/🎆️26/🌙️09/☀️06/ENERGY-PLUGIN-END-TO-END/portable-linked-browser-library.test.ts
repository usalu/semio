import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1, linkedBrowserDocumentKeyV1, type BrowserBlobsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";

const locks = {
  request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" }),
} as Pick<LockManager, "request">;
const blobs: BrowserBlobsV1 = {
  get: async () => undefined,
  pin: async () => {},
  hold: async () => [],
  acknowledge: async () => ({ released: 0, retained: 0 }),
};

test("a fresh library resolves the kept source by exact artifact identity after rename", async () => {
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE catalogue(id TEXT PRIMARY KEY, name TEXT, deleted INTEGER)");
    const records = memoryRecordStoreV1();
    const store = await createBrowserStoreV1(records);
    const first = browserLibraryV1(store, blobs, () => "unrelated", locks);
    const keep = (name: string, id: string) => first.keepLinkedArchive(name, "s.stdio.epw", id, Uint8Array.of(5, 6, 8), async () => [], new AbortController().signal);
    const a = await keep("Denver", "station-41");
    const b = await keep("Denver", "station-93");
    await expect(keep("replacement", "station-41")).rejects.toMatchObject({reason:"conflict"});
    await first.rename(a, "Renamed");
    await first.remove(b);
    oracle.run("INSERT INTO catalogue VALUES ('artifact:station-41','Renamed',0),('artifact:station-93','Denver',1)");
    const fresh = browserLibraryV1(await createBrowserStoreV1(records), blobs, () => "some-other-key", locks);
    const entries = (await fresh.list()).map(({id, name}) => ({id, name}));
    expect(entries).toEqual(oracle.query("SELECT id,name FROM catalogue WHERE deleted=0").all());
    expect(entries.find(({id}) => id === linkedBrowserDocumentKeyV1("station-41"))?.name).toBe("Renamed");
    expect(entries.find(({id}) => id === linkedBrowserDocumentKeyV1("station-93"))).toBeUndefined();
    expect(linkedBrowserDocumentKeyV1("München")).toBe("artifact:München");
    expect(linkedBrowserDocumentKeyV1("")).toBeNull();
    expect(linkedBrowserDocumentKeyV1("x".repeat(120))).toBeNull();
  } finally { oracle.close(); }
});

test("archive verification and cancellation happen before the document becomes visible", async () => {
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE catalogue(stage TEXT, entries INTEGER, revision INTEGER)");
    const records = memoryRecordStoreV1(), store = await createBrowserStoreV1(records);
    const library = browserLibraryV1(store, blobs, () => "unused", locks);
    const archive = Uint8Array.of(5, 6, 8, 11);
    const fixture = [
      {id:"refused", phase:"throw", listed:0, revision:null},
      {id:"cancelled", phase:"abort", listed:0, revision:null},
      {id:"original", phase:"commit", listed:1, revision:1},
    ] as const;
    for (const row of fixture) {
      const control = new AbortController();
      const entered = Promise.withResolvers<string>(), release = Promise.withResolvers<void>();
      const kept = library.keepLinkedArchive(row.id, "s.stdio.epw", row.id, archive, async key => {
        entered.resolve(key);
        await release.promise;
        if (row.phase === "throw") throw new Error("archive proof refused");
        return [];
      }, control.signal);
      const key = await entered.promise;
      expect((await library.list()).find(entry => entry.id === key)).toBeUndefined();
      expect(await store.savedSnapshot(key)).toBeNull();
      if (row.phase === "abort") control.abort(new Error("archive proof cancelled"));
      release.resolve();
      if (row.phase === "commit") await expect(kept).resolves.toBe(key);
      else await expect(kept).rejects.toThrow(row.phase === "abort" ? "archive proof cancelled" : "archive proof refused");
      const published = (await library.list()).filter(entry => entry.id === key).length;
      const saved = await store.savedSnapshot(key);
      if (saved) expect(saved.bytes).toEqual(archive);
      oracle.run("INSERT INTO catalogue VALUES (?, ?, ?)", [row.id, row.listed, row.revision]);
      expect({entries:published, revision:saved?.head.revision ?? null}).toEqual(oracle.query("SELECT entries,revision FROM catalogue WHERE stage=?").get(row.id));
    }
  } finally { oracle.close(); }
});
