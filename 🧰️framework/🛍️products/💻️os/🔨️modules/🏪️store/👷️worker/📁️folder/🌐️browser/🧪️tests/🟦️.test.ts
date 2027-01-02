/** 🧪️ The browser folder answers the language-neutral cases; SQLite states the same final documents independently. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { browserDocumentKeyV1, browserFolderV1, sameBrowserSavedCopyV1, BROWSER_DATA_DIR, BROWSER_DOCUMENT_FORMAT, type BrowserDocumentChannelV1, type BrowserDocumentEventV1, type BrowserDocumentHeadV1, type BrowserDocumentLocksV1, type BrowserDocumentMessageV1, type BrowserDocumentRecordsV1 } from "../🟦️.ts";
import cases from "./🧫️cases.json";
import schema from "../🧬️schema/🔣️.json";

const PATH = `${BROWSER_DATA_DIR}/os/autosave/wfc-bitmap`;
const url = (document: string): string => `/semio-backbone?uri=${encodeURIComponent(`folder://${PATH}`)}&documentId=${document}`;

function memory() {
  const heads = new Map<string, BrowserDocumentHeadV1>(), archives = new Map<string, Uint8Array>(), events: BrowserDocumentEventV1[] = [];
  const fault = { full: false, interrupt: false };
  const records: BrowserDocumentRecordsV1 = {
    head: async (key) => heads.get(key),
    heads: async () => [...heads.values()],
    headPage: async (prefix, after, limit) => [...heads.values()].sort((a, b) => a.key < b.key ? -1 : a.key > b.key ? 1 : 0).filter(head => head.key >= prefix + "\n" && head.key < prefix + "0" && (after === null || head.key > after)).slice(0, limit),
    archive: async (key) => archives.get(key),
    commit: async (head, archive) => {
      if (fault.full) throw new DOMException("full", "QuotaExceededError");
      if (fault.interrupt) {
        fault.interrupt = false;
        throw new DOMException("killed", "AbortError");
      }
      heads.set(head.key, head);
      archives.set(head.key, archive);
    },
    commitIfAbsent: async (head, archive) => {
      if (heads.has(head.key) || archives.has(head.key)) return false;
      heads.set(head.key, head); archives.set(head.key, archive.slice()); return true;
    },
    advancePublication: async (key, generation, payload, state) => {
      const head = heads.get(key);
      if (!head || head.generation !== generation || head.pendingPublication !== payload || head.publicationState !== state) return false;
      if (state === "prepared") heads.set(key, { ...head, publicationState: "pending" });
      else { const { pendingPublication: _pending, ...completed } = head; heads.set(key, { ...completed, publicationState: "published" }); }
      return true;
    },
    remove: async (event) => void (heads.delete(event.key), archives.delete(event.key), events.push(event)),
    removeIfUnchanged: async (event, expected) => {
      if (!sameBrowserSavedCopyV1(heads.get(event.key), archives.get(event.key), expected)) return false;
      heads.delete(event.key); archives.delete(event.key); events.push(event); return true;
    },
    append: async (event) => void events.push(event),
    events: async () => events,
  };
  return { records, fault, heads, archives };
}

function origin() {
  const holders = new Set<string>(), listeners: { tab: string; listener: (message: BrowserDocumentMessageV1) => void }[] = [], messages: BrowserDocumentMessageV1[] = [];
  const queued = new Map<string, (() => void)[]>();
  const locks: BrowserDocumentLocksV1 = {
    request: (async (name: string, options: LockOptions, callback: (lock: Lock | null) => unknown) => {
      if (holders.has(name)) {
        if (options.ifAvailable) return callback(null);
        const line = queued.get(name) ?? [];
        queued.set(name, line);
        await new Promise<void>((grant, refuse) => {
          line.push(grant);
          options.signal?.addEventListener("abort", () => (line.splice(line.indexOf(grant), 1), refuse(options.signal!.reason)), { once: true });
        });
      }
      holders.add(name);
      try {
        return await callback({ name, mode: "exclusive" });
      } finally {
        const next = queued.get(name)?.shift();
        if (next) next();
        else holders.delete(name);
      }
    }) as BrowserDocumentLocksV1["request"],
  };
  const channel = (tab: string): BrowserDocumentChannelV1 => ({
    post: (message) => {
      messages.push(message);
      for (const other of listeners) if (other.tab !== tab) other.listener(message);
    },
    listen: (listener) => {
      listeners.push({ tab, listener });
      return () => {};
    },
  });
  return { locks, channel, messages };
}

const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

async function run(steps: (typeof cases.cases)[number]["steps"]) {
  const store = memory(), shared = origin();
  let clock = 0;
  const tab = (name: string) => browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel(name), now: () => ++clock });
  const tabs = { a: tab("a"), b: tab("b") };
  for (const step of steps as readonly { do: string; tab: "a" | "b"; document?: string; content?: string; name?: string; status?: number }[]) {
    const folder = tabs[step.tab], document = step.document ?? "", key = browserDocumentKeyV1(PATH, document);
    if (step.do === "write") expect((await folder.request(url(document), { method: "PUT", body: new TextEncoder().encode(step.content).buffer }, step.tab)).status).toBe(step.status!);
    if (step.do === "read") {
      const response = await folder.request(url(document), undefined, step.tab);
      expect(response.status).toBe(step.status!);
      if (step.content !== undefined) expect(await response.text()).toBe(step.content);
    }
    if (step.do === "close") folder.release(key);
    if (step.do === "rename") await folder.rename(key, step.name!);
    if (step.do === "remove") expect(await folder.remove(key)).toBe(step.status === 200);
    if (step.do === "fill") store.fault.full = true;
    if (step.do === "interrupt") store.fault.interrupt = true;
    if (step.do === "newer") {
      store.heads.set(key, { key, path: PATH, documentId: document, format: BROWSER_DOCUMENT_FORMAT + 1, bytes: step.content!.length, savedAtMs: ++clock });
      store.archives.set(key, new TextEncoder().encode(step.content));
    }
    await settle();
  }
  const listed = await tabs.a.list(PATH);
  return listed.map((entry) => ({ document: entry.documentId, content: new TextDecoder().decode(store.archives.get(entry.key)), name: entry.name })).sort((left, right) => left.document.localeCompare(right.document));
}

/** 🔮️ The same documents folded by SQLite: the last accepted write and name of every document that was not removed. */
function oracle(steps: (typeof cases.cases)[number]["steps"]) {
  const database = new Database(":memory:");
  database.run("create table log (seq integer primary key, document text, kind text, value text)");
  for (const step of steps as readonly { do: string; document?: string; content?: string; name?: string; status?: number }[]) {
    const kind = step.do === "newer" || (step.do === "write" && step.status === 200) ? "write" : step.do === "rename" ? "name" : step.do === "remove" && step.status === 200 ? "remove" : null;
    if (kind) database.query("insert into log (document, kind, value) values (?, ?, ?)").run(step.document!, kind, step.content ?? step.name ?? null);
  }
  return database
    .query(`with alive as (select * from log l where not exists (select 1 from log r where r.document = l.document and r.kind = 'remove' and r.seq > l.seq) and kind != 'remove')
      select document, (select value from alive w where w.document = d.document and w.kind = 'write' order by seq desc limit 1) as content,
        (select value from alive n where n.document = d.document and n.kind = 'name' order by seq desc limit 1) as name
      from (select distinct document from alive where kind = 'write') d order by document`)
    .all();
}

describe("browser folder", () => {
  test("the cases satisfy their schema", () => {
    const validate = new Ajv({ strict: false }).compile(schema);
    expect(validate(cases) ? [] : validate.errors).toEqual([]);
  });

  for (const fixture of cases.cases)
    test(fixture.name, async () => {
      const documents = await run(fixture.steps);
      expect(documents).toEqual(fixture.documents);
      expect(documents).toEqual(oracle(fixture.steps) as typeof documents);
    });

  test("each tab learns whether it is the writer and follows the writer's changes", async () => {
    const store = memory(), shared = origin();
    const a = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("a"), now: () => 1 });
    const b = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("b"), now: () => 2 });
    let followed = 0;
    b.watch(browserDocumentKeyV1(PATH, "one"), () => followed++);
    await a.request(url("one"), undefined, "a");
    await b.request(url("one"), undefined, "b");
    await a.request(url("one"), { method: "PUT", body: new ArrayBuffer(1) }, "a");
    expect(shared.messages.filter((message) => message.kind === "writer").map((message) => message.kind === "writer" && [message.client, message.writer])).toEqual([["a", true], ["b", false]]);
    expect(followed).toBe(1);
    const key = browserDocumentKeyV1(PATH, "one");
    expect([a.follows(key, "a"), b.follows(key, "b"), b.follows(key, "unknown")]).toEqual([false, true, false]);
    a.release(browserDocumentKeyV1(PATH, "one"));
    await settle();
    expect(followed).toBeGreaterThanOrEqual(2);
    expect(b.follows(browserDocumentKeyV1(PATH, "one"), "b")).toBe(false);
    expect(shared.messages.filter((message) => message.kind === "writer" && message.client === "b" && message.writer)).toHaveLength(1);
  });
});

test("a bounded confirmed backup is removed only unchanged and unlocked", async () => {
  const cases: {name:string;original:string;replacement:string;held:boolean;removed:boolean}[] = await import("./safe-removal.json").then((value)=>value.default);
  const schema = await import("../🧬️schema/safe-removal.schema.json").then((value)=>value.default);
  expect(new Ajv({ strict: false }).compile(schema)(cases)).toBe(true);
  using oracle = new Database(":memory:");
  const allowed = oracle.query<{ok:number},[string,string,number]>("select (?1 = ?2 and ?3 = 0) as ok");
  for(const row of cases) {
    const store=memory(), shared=origin();
    const a=browserFolderV1({records:store.records,locks:shared.locks,channel:shared.channel("a"),now:()=>1});
    const b=browserFolderV1({records:store.records,locks:shared.locks,channel:shared.channel("b"),now:()=>1});
    const key=browserDocumentKeyV1(PATH,"confirmed");
    await a.request(url("confirmed"),{method:"PUT",body:new TextEncoder().encode(row.original).buffer},"a");
    const snapshot=await b.captureSavedCopy(key); expect(snapshot,row.name).not.toBeNull();
    if(row.replacement!==row.original) await a.request(url("confirmed"),{method:"PUT",body:new TextEncoder().encode(row.replacement).buffer},"a");
    if(!row.held) { a.release(key); await settle(); }
    expect(await b.removeSavedCopy(snapshot!),row.name).toBe(row.removed);
    expect(Boolean(allowed.get(row.original,row.replacement,Number(row.held))?.ok),row.name).toBe(row.removed);
    expect(store.archives.has(key),row.name).toBe(!row.removed);
    a.release(key);
  }
});


test("fresh folder admission protects collisions, cancellation and exact receipt compensation", async () => {
  const store = memory(), shared = origin();
  const folder = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("admit"), now: () => 1 });
  const bytes = Uint8Array.of(1, 2, 3), signal = new AbortController().signal;
  const receipt = await folder.admitFresh(PATH, "fresh", bytes, signal, async () => {});
  expect(receipt).not.toBeNull();
  expect(await folder.admitFresh(PATH, "fresh", Uint8Array.of(9), signal, async () => {})).toBeNull();
  expect(await folder.read(browserDocumentKeyV1(PATH, "fresh"))).toEqual(bytes);
  await store.records.commit({ ...receipt!.head, generation: "replacement" }, bytes);
  expect(await folder.removeFresh(receipt!)).toBe(false);
  expect(await folder.read(receipt!.head.key)).toEqual(bytes);
  const removable = await folder.admitFresh(PATH, "removable", bytes, signal, async () => {});
  expect(await folder.removeFresh(removable!)).toBe(true);
  expect(await folder.read(browserDocumentKeyV1(PATH, "removable"))).toBeUndefined();
  const cancelled = new AbortController(); cancelled.abort();
  await expect(folder.admitFresh(PATH, "cancelled", bytes, cancelled.signal, async () => {})).rejects.toThrow();
  expect(await folder.read(browserDocumentKeyV1(PATH, "cancelled"))).toBeUndefined();
  await expect(folder.admitFresh(PATH, "refused", bytes, signal, async () => { throw new Error("source changed"); })).rejects.toThrow("source changed");
  expect(await folder.read(browserDocumentKeyV1(PATH, "refused"))).toBeUndefined();
  let calls = 0;
  await expect(folder.admitFresh(PATH, "changed", bytes, signal, async () => { if (++calls === 2) throw new Error("source changed"); })).rejects.toThrow("source changed");
  expect(await folder.read(browserDocumentKeyV1(PATH, "changed"))).toBeUndefined();
  const unlocked = browserFolderV1({ records: store.records, locks: undefined, channel: shared.channel("unlocked"), now: () => 1 });
  expect(await unlocked.admitFresh(PATH, "other", bytes, signal, async () => {})).toBeNull();
});


test("fresh admission compensates cancellation after commit and refuses another writer", async () => {
  const store = memory(), shared = origin(), cancelled = new AbortController();
  const records = { ...store.records, commitIfAbsent: async (head: BrowserDocumentHeadV1, archive: Uint8Array) => {
    const result = await store.records.commitIfAbsent!(head, archive); cancelled.abort(); return result;
  } };
  const folder = browserFolderV1({ records, locks: shared.locks, channel: shared.channel("admit"), now: () => 1 });
  await expect(folder.admitFresh(PATH, "cancelled-after-write", Uint8Array.of(1), cancelled.signal, async () => {})).rejects.toThrow();
  expect(await folder.read(browserDocumentKeyV1(PATH, "cancelled-after-write"))).toBeUndefined();
  const other = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("other"), now: () => 1 });
  expect((await other.request(url("held"), { method: "PUT", body: Uint8Array.of(4).buffer }, "other")).status).toBe(200);
  expect(await folder.admitFresh(PATH, "held", Uint8Array.of(7), new AbortController().signal, async () => {})).toBeNull();
  expect(await folder.read(browserDocumentKeyV1(PATH, "held"))).toEqual(Uint8Array.of(4));
  other.release(browserDocumentKeyV1(PATH, "held"));
});


test("pending fresh publication survives until its exact generation is completed", async () => {
  const store = memory(), shared = origin();
  const folder = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("pending"), now: () => 1 });
  const receipt = await folder.admitFresh(PATH, "pending", Uint8Array.of(1), new AbortController().signal, async () => {}, "catalog-metadata");
  expect(receipt).not.toBeNull();
  const prepared = { ...receipt!.head, key: browserDocumentKeyV1(PATH, "prepared"), documentId: "prepared", generation: "prepared-generation", publicationState: "prepared" as const };
  await store.records.commit(prepared, Uint8Array.of(3));
  expect(await Array.fromAsync(folder.pendingPublications(BROWSER_DATA_DIR + "/os"))).toEqual([receipt!.head]);
  expect(await folder.pendingPublication(PATH, "pending")).toEqual(receipt!.head);
  expect(await folder.pendingPublication(PATH, "prepared")).toBeNull();
  expect(await folder.pendingPublication(PATH + "/other", "pending")).toBeNull();
  expect((await folder.request(url("prepared"), { method: "PUT", body: Uint8Array.of(2).buffer }, "client")).status).toBe(423);
  expect((await folder.request(url("pending"), undefined, "client")).status).toBe(423);
  expect((await folder.request(url("pending"), { method: "PUT", body: Uint8Array.of(2).buffer }, "client")).status).toBe(423);
  folder.release(receipt!.head.key);
  expect(await folder.completePublication({ head: { ...receipt!.head, generation: "other" } })).toBe(false);
  expect(await Array.fromAsync(folder.pendingPublications(PATH))).toEqual([receipt!.head]);
  expect(await folder.completePublication(receipt!)).toBe(true);
  expect(await Array.fromAsync(folder.pendingPublications(PATH))).toEqual([]);
  expect(await folder.pendingPublication(PATH, "pending")).toBeNull();
  expect((await folder.request(url("pending"), { method: "PUT", body: Uint8Array.of(2).buffer }, "client")).status).toBe(200);
  folder.release(receipt!.head.key);
});


test("pending publication wins over cancellation during its committed transition", async () => {
  const store = memory(), shared = origin(), cancelled = new AbortController();
  const records = { ...store.records, advancePublication: async (key: string, generation: string, payload: string, state: "prepared" | "pending") => {
    const advanced = await store.records.advancePublication!(key, generation, payload, state);
    if (state === "prepared") cancelled.abort();
    return advanced;
  } };
  const folder = browserFolderV1({ records, locks: shared.locks, channel: shared.channel("commit"), now: () => 1 });
  const receipt = await folder.admitFresh(PATH, "commit", Uint8Array.of(1), cancelled.signal, async () => {}, "catalog");
  expect(receipt?.head.publicationState).toBe("pending");
  expect(await Array.fromAsync(folder.pendingPublications(PATH))).toEqual([receipt!.head]);
});


test("prepared cleanup is paged, exact and skips active admissions and pending records", async () => {
  const store = memory(), shared = origin();
  const folder = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("cleanup"), now: () => 1 });
  const archive = Uint8Array.of(1), signal = new AbortController().signal;
  const old = { key: browserDocumentKeyV1(PATH, "old"), path: PATH, documentId: "old", format: BROWSER_DOCUMENT_FORMAT, bytes: 1, savedAtMs: 1, generation: "old-generation", pendingPublication: "catalog", publicationState: "prepared" as const };
  await store.records.commit(old, archive);
  const pending = await folder.admitFresh(PATH, "pending-cleanup", archive, signal, async () => {}, "catalog");
  let release!: () => void, entered!: () => void, checks = 0;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const barrier = new Promise<void>(resolve => { release = resolve; });
  const other = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("other-active"), now: () => 1 });
  const active = other.admitFresh(PATH, "active", archive, signal, async () => { if (++checks === 2) { entered(); await barrier; } }, "catalog");
  await started;
  let cursor: string | null = null, examined = 0, removed = 0;
  do {
    const page = await folder.cleanupPrepared(BROWSER_DATA_DIR + "/os", cursor, 1, signal);
    expect(page.examined).toBeLessThanOrEqual(1);
    cursor = page.next; examined += page.examined; removed += page.removed;
  } while (cursor !== null);
  expect(examined).toBe(3);
  expect(removed).toBe(1);
  expect(await folder.read(old.key)).toBeUndefined();
  expect(await folder.read(pending!.head.key)).toEqual(archive);
  release();
  expect((await active)?.head.publicationState).toBe("pending");
});


test("prepared cleanup refuses a generation changed after enumeration", async () => {
  const store = memory(), shared = origin();
  const old = { key: browserDocumentKeyV1(PATH, "replaced"), path: PATH, documentId: "replaced", format: BROWSER_DOCUMENT_FORMAT, bytes: 1, savedAtMs: 1, generation: "first", pendingPublication: "catalog", publicationState: "prepared" as const };
  await store.records.commit(old, Uint8Array.of(1));
  const records = {
    ...store.records,
    headPage: async (prefix: string, after: string | null, limit: number) => {
      const page = await store.records.headPage!(prefix, after, limit);
      await store.records.commit({ ...old, generation: "second" }, Uint8Array.of(1));
      return page;
    },
    archive: async () => { throw new Error("A replaced generation must not be read"); },
  };
  const folder = browserFolderV1({ records, locks: shared.locks, channel: shared.channel("replace"), now: () => 1 });
  const result = await folder.cleanupPrepared(PATH, null, 8, new AbortController().signal);
  expect(result.removed).toBe(0);
  expect((await store.records.head(old.key))?.generation).toBe("second");
});


test("a pending marker appearing during a claim does not retain the refused client", async () => {
  const store = memory(), shared = origin();
  const writer = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("writer"), now: () => 1 });
  const receipt = await writer.admitFresh(PATH, "claim-race", Uint8Array.of(1), new AbortController().signal, async () => {}, "catalog");
  let first = true;
  const records = { ...store.records, head: async (key: string) => { if (first) { first = false; return undefined; } return store.records.head(key); } };
  const reader = browserFolderV1({ records, locks: shared.locks, channel: shared.channel("reader"), now: () => 1 });
  expect((await reader.request(url("claim-race"), undefined, "refused")).status).toBe(423);
  expect(await reader.completePublication(receipt!)).toBe(true);
});

test("recovery scans bounded pages in folder order and can stop between heads", async () => {
  const store = memory(), shared = origin();
  let examined = 0;
  let pages = 0;
  const records = {
    ...store.records,
    heads: async () => { throw new Error("Recovery must not read all document heads"); },
    headPage: async (prefix: string, after: string | null, limit: number) => {
      const page = await store.records.headPage!(prefix, after, limit);
      expect(limit).toBeLessThanOrEqual(32);
      examined += page.length;
      pages++;
      return page;
    },
  };
  const folder = browserFolderV1({ records, locks: shared.locks, channel: shared.channel("scope"), now: () => 1 });
  for (let index = 0; index < 75; index++) {
    const path = index < 65 ? PATH + "/scope" : index < 70 ? PATH + "-sibling" : BROWSER_DATA_DIR + "/unrelated";
    const documentId = String(index).padStart(2, "0");
    const head = { path, documentId, key: browserDocumentKeyV1(path, documentId), format: BROWSER_DOCUMENT_FORMAT, savedAtMs: 1, bytes: 1 };
    const pending = index === 0 || index === 32 || index === 64 || index >= 65;
    await records.commit(pending ? { ...head, generation: documentId, pendingPublication: "catalog", publicationState: "pending" } : head, Uint8Array.of(1));
  }
  expect((await Array.fromAsync(folder.pendingPublications(PATH))).map(head => head.documentId)).toEqual(["00", "32", "64"]);
  expect(examined).toBe(70);
  expect(pages).toBe(3);
  const controller = new AbortController();
  const iterator = folder.pendingPublications(PATH, controller.signal);
  expect((await iterator.next()).value).toMatchObject({ documentId: "00" });
  controller.abort();
  await expect(iterator.next()).rejects.toThrow("abort");
  expect(pages).toBe(4);
});


test("publication serializes concurrent callers and replays its exact completed generation", async () => {
  const store = memory(), shared = origin();
  const first = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("publisher-a"), now: () => 1 });
  const second = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("publisher-b"), now: () => 1 });
  const receipt = (await first.admitFresh(PATH, "published", Uint8Array.of(1), new AbortController().signal, async () => {}, "catalog"))!;
  expect(await first.removeFresh(receipt)).toBe(false);
  expect(await first.remove(receipt.head.key)).toBe(false);
  let release!: () => void, entered!: () => void, calls = 0;
  const started = new Promise<void>(resolve => { entered = resolve; }), gate = new Promise<void>(resolve => { release = resolve; });
  const publish = async () => { calls++; entered(); await gate; return true; };
  const a = first.publishPending(PATH, "published", receipt.head.generation!, publish);
  await started;
  const b = second.publishPending(PATH, "published", receipt.head.generation!, publish);
  const controller = new AbortController();
  const cancelled = second.publishPending(PATH, "published", receipt.head.generation!, publish, controller.signal);
  controller.abort();
  expect(await cancelled).toBe(false);
  release();
  expect(await a).toBe(true); expect(await b).toBe(true); expect(calls).toBe(1);
  expect((await store.records.head(receipt.head.key))?.publicationState).toBe("published");
  expect(await first.publishPending(PATH, "published", "foreign", publish)).toBe(false);
  expect((await first.request(url("published"), { method: "PUT", body: Uint8Array.of(2).buffer }, "client")).status).toBe(200);
  first.release(receipt.head.key);
  expect(await second.publishPending(PATH, "published", receipt.head.generation!, publish)).toBe(true);
  expect(calls).toBe(1);
});

test("publication rejects a generic generation and does not complete an unacknowledged callback", async () => {
  const store = memory(), shared = origin();
  const folder = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("publisher"), now: () => 1 });
  const generic = { key: browserDocumentKeyV1(PATH, "generic"), path: PATH, documentId: "generic", format: BROWSER_DOCUMENT_FORMAT, bytes: 1, savedAtMs: 1, generation: "g" };
  await store.records.commit(generic, Uint8Array.of(1));
  expect(await folder.publishPending(PATH, "generic", "g", async () => { throw new Error("must not publish"); })).toBe(false);
  await store.records.commit({ ...generic, format: BROWSER_DOCUMENT_FORMAT + 1, publicationState: "published" }, Uint8Array.of(1));
  expect(await folder.publishPending(PATH, "generic", "g", async () => { throw new Error("must not publish"); })).toBe(false);
  const receipt = (await folder.admitFresh(PATH, "pending-false", Uint8Array.of(1), new AbortController().signal, async () => {}, "catalog"))!;
  expect(await folder.publishPending(PATH, "pending-false", receipt.head.generation!, async () => false)).toBe(false);
  expect((await store.records.head(receipt.head.key))?.publicationState).toBe("pending");
});


test("publication recognizes an exact completion that wins during its callback", async () => {
  const store = memory(), shared = origin();
  const a = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("a"), now: () => 1 });
  const b = browserFolderV1({ records: store.records, locks: shared.locks, channel: shared.channel("b"), now: () => 1 });
  const receipt = (await a.admitFresh(PATH, "completed-elsewhere", Uint8Array.of(1), new AbortController().signal, async () => {}, "catalog"))!;
  expect(await a.publishPending(PATH, "completed-elsewhere", receipt.head.generation!, async () => b.completePublication(receipt))).toBe(true);
});
