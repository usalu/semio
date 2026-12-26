import pathlib,difflib,sys,json,shutil
T=pathlib.Path(sys.argv[1]); W=pathlib.Path('/private/tmp/claude-501/s/410251243752/scratchpad/routes'); shutil.rmtree(W,ignore_errors=True); W.mkdir()
old=(T/'site/routes.js').read_text(encoding='utf-8'); new=old
def once(a,b):
    global new
    assert new.count(a)==1,(a[:70],new.count(a)); new=new.replace(a,b)
once('body({ get, put: (name, key, value) => store(name).put(value, key), refuse:','const keys = (name, prefix) => new Promise((ready) => { store(name).getAllKeys(IDBKeyRange.bound(prefix, `${prefix}\\uffff`)).onsuccess = (event) => ready(event.target.result); });\n      body({ get, keys, put: (name, key, value) => store(name).put(value, key), remove: (name, key) => store(name).delete(key), refuse:')
once('/** 💾️ `/semio-backbone`:','''/** 📖️ Documents this page or worker read and has not yet kept a copy of: its first save shows that what it read did open. */
const opening = new Map();

/** 🟰️ Whether two archives hold the same bytes. */
const same = (left, right) => left.byteLength === right.byteLength && new Uint8Array(left).every((byte, index) => byte === new Uint8Array(right)[index]);

/** 🛟️ Keeps the archive a save replaces as `previous`, and the one the last session opened as `opened`: a save that cannot
 * be opened later never leaves the document without an earlier one. */
async function keepReplaced({ get, put }, key, next) {
  const current = await get("documents", key);
  if (!current || same(current, next)) return;
  put("documents", `${key}\\nprevious`, current);
  if (opening.get(key) === "read") {
    put("documents", `${key}\\nopened`, current);
    opening.set(key, "kept");
  }
}

/** 🗄️ `/semio-backbone/set-aside`: `POST` moves an archive that does not open aside, never deleting it, and puts the newest
 * other one in its place; `GET` returns the archive set aside last. */
async function setAside(request, key) {
  if (request.method === "GET") {
    const found = await transact("readonly", async ({ get, keys }) => {
      const last = (await keys("documents", `${key}\\naside\\n`)).at(-1);
      return { body: last === undefined ? undefined : await get("documents", last) };
    });
    return found.body ? bytes(found.body, "application/octet-stream") : empty(204);
  }
  if (request.method !== "POST") return empty(405);
  const done = await transact("readwrite", async ({ get, put, remove }) => {
    const current = await get("documents", key);
    if (!current) return { restored: false, aside: false };
    put("documents", `${key}\\naside\\n${String(Date.now()).padStart(15, "0")}`, current);
    for (const generation of ["previous", "opened"]) {
      const earlier = await get("documents", `${key}\\n${generation}`);
      if (!earlier || same(earlier, current)) continue;
      put("documents", key, earlier);
      remove("documents", `${key}\\n${generation}`);
      return { restored: true, aside: true };
    }
    remove("documents", key);
    return { restored: false, aside: true };
  });
  return json(200, done);
}

/** 💾️ `/semio-backbone`:''')
once('  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/")','  if (url.pathname === "/semio-backbone/set-aside") return setAside(request, key);\n  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/")')
once('  if (action === null && request.method === "GET") {\n','  if (action === null && request.method === "GET") {\n    if (!opening.has(key)) opening.set(key, "read");\n')
once('      put("documents", key, body);\n      await stamp(store, key);','      await keepReplaced(store, key, body);\n      put("documents", key, body);\n      await stamp(store, key);')
(W/'routes.js').write_text(new,encoding='utf-8')
cases={"steps":[
 {"do":"PUT","body":"one"},{"do":"GET","read":"one"},{"do":"PUT","body":"two"},{"do":"PUT","body":"broken"},{"do":"GET","read":"broken"},
 {"do":"ASIDE","restored":True},{"do":"GET","read":"two"},{"do":"ASIDE_GET","read":"broken"},
 {"do":"PUT","body":"three"},{"do":"PUT","body":"broken again"},{"do":"ASIDE","restored":True},{"do":"GET","read":"three"},
 {"do":"ASIDE","restored":True},{"do":"GET","read":"one"},{"do":"ASIDE","restored":False},{"do":"GET","read":None}]}
(W/'routes-recovery-cases.json').write_text(json.dumps(cases)+"\n",encoding='utf-8')
(W/'routes-recovery.test.ts').write_text('''/** 🛟️ A save that cannot be opened is set aside and an earlier one takes its place; nothing is deleted. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import cases from "./routes-recovery-cases.json";

const stores = new Map<string, Map<string, unknown>>();
(globalThis as any).IDBKeyRange = { bound: (from: string, to: string) => ({ from, to }) };
(globalThis as any).indexedDB = { open: () => {
  const request: any = {};
  queueMicrotask(() => {
    request.result = { close() {}, objectStoreNames: { contains: (name: string) => stores.has(name) }, createObjectStore: (name: string) => stores.set(name, new Map()), transaction: () => {
      const transaction: any = {};
      const answer = (result: unknown) => { const pending: any = {}; queueMicrotask(() => pending.onsuccess?.({ target: { result } })); return pending; };
      transaction.objectStore = (name: string) => {
        if (!stores.has(name)) stores.set(name, new Map());
        const rows = stores.get(name)!;
        return { get: (key: string) => answer(rows.get(key)), put: (value: unknown, key: string) => rows.set(key, value), delete: (key: string) => rows.delete(key), getAllKeys: (range: { from: string; to: string }) => answer([...rows.keys()].filter((key) => key >= range.from && key <= range.to).sort()) };
      };
      setTimeout(() => transaction.oncomplete(), 1);
      return transaction;
    } };
    request.onsuccess();
  });
  return request;
} };
(globalThis as any).location = new URL("https://example.test/");
new Function(readFileSync(join(import.meta.dirname, "routes.js"), "utf8").replace("/*SITE*/null", '{ "files": [] }'))();

test("a broken save gives way to an earlier one and stays stored", async () => {
  const address = "/semio-backbone?uri=folder%3A%2F%2Fa&documentId=d";
  for (const step of cases.steps as any[]) {
    if (step.do === "PUT") expect((await fetch(address, { method: "PUT", body: step.body })).status).toBe(200);
    else if (step.do === "ASIDE") expect((await (await fetch(address.replace("backbone", "backbone/set-aside"), { method: "POST" })).json()).restored).toBe(step.restored);
    else {
      const reply = await fetch(step.do === "GET" ? address : address.replace("backbone", "backbone/set-aside"));
      expect(reply.status === 204 ? null : await reply.text()).toBe(step.read);
    }
    await new Promise((done) => setTimeout(done, 3));
  }
});
''',encoding='utf-8')
rel='site/routes.js'
diff=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel))
for n in ('routes-recovery-cases.json','routes-recovery.test.ts'):
    diff+=''.join(difflib.unified_diff([], (W/n).read_text(encoding='utf-8').splitlines(True),'/dev/null','b/site/'+n))
(T/'site-routes-keep-earlier-copy.patch').write_text(diff,encoding='utf-8')
print('ok')
