import { expect, test } from "bun:test";
import { IDBFactory } from "fake-indexeddb";
import fixture from "./blocked.json" with { type: "json" };
import { openIndexedRecordStoreV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";

const open = (factory: IDBFactory, name: string, version: number) => new Promise<IDBDatabase>((resolve, reject) => {
  const request = factory.open(name, version); request.onsuccess = () => resolve(request.result as unknown as IDBDatabase); request.onerror = () => reject(request.error);
});

test("a blocked database upgrade refuses promptly and cannot reopen or upgrade later", async () => {
  const factory = new IDBFactory(), name = `blocked-${crypto.randomUUID()}`, old = await open(factory, name, 1);
  let upgrades = 0;
  const forwarded = { open: (key: string) => {
    const request = factory.open(key, 2);
    request.addEventListener("upgradeneeded", () => upgrades++);
    return request;
  } } as unknown as globalThis.IDBFactory;
  const result = openIndexedRecordStoreV1(forwarded, name).then(store => ({ kind: "opened" as const, store }), (error: { reason: string }) => ({ kind: "refused" as const, reason: error.reason }));
  const timeout = Symbol("timeout");
  const first = await Promise.race([result, new Promise<typeof timeout>(resolve => setTimeout(() => resolve(timeout), 250))]);
  old.close();
  if (first === timeout) { const late = await result; if (late.kind === "opened") late.store.close(); }
  expect(first).not.toBe(timeout);
  expect(first).toMatchObject({ kind: "refused", reason: fixture.reason });
  await new Promise(resolve => setTimeout(resolve, 20));
  const later = await open(factory, name, 1);
  expect(later.version).toBe(1); later.close();
  expect(upgrades).toBe(fixture.upgradeEvents);
});

test("a late successful open is closed after refusal", async () => {
  let request: any, closed = false;
  const factory = { open: () => (request = { result: { close: () => { closed = true; } } }) } as unknown as globalThis.IDBFactory;
  const result = openIndexedRecordStoreV1(factory, "late").then(() => null, (error: { reason: string }) => error.reason);
  request.onblocked({});
  expect(await result).toBe(fixture.reason);
  request.onsuccess({});
  expect(closed).toBe(fixture.lateConnectionClosed);
});


test("ordinary database writes work and a newer database stays refused", async () => {
  const factory = new IDBFactory(), name = `normal-${crypto.randomUUID()}`;
  const store = await openIndexedRecordStoreV1(factory as unknown as globalThis.IDBFactory, name);
  await store.transaction("write", async transaction => transaction.put("meta", ["key"], "value"));
  expect(await store.transaction("read", transaction => transaction.get("meta", ["key"]))).toBe("value");
  store.close();
  const newer = await open(factory, name, 2); newer.close();
  expect(await openIndexedRecordStoreV1(factory as unknown as globalThis.IDBFactory, name).then(() => null, (error: { reason: string }) => error.reason)).toBe("newer");
});
