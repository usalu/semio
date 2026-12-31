import { expect, test } from "bun:test";
import Ajv from "ajv";
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1, memoryRecordStoreV1 } from "../../🟦️.ts";
import { ARCHIVE_REFUSAL_HEADER_V1, createBrowserArchiveLaneV1 } from "../🟦️.ts";
import {withBrowserCustodyV1} from "../../🔒️custody/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./cases.json" with { type: "json" };

const locks: Pick<LockManager,"request"> = { request: async <T>(name: string, options: LockOptions | LockGrantedCallback<T>, callback?: LockGrantedCallback<T>) => await (typeof options === "function" ? options : callback!)({name, mode:"exclusive"} as Lock) };
const create = async (store: Awaited<ReturnType<typeof createBrowserStoreV1>>, id: string) => withBrowserCustodyV1(locks,id,async permit => { const pending=await store.reserveCustody(id,permit); await store.createReserved(id,id,"cad",undefined,pending.generation,permit); });
const validHead = new Ajv().compile({ ...schema, $ref: "#/definitions/Head" });
const bytes = (value: string) => new TextEncoder().encode(value);
const put = (value: string, epoch?: number) => ({ method: "PUT" as const, body: bytes(value), schema: "cad", references: ["b", "a", "a"], ...(epoch === undefined ? {} : { epoch }) });

test.each(cases)("$id", async ({ events, statuses }) => {
  let quota = false, epoch = 0, oldest = 0, expected = "";
  const records = memoryRecordStoreV1({ beforeCommit: () => { if (quota) throw new DOMException("full", "QuotaExceededError"); } });
  const store = await createBrowserStoreV1(records);
  const lane = createBrowserArchiveLaneV1(async () => store, undefined, locks);
  await create(store,"drawing");
  const actual: number[] = [];
  const write = async (value: string, version?: number) => {
    const response = version === undefined ? await lane.request("drawing", put(value)) : await lane.withCustody("drawing",({custody}) => lane.request("drawing", {...put(value,version),custody}));
    actual.push(response.status);
    if (response.ok) expected = value;
    if (response.status === 423) expect(response.headers.get(ARCHIVE_REFUSAL_HEADER_V1)).toBe("follower");
    if (response.status === 507) expect(response.headers.get(ARCHIVE_REFUSAL_HEADER_V1)).toBe("quota");
  };
  for (const event of events) {
    switch (event) {
      case "claim": oldest = epoch = await store.claim("drawing"); break;
      case "reclaim": epoch = await store.claim("drawing"); expect(epoch).toBeGreaterThan(oldest); break;
      case "follow": await write("viewer"); break;
      case "write": await write("one", epoch); break;
      case "stale": await write("stale", oldest); break;
      case "new": await write("successor", epoch); break;
      case "missing-body": actual.push((await lane.withCustody("drawing",({custody}) => lane.request("drawing", { method: "PUT", epoch, custody }))).status); break;
      case "empty-body": await write("", epoch); break;
      case "bad": await write("edit-0123456789abcdef#65536", epoch); break;
      case "quota": quota = true; await write("refused", epoch); quota = false; break;
      case "read": {
        const response = await lane.request("drawing");
        actual.push(response.status);
        if (response.ok && response.status === 200) expect(new Uint8Array(await response.arrayBuffer())).toEqual(bytes(expected));
        break;
      }
    }
  }
  expect(actual).toEqual(statuses);
  if (expected) {
    const head = records.data.get(JSON.stringify(["heads", "drawing"]));
    expect(validHead(head)).toBe(true);
    expect(await store.references("drawing")).toEqual(["a", "b"]);
    if (events.filter(event => event === "write").length === 2) expect((head as { revision: number }).revision).toBe(1);
  }
  store.close();
});

test("a newer store format remains held without changing its records", async () => {
  const records = memoryRecordStoreV1();
  const formatKey = JSON.stringify(["meta", "format"]);
  records.data.set(formatKey, BROWSER_STORE_POLICY_V1.format + 1);
  const lane = createBrowserArchiveLaneV1(() => createBrowserStoreV1(records));
  const response = await lane.request("drawing");
  expect([response.status, response.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([503, "newer"]);
  expect([...records.data]).toEqual([[formatKey, BROWSER_STORE_POLICY_V1.format + 1]]);
});

test("a removed drawing leaves other archives intact and can be restored", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const lane = createBrowserArchiveLaneV1(async () => store, undefined, locks);
  for (const id of ["a", "b"]) {
    await create(store,id);
    const epoch = await store.claim(id);
    expect((await lane.withCustody(id,({custody}) => lane.request(id, {...put(id, epoch),custody}))).status).toBe(200);
  }
  await store.remove("a");
  expect((await store.list()).map(entry => entry.id)).toEqual(["b"]);
  expect((await store.list({ deleted: true })).map(entry => entry.id)).toEqual(["a"]);
  expect(await (await lane.request("b")).text()).toBe("b");
  await store.restore("a");
  expect(await (await lane.request("a")).text()).toBe("a");
  await store.remove("a");
  await withBrowserCustodyV1(locks,"a",async permit => { const current = await store.readCustody("a",permit); if (!current) throw Error("missing custody"); await store.purgeReserved("a",{generation:current.generation,permit}); });
  expect((await lane.request("a")).status).toBe(204);
  expect(await (await lane.request("b")).text()).toBe("b");
  store.close();
});
