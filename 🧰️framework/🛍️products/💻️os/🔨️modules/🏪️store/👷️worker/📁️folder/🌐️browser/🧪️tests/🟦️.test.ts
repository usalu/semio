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
