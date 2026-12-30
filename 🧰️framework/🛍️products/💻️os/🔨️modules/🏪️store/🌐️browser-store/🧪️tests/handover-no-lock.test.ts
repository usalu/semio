import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import { BrowserCustodyUnavailableV1 } from "../🔒️custody/🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import row from "./handover-no-lock.json" with { type: "json" };
test("does not claim a writer without a Web Lock", async () => {
  let claims = 0;
  const channel = { postMessage() {}, addEventListener() {}, close() {} };
  const hooks = { handOver: async () => true, handedOver() {}, lost() {} };
  const tabs = row.tabs.map(tab => createBrowserTabV1({ tab, locks: undefined, channel, hooks, store: { claim: async () => ++claims } }));
  const outcomes = await Promise.all(tabs.map(tab => tab.claim("document").then(() => "editor", error => error instanceof BrowserCustodyUnavailableV1 ? "unavailable" : "error")));
  using db = new Database(":memory:");
  const expected = db.query("select 0 as claims, 'unavailable' as result").get() as { claims: number; result: string };
  expect(outcomes).toEqual(row.tabs.map(() => row.result));
  expect([claims, row.result]).toEqual([expected.claims, expected.result]);
  expect(tabs.map(tab => tab.epoch("document"))).toEqual([undefined, undefined]);
  await expect(tabs[0]!.takeOver("document")).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
  expect(claims).toBe(0);
});

test("an absent lock cannot authorize a persistent archive write", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
  let custody!: Parameters<Parameters<typeof withBrowserCustodyV1>[2]>[0];
  let generation = 0;
  await withBrowserCustodyV1(locks, "document", async permit => {
    custody = permit;
    generation = (await store.reserveCustody("document", permit)).generation;
    await store.createReserved("document", "Drawing", "drawing", undefined, generation, permit);
    expect((await store.write("document", new Uint8Array([1]), null, { custody: { generation, permit } })).ok).toBe(true);
  });
  await expect(withBrowserCustodyV1(undefined, "document", async () => {})).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
  const result = await store.write("document", new Uint8Array([2]), 1, { custody: { generation, permit: custody } });
  expect(result.ok).toBe(false);
  expect((await store.read("document"))?.bytes).toEqual(new Uint8Array([1]));
  store.close();
});
