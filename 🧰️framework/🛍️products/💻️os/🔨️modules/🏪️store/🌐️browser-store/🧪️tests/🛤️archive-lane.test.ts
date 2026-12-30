import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1, persistOnFirstSaveV1, type BrowserStoreV1 } from "../🟦️.ts";
import { withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import { ARCHIVE_REFUSAL_HEADER_V1, createBrowserArchiveLaneV1, type BrowserArchiveLaneV1 } from "../🛤️archive-lane/🟦️.ts";

const locks = {
  request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }),
} as unknown as Pick<LockManager, "request">;
const put = (body: string | Uint8Array, epoch?: number) => ({
  method: "PUT" as const,
  body: typeof body === "string" ? new TextEncoder().encode(body) : body,
  ...(epoch === undefined ? {} : { epoch }),
});
const tick = () => new Promise(resolve => setTimeout(resolve, 20));

const create = (store: BrowserStoreV1, id: string) => withBrowserCustodyV1(locks, id, async permit => {
  const { generation } = await store.reserveCustody(id, permit);
  await store.createReserved(id, "Drawing", "s.draw", undefined, generation, permit);
});
const archiveLane = (store: BrowserStoreV1) => createBrowserArchiveLaneV1(async () => store, undefined, locks);
const write = (lane: BrowserArchiveLaneV1, id: string, epoch: number, body: string | Uint8Array) =>
  lane.withWriterCustody(id, epoch, ({ custody }) => lane.request(id, { ...put(body, epoch), custody }));

test("an archive is absent, then written by the claiming tab, then read back; a tab without a claim writes nothing", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const lane = archiveLane(store);
  expect((await lane.request("a")).status).toBe(204);
  const refused = await lane.request("a", put("viewer"));
  expect([refused.status, refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([423, "follower"]);
  await create(store, "a");
  const epoch = await store.claim("a");
  expect((await write(lane, "a", epoch, "one")).ok).toBe(true);
  expect(new TextDecoder().decode(await (await lane.request("a")).arrayBuffer())).toBe("one");
});

test("a lane hears of writes of another tab, and a stale one is refused instead of overwriting", async () => {
  const records = memoryRecordStoreV1();
  const listeners: ((event: { data: unknown }) => void)[] = [];
  const open = new AbortController();
  const heard: string[] = [];
  const writer = await createBrowserStoreV1(records, { channel: {
    postMessage: message => { for (const listener of listeners) listener({ data: message }); },
    addEventListener: () => {},
    close: () => {},
  } });
  const reader = await createBrowserStoreV1(records, { channel: {
    postMessage: () => {},
    addEventListener: (_type, listener) => { listeners.push(listener); },
    close: () => {},
  } });
  await create(writer, "a");
  const first = archiveLane(writer), second = archiveLane(reader), epoch = await writer.claim("a");
  second.watch("a", () => heard.push("second"), open.signal);
  await tick();
  expect((await write(first, "a", epoch, "one")).ok).toBe(true);
  await tick();
  expect(heard).toEqual(["second"]);
  await second.request("a");
  expect((await write(first, "a", epoch, "two")).ok).toBe(true);
  const refused = await write(second, "a", epoch, "stale");
  expect([refused.status, refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([409, "conflict"]);
  open.abort();
});

test("a browser that will not open its storage answers why", async () => {
  const lane = createBrowserArchiveLaneV1(async () => { throw new DOMException("no", "SecurityError"); });
  const refused = await lane.request("a");
  expect([refused.ok, refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([false, "unavailable"]);
});

test("the browser is asked to keep the drawings at the first save only", async () => {
  let deliver: ((event: { data: unknown }) => void) | undefined;
  const store = await createBrowserStoreV1(memoryRecordStoreV1(), { channel: {
    postMessage: message => deliver?.({ data: message }),
    addEventListener: (_type, listener) => { deliver = listener; },
    close: () => {},
  } });
  const asked: string[] = [];
  persistOnFirstSaveV1(store, { persisted: async () => false, persist: async () => { asked.push("persist"); return true; } }, state => asked.push(state));
  await create(store, "a");
  await tick();
  expect(asked).toEqual([]);
  const lane = archiveLane(store), epoch = await store.claim("a");
  expect((await write(lane, "a", epoch, Uint8Array.of(1))).ok).toBe(true);
  expect((await write(lane, "a", epoch, Uint8Array.of(2))).ok).toBe(true);
  await tick();
  expect(asked).toEqual(["persist", "persisted"]);
});

test("the copy before the current one can be taken, and there is none for a drawing saved once", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  await create(store, "a");
  const lane = archiveLane(store), epoch = await store.claim("a");
  expect((await write(lane, "a", epoch, Uint8Array.of(1))).ok).toBe(true);
  expect(await store.previous("a")).toBe(null);
  expect((await write(lane, "a", epoch, Uint8Array.of(2))).ok).toBe(true);
  expect((await store.previous("a"))?.bytes).toEqual(Uint8Array.of(1));
});

test("archive lane forwards the active custody scope through the real Store write", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  await create(store, "doc");
  const lane = archiveLane(store), epoch = await store.claim("doc");
  expect((await lane.request("doc")).status).toBe(204);
  expect((await lane.request("doc", put("refused", epoch))).ok).toBe(false);
  expect((await write(lane, "doc", epoch, "saved")).ok).toBe(true);
  expect(new TextDecoder().decode((await store.read("doc"))!.bytes)).toBe("saved");
});

test("writer custody rejects a replaced epoch before running the pin callback", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  await create(store, "doc");
  const lane = archiveLane(store), old = await store.claim("doc"), next = await store.claim("doc");
  let called = 0;
  await expect(lane.withWriterCustody("doc", old, async () => { called++; })).rejects.toThrow();
  expect(called).toBe(0);
  await lane.withWriterCustody("doc", next, async ({ custody }) => {
    called++;
    expect(custody.generation).toBeGreaterThan(0);
  });
  expect(called).toBe(1);
});
