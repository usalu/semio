import { expect, test } from "bun:test";
import Ajv from "ajv";
import { ARCHIVE_REFUSAL_HEADER_V1, createBrowserArchiveLaneV1, type BrowserArchiveRecordV1, type BrowserArchiveRecordsV1, type BrowserArchiveMessageV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./cases.json" with { type: "json" };

const valid = new Ajv({ allowUnionTypes: true }).compile(schema);

test.each(cases)("$id", async ({ events, statuses }) => {
  const state = new Map<string, BrowserArchiveRecordV1>();
  const messages: BrowserArchiveMessageV1[] = [];
  const listeners = new Set<(message: BrowserArchiveMessageV1) => void>();
  let writing = false;
  let quota = false;
  let changed = 0;
  let expected = 0;
  let writes = 0;
  const actual: number[] = [];
  const records: BrowserArchiveRecordsV1 = {
    read: async (key) => state.get(key),
    catalog: async () => [],
    apply: async (key, decide) => {
      const result = decide(state.get(key));
      if ("record" in result) {
        expect(valid(result.record)).toBe(true);
        if (quota) throw new DOMException("full", "QuotaExceededError");
        state.set(key, result.record);
      }
      return result.value;
    },
  };
  const ports = {
    records,
    withWriter: async <T>(key: string, run: () => Promise<T>): Promise<T | undefined> => {
      expect(key).toBe("drawing");
      if (writing) return undefined;
      writing = true;
      try { return await run(); } finally { writing = false; }
    },
    publish: (message: BrowserArchiveMessageV1) => {
      messages.push(message);
      for (const listener of listeners) listener(message);
    },
    listen: (listener: (message: BrowserArchiveMessageV1) => void) => {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    now: () => 10,
  };
  const lane = createBrowserArchiveLaneV1(ports);
  const control = new AbortController();
  lane.watch("drawing", () => { changed++; }, control.signal);
  let oldest = 0, epoch = 0;
  let grant: Awaited<ReturnType<typeof lane.claim>>;
  const bytes = (value: number) => Uint8Array.of(1, 1, value, 0, 0);
  const put = async (value: number, version: number, payload = bytes(value)) => {
    const response = await lane.request("drawing", { method: "PUT", schema: "cad", body: payload, epoch: version, references: [] });
    actual.push(response.status);
    if (response.ok && expected !== value) { expected = value; writes++; }
    if (response.status === 409) expect(response.headers.get(ARCHIVE_REFUSAL_HEADER_V1)).toBe("browser-conflict");
  };
  try {
    for (const event of events) {
      switch (event) {
        case "claim": grant = await lane.claim("drawing"); oldest = epoch = grant!.epoch; break;
        case "follow": expect(await createBrowserArchiveLaneV1(ports).claim("drawing")).toBeUndefined(); break;
        case "release": await grant?.release(); break;
        case "reclaim": grant = await lane.claim("drawing"); epoch = grant!.epoch; expect(epoch).toBeGreaterThan(oldest); break;
        case "write": await put(7, epoch); break;
        case "quota": quota = true; await put(9, epoch); quota = false; break;
        case "bad": await put(8, epoch, Uint8Array.of(1)); break;
        case "stale": await put(8, oldest); break;
        case "new": await put(9, epoch); break;
        case "future": state.set("drawing", { storageVersion: 2, epoch: 1, writable: true, document: null }); break;
        case "read": {
          const response = await lane.request("drawing");
          actual.push(response.status);
          if (response.status === 200) expect(new Uint8Array(await response.arrayBuffer())).toEqual(bytes(expected));
          break;
        }
      }
    }
    expect(actual).toEqual(statuses);
    expect(changed).toBe(writes);
    control.abort();
    lane.announce("drawing", []);
    expect(listeners.size).toBe(0);
  } finally {
    await grant?.release();
    control.abort();
  }
});

test("archive catalog lists titles without projecting archive bytes", async () => {
  const local = new Map<string, BrowserArchiveRecordV1>();
  const records: BrowserArchiveRecordsV1 = {
    read: async (key) => local.get(key),
    catalog: async () => Array.from(local, ([key, record]) => ({ key, ...record.document! })),
    apply: async (key, decide) => {
      const result = decide(local.get(key));
      if (result.record !== undefined) local.set(key, result.record);
      return result.value;
    },
  };
  const lane = createBrowserArchiveLaneV1({
    records,
    withWriter: (_key, run) => run(),
    publish: () => undefined,
    listen: () => () => undefined,
    now: () => 21,
  });
  const grant = (await lane.claim("retained"))!;
  try {
    const payload = { method: "PUT", schema: "cad", body: Uint8Array.of(1, 1, 7, 0, 0), epoch: grant.epoch, references: [] } as const;
    expect((await lane.request("retained", payload)).status).toBe(200);
    expect(await lane.catalog()).toEqual([]);
    expect((await lane.request("retained", { ...payload, body: Uint8Array.of(1, 1, 8, 0, 0) })).status).toBe(200);
    expect((await lane.identify("retained", grant.epoch, { pluginId: "trinity", appId: "rewrite", documentId: "river", name: "River" })).status).toBe(200);
    expect(new Uint8Array(await (await lane.request("retained")).arrayBuffer())[2]).toBe(8);
    expect(await lane.catalog()).toEqual([{ key: "retained", schema: "cad", savedAtMs: 21, identity: { pluginId: "trinity", appId: "rewrite", documentId: "river", name: "River" } }]);
  } finally { await grant.release(); }
});

test("a removal fences the writer and removes only its catalog entry", async () => {
  const local = new Map<string, BrowserArchiveRecordV1>();
  const records: BrowserArchiveRecordsV1 = {
    read: async (key) => local.get(key),
    catalog: async () => [...local].flatMap(([key, record]) => record.document === null ? [] : [{ key, ...record.document }]),
    apply: async (key, decide) => {
      const result = decide(local.get(key));
      if (result.record !== undefined) local.set(key, result.record);
      return result.value;
    },
  };
  const lane = createBrowserArchiveLaneV1({
    records, withWriter: (_key, run) => run(), publish: () => undefined, listen: () => () => undefined, now: () => 21,
  });
  const a = (await lane.claim("a"))!, b = (await lane.claim("b"))!;
  try {
    for (const [key, epoch] of [["a", a.epoch], ["b", b.epoch]] as const) {
      expect((await lane.request(key, { method: "PUT", schema: "cad", body: Uint8Array.of(1, 1, 7, 0, 0), epoch, references: [] })).status).toBe(200);
      expect((await lane.identify(key, epoch, { pluginId: "trinity", appId: "rewrite", documentId: key, name: key })).status).toBe(200);
    }
    expect((await lane.remove("a", a.epoch - 1)).status).toBe(409);
    expect((await lane.remove("a", a.epoch)).status).toBe(200);
    expect((await lane.request("a")).status).toBe(204);
    expect((await lane.request("b")).status).toBe(200);
    expect((await lane.catalog()).map(entry => entry.key)).toEqual(["b"]);
  } finally { await Promise.all([a.release(), b.release()]); }
});
