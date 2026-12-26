import pathlib,difflib,sys,json,shutil
T=pathlib.Path(sys.argv[1]); W=pathlib.Path('/private/tmp/claude-501/s/410251243752/scratchpad/routes'); shutil.rmtree(W,ignore_errors=True); W.mkdir()
old=(T/'site/routes.js').read_text(encoding='utf-8'); new=old
def once(a,b):
    global new
    assert new.count(a)==1,(a[:70],new.count(a)); new=new.replace(a,b)
once('''      body({ get, put: (name, key, value) => store(name).put(value, key), refuse: (status) => { answer = { status }; transaction.abort(); } }).then((value) => { if (value !== undefined) answer = value; });''','''      body({ get, put: (name, key, value) => store(name).put(value, key), remove: (name, key) => store(name).delete(key), refuse: (status) => { answer = { status }; transaction.abort(); } })
        .then((value) => { if (value !== undefined) answer = value; }, (error) => { answer = error; transaction.abort(); });''')
once('/** 💾️ `/semio-backbone`:','''/* 🛟️ A document is up to three copies: `newest`, `previous` and `opened`, the last one known to have opened. `record`
 * names them and holds the `attempting` mark a load leaves until it succeeds; copies that failed stay in `aside`. */
const EARLIER = ["previous", "opened"];
const recordKey = (key) => `${key}\\nrecord`;
const copyKey = (key, id) => `${key}\\ncopy\\n${id}`;
const emptyRecord = () => ({ serial: 0, newest: null, previous: null, opened: null, attempting: null, aside: [], restored: null });
const recordOf = async (get, key) => (await get("meta", recordKey(key))) ?? emptyRecord();
/** 🟰️ Whether two archives hold the same bytes. */
const same = (left, right) => left.byteLength === right.byteLength && new Uint8Array(left).every((byte, index) => byte === new Uint8Array(right)[index]);

/** 🧹️ Stores the record and drops every copy it no longer names. */
function keep({ put, remove }, key, before, after) {
  const named = (record) => [record.newest, record.previous, record.opened, ...record.aside];
  for (const id of named(before)) if (id !== null && !named(after).includes(id)) remove("documents", copyKey(key, id));
  put("meta", recordKey(key), after);
}

/** ⬇️ Sets the newest copy aside and puts the newest other one in its place. */
function stepDown(record) {
  if (record.newest === null) return record;
  const aside = [...record.aside, record.newest];
  const next = EARLIER.map((name) => record[name]).find((id) => id !== null && !aside.includes(id)) ?? null;
  const without = (id) => (id === next || aside.includes(id) ? null : id);
  return { ...record, aside, newest: next, previous: without(record.previous), opened: record.opened === record.newest ? null : record.opened, attempting: null };
}

/** 💽️ Writes a new newest copy in one transaction; `dropPrevious` makes room by giving up the middle copy first. */
async function save(key, body, dropPrevious) {
  return transact("readwrite", async (store) => {
    const { get, put, refuse } = store;
    const owner = await get("owners", key);
    if (owner?.state === "reserved" || owner?.state === "published") return refuse(409);
    if (owner?.state === "retired") put("owners", key, { epoch: owner.epoch, state: "generic" });
    const record = await recordOf(get, key);
    const current = record.newest === null ? undefined : (await get("documents", copyKey(key, record.newest)))?.body;
    await stamp(store, key);
    if (current && same(current, body)) return { status: 200 };
    const id = record.serial + 1;
    const previous = record.newest ?? record.previous;
    put("documents", copyKey(key, id), { body, savedAt: Date.now() });
    keep(store, key, record, { ...record, serial: id, newest: id, previous: dropPrevious && previous !== record.opened ? null : previous, attempting: null });
    return { status: 200 };
  });
}

/** 📖️ The newest copy. With `open`, a mark left by a load that never confirmed first steps down to an earlier copy. */
async function load(key, open) {
  return transact(open ? "readwrite" : "readonly", async (store) => {
    const { get } = store;
    const before = await recordOf(get, key);
    let record = before;
    if (open) {
      if (record.attempting !== null && record.attempting === record.newest) record = { ...stepDown(record), restored: true };
      else record = { ...record, restored: false };
      record = { ...record, attempting: record.newest };
      keep(store, key, before, record);
    }
    const copy = record.newest === null ? undefined : await get("documents", copyKey(key, record.newest));
    return { body: copy?.body, restoredFrom: open && record.restored ? copy?.savedAt : undefined };
  });
}

/** 🗄️ `/semio-backbone/opened` confirms the load; `/semio-backbone/set-aside` reports a failed one (`POST`) or returns the
 * copy set aside last (`GET`). */
async function recovery(request, key, action) {
  if (action === "opened" && request.method === "POST") {
    await transact("readwrite", async (store) => {
      const before = await recordOf(store.get, key);
      keep(store, key, before, { ...before, opened: before.newest, attempting: null, restored: false });
    });
    return empty(204);
  }
  if (action === "set-aside" && request.method === "POST") {
    const done = await transact("readwrite", async (store) => {
      const before = await recordOf(store.get, key);
      const after = stepDown(before);
      keep(store, key, before, after);
      return { restored: before.newest !== null && after.newest !== null };
    });
    return json(200, done);
  }
  if (action === "set-aside" && request.method === "GET") {
    const found = await transact("readonly", async ({ get }) => {
      const last = (await recordOf(get, key)).aside.at(-1);
      return { body: last === undefined ? undefined : (await get("documents", copyKey(key, last)))?.body };
    });
    return found.body ? bytes(found.body, "application/octet-stream") : empty(204);
  }
  return empty(405);
}

/** 💾️ `/semio-backbone`:''')
once('  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/")','  if (url.pathname === "/semio-backbone/opened" || url.pathname === "/semio-backbone/set-aside") return recovery(request, key, url.pathname.slice("/semio-backbone/".length));\n  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/")')
i=new.index('    const found = await transact("readonly", async ({ get }) => {\n      const owner = await get("owners", key);'); j=new.index('  const body = await request.arrayBuffer();',i)
new=new[:i]+'''    const owned = await transact("readonly", async ({ get }) => {
      const owner = await get("owners", key);
      return owner && owner.state !== "generic" ? { body: owner.state === "published" ? owner.archive : undefined } : {};
    });
    if ("body" in owned) return owned.body ? bytes(owned.body, "application/octet-stream") : empty(204);
    const found = await load(key, url.searchParams.get("intent") === "open");
    if (!found.body) return empty(204);
    const reply = bytes(found.body, "application/octet-stream");
    if (found.restoredFrom !== undefined) reply.headers.set("x-semio-restored-from", String(found.restoredFrom));
    return reply;
  }
'''+new[j:]
i=new.index('  if (action === null && request.method === "PUT") {'); j=new.index('  if (action === "reserve" && request.method === "POST") {')
new=new[:i]+'''  if (action === null && request.method === "PUT") {
    const answer = (done) => (done.status === 200 ? bytes(new Uint8Array(), "application/octet-stream") : empty(done.status));
    const refused = (error) => (error?.status ? error : Promise.reject(error));
    try {
      return answer(await save(key, body, false).catch(refused));
    } catch (error) {
      if (error?.name !== "QuotaExceededError") throw error;
      const reply = answer(await save(key, body, true).catch(refused));
      reply.headers.set("x-semio-storage", "dropped-previous");
      return reply;
    }
  }
'''+new[j:]
(W/'routes.js').write_text(new,encoding='utf-8')
S=lambda do,**k:{"do":do,**k}
laws=[
 {"name":"a damaged newest copy gives way to the one before","steps":[S("PUT",body="a"),S("PUT",body="b"),S("ASIDE",restored=True),S("GET",read="a"),S("ASIDE_GET",read="b")]},
 {"name":"two damaged saves in a row still leave the copy that opened","steps":[S("PUT",body="a"),S("OPEN",read="a"),S("OPENED"),S("PUT",body="b"),S("PUT",body="c"),S("ASIDE",restored=True),S("GET",read="b"),S("ASIDE",restored=True),S("GET",read="a")]},
 {"name":"a load that never confirms steps down at the next start","steps":[S("PUT",body="a"),S("OPEN",read="a"),S("OPENED"),S("PUT",body="b"),S("OPEN",read="b"),S("OPEN",read="a",restored=True),S("OPENED"),S("OPEN",read="a"),S("ASIDE_GET",read="b")]},
 {"name":"a confirmed load is opened again as it is","steps":[S("PUT",body="a"),S("OPEN",read="a"),S("OPENED"),S("OPEN",read="a")]},
 {"name":"full storage gives up the middle copy, never the one that opened","quota":2,"steps":[S("PUT",body="a"),S("OPEN",read="a"),S("OPENED"),S("PUT",body="b"),S("PUT",body="c",dropped=True),S("ASIDE",restored=True),S("GET",read="a")]},
 {"name":"nothing left is an empty document, with everything still set aside","steps":[S("PUT",body="a"),S("ASIDE",restored=False),S("GET",read=None),S("ASIDE_GET",read="a")]}]
(W/'routes-recovery-cases.json').write_text(json.dumps({"laws":laws})+"\n",encoding='utf-8')
(W/'routes-recovery.test.ts').write_text('''/** 🛟️ No save and no failed load can lose a document: earlier copies take over and failed ones stay stored. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import cases from "./routes-recovery-cases.json";

let stores = new Map<string, Map<string, unknown>>(), quota = Infinity;
(globalThis as any).indexedDB = { open: () => {
  const request: any = {};
  queueMicrotask(() => {
    request.result = { close() {}, objectStoreNames: { contains: () => true }, transaction: () => {
      const transaction: any = {}, writes: (() => void)[] = [], staged = new Map<string, unknown>();
      let ended = false;
      const answer = (result: unknown) => { const pending: any = {}; queueMicrotask(() => pending.onsuccess?.({ target: { result } })); return pending; };
      const rows = (name: string) => stores.get(name) ?? stores.set(name, new Map()).get(name)!;
      transaction.abort = () => { if (ended) return; ended = true; queueMicrotask(() => transaction.onabort()); };
      transaction.objectStore = (name: string) => ({
        get: (key: string) => answer(staged.has(name + key) ? staged.get(name + key) : rows(name).get(key)),
        put: (value: unknown, key: string) => {
          if (name === "documents" && !rows(name).has(key) && rows(name).size + 1 - writes.length * 0 > quota + pendingRemovals(staged, rows(name))) { transaction.error = Object.assign(new Error("full"), { name: "QuotaExceededError" }); transaction.abort(); return; }
          staged.set(name + key, value); writes.push(() => rows(name).set(key, value));
        },
        delete: (key: string) => { staged.set(name + key, undefined); writes.push(() => rows(name).delete(key)); },
      });
      setTimeout(() => { if (ended) return; ended = true; for (const write of writes) write(); transaction.oncomplete(); }, 2);
      return transaction;
    } };
    request.onsuccess();
  });
  return request;
} };
const pendingRemovals = (staged: Map<string, unknown>, rows: Map<string, unknown>) => [...rows.keys()].filter((key) => staged.has("documents" + key) && staged.get("documents" + key) === undefined).length;
(globalThis as any).location = new URL("https://example.test/");
new Function(readFileSync(join(import.meta.dirname, "routes.js"), "utf8").replace("/*SITE*/null", '{ "files": [] }'))();

test("earlier copies take over and failed ones stay stored", async () => {
  for (const law of cases.laws as any[]) {
    stores = new Map();
    quota = law.quota ?? Infinity;
    const address = (route: string, extra = "") => `/semio-backbone${route}?uri=folder%3A%2F%2Fa&documentId=d${extra}`;
    for (const [index, step] of (law.steps as any[]).entries()) {
      const where = `${law.name} #${index} ${step.do}`;
      if (step.do === "PUT") { const reply = await fetch(address(""), { method: "PUT", body: step.body }); expect([where, reply.status, reply.headers.get("x-semio-storage") !== null]).toEqual([where, 200, step.dropped === true]); }
      else if (step.do === "OPENED") expect((await fetch(address("/opened"), { method: "POST" })).status).toBe(204);
      else if (step.do === "ASIDE") expect([where, (await (await fetch(address("/set-aside"), { method: "POST" })).json()).restored]).toEqual([where, step.restored]);
      else {
        const reply = await fetch(step.do === "GET" ? address("") : step.do === "OPEN" ? address("", "&intent=open") : address("/set-aside"));
        expect([where, reply.status === 204 ? null : await reply.text(), reply.headers.get("x-semio-restored-from") !== null]).toEqual([where, step.read, step.restored === true]);
      }
    }
  }
});
''',encoding='utf-8')
rel='site/routes.js'
diff=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel))
for n in ('routes-recovery-cases.json','routes-recovery.test.ts'):
    diff+=''.join(difflib.unified_diff([], (W/n).read_text(encoding='utf-8').splitlines(True),'/dev/null','b/site/'+n))
(T/'site-routes-keep-earlier-copy.patch').write_text(diff,encoding='utf-8'); print('ok')
