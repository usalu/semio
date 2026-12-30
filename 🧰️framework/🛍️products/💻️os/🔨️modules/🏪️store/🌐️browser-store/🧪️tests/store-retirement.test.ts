import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { BrowserCustodyUnavailableV1, withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import cases from "./store-retirement.json";

for (const law of cases) test(`retirement from ${law.first} stops subscribers exactly once`, async () => {
  const records = memoryRecordStoreV1();
  const store = await createBrowserStoreV1(records);
  const lifecycle = { close: store.close, outdated: records.outdate };
  const notices: string[] = [];
  store.onRetired(() => { notices.push("active"); });
  const unsubscribe = store.onRetired(() => { notices.push("removed"); });
  unsubscribe();
  lifecycle[law.first as keyof typeof lifecycle]();
  lifecycle[law.second as keyof typeof lifecycle]();
  store.onRetired(() => { notices.push("late"); });
  expect(notices).toEqual(["active", "late"]);
  await expect(store.read("example")).rejects.toMatchObject({ reason: law.refusal });
});

test("only unavailable custody authority selects the unsaved mode", async () => {
  const blocked = { request: async () => { throw new DOMException("disabled", "SecurityError"); } };
  const busy = { request: async (_name: string, _options: LockOptions, run: LockGrantedCallback) => run(null) } as Pick<LockManager,"request">;
  const live = { request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" }) } as Pick<LockManager,"request">;
  const inner = new DOMException("unrelated", "SecurityError");
  const work = async () => { throw inner; };
  await expect(withBrowserCustodyV1(undefined, "id", work)).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
  await expect(withBrowserCustodyV1(blocked, "id", work)).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
  await expect(withBrowserCustodyV1(busy, "id", work)).rejects.toThrow("browser-custody.busy");
  await expect(withBrowserCustodyV1(live, "id", work)).rejects.toBe(inner);
});
