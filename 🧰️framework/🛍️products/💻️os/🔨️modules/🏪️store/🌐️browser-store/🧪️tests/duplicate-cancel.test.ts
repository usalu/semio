import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1, type RecordStoreV1 } from "../🟦️.ts";
import { browserLibraryV1, type BrowserBlobsV1 } from "../📚️library/🟦️.ts";
import { browserCustodyHolderV1, withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import fixture from "./duplicate-cancel.json" with { type: "json" };

const locks = {
  async request(name: string, _options: LockOptions, run: LockGrantedCallback) {
    return run({ name, mode: "exclusive" });
  },
} as Pick<LockManager, "request">;

for (const row of fixture.cases) test(`duplicate cancellation at ${row.phase}`, async () => {
  const memory = memoryRecordStoreV1(), control = new AbortController();
  const reason = new Error("cancelled duplicate");
  let armed = false;
  const records: RecordStoreV1 = {
    ...memory,
    transaction: (mode, body) => memory.transaction(mode, transaction => body({
      ...transaction,
      put(set, key, value) {
        transaction.put(set, key, value);
        if (armed && row.phase === "publication" && set === "catalogue" && key[0] === "copy") control.abort(reason);
      },
      async get(set, key) {
        const value = await transaction.get(set, key);
        if (armed && row.phase === "transaction" && set === "checkpoints" && key[0] === "source") control.abort(reason);
        return value;
      },
    })),
  };
  const store = await createBrowserStoreV1(records);
  const target = {
    ...store,
    async duplicate(...args: Parameters<typeof store.duplicate>) {
      await store.duplicate(...args);
      if (row.phase === "committed") control.abort(reason);
    },
  };
  const holders = new Set<string>();
  const signals: Array<AbortSignal | undefined> = [];
  const blobs: BrowserBlobsV1 = {
    get: async () => undefined,
    pin: async () => {},
    async hold(holder, hashes, options?: { signal?: AbortSignal }) {
      expect(hashes).toEqual([fixture.reference]);
      signals.push(options?.signal);
      holders.add(holder);
      if (row.phase === "hold") control.abort(reason);
      return [];
    },
    async acknowledge(holder) {
      return { released: Number(holders.delete(holder)), retained: 0 };
    },
  };
  const ids = ["source", "copy"];
  const library = browserLibraryV1(target, blobs, () => ids.shift()!, locks);
  const id = await library.create("Original", "s.draw");
  let sourceHolder: string;
  await withBrowserCustodyV1(locks, id, async permit => {
    const current = (await store.readCustody(id, permit))!;
    sourceHolder = browserCustodyHolderV1(id, current.generation);
    holders.add(sourceHolder);
    expect(await store.write(id, Uint8Array.from(fixture.bytes), null, { custody: { generation: current.generation, permit }, references: [fixture.reference] })).toMatchObject({ ok: true });
  });
  armed = true;
  if (row.phase === "before") control.abort(reason);
  const duplicate = library.duplicate(id, "Copy", control.signal);
  if (row.visible) expect(await duplicate).toBe("copy");
  else await expect(duplicate).rejects.toBe(reason);
  armed = false;
  expect(signals).toEqual(Array.from({ length: row.holds }, () => control.signal));
  expect(holders.has(sourceHolder!)).toBe(true);
  expect(holders.size).toBe(row.visible ? 2 : 1);
  expect((await library.list()).map(entry => entry.id).sort()).toEqual(row.visible ? ["copy", id] : [id]);
  expect((await store.read("copy"))?.bytes ?? null).toEqual(row.visible ? Uint8Array.from(fixture.bytes) : null);
  expect((await store.history()).some(event => event.id === "copy" && event.kind === "created")).toBe(row.visible);
  const journals = (await store.custodyRecoveryPage(undefined, 64)).items;
  expect(journals.some(entry => entry.id === "copy" && entry.state !== "active")).toBe(false);
});
