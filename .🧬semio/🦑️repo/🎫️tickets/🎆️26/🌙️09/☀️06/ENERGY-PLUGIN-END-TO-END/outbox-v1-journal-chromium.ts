import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import fixture from "./outbox-v1-journal-visibility.fixture.json";
const root = resolve(import.meta.dirname, "../../../../../../..");
const source = await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js", "utf8");
assert.equal(createHash("sha256").update(source).digest("hex"), "e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
const start = source.indexOf("const E6=\"semio-outbox\""), end = source.indexOf("let O6;const ap=", start);
assert(start >= 0 && end > start);
const fragment = source.slice(start, end);
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("<!doctype html><title>Detached outbox IndexedDB gate</title>", {headers:{"content-type":"text/html"}}) });
let browser: any;
try {
  const { chromium } = await loadPlaywrightV1(root);
  browser = await chromium.launch({ headless: true, timeout: 15000 });
  const context = await browser.newContext(), page = await context.newPage();
  await page.goto(server.url.href);
  const outcome = await page.evaluate(async ({fragment, fixture}) => {
    const check = (condition: boolean, message: string) => { if (!condition) throw new Error(message); };
    const result = <T>(r: IDBRequest<T>) => new Promise<T>((resolve, reject) => { r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); });
    const done = (t: IDBTransaction) => new Promise<void>((resolve, reject) => {t.oncomplete = () => resolve(); t.onabort = () => reject(t.error);});
    const legacy = new Function(fragment + ";return R6;")(), box = legacy({factory: indexedDB});
    check(await box.count(fixture.scope.user) === 0, "fresh origin");
    const db = await result(indexedDB.open("semio-outbox", 1)), journal = {sequence: fixture.journalKey, ...fixture.journal};
    const tx = db.transaction("entries", "readwrite"), commit = done(tx); await result(tx.objectStore("entries").add(journal)); await commit;
    const inspect = async () => { const t = db.transaction("entries", "readonly"), finished = done(t), s = t.objectStore("entries");
      const [rows, entry, scope, user] = await Promise.all([result(s.getAll()), result(s.index("entry").getAll()), result(s.index("scope").getAll()), result(s.index("user").getAll())]); await finished; return {rows,entry,scope,user}; };
    const intact = (rows: any[]) => JSON.stringify(rows.find(row => row.sequence === fixture.journalKey)) === JSON.stringify(journal);
    let state = await inspect(); check(intact(state.rows) && state.entry.length === 0 && state.scope.length === 0 && state.user.length === 0, "journal excluded from all indexes");
    const a=box.writer(fixture.scope), b=box.writer(fixture.scope), c=box.writer(fixture.other);
    const edit = (id: string) => ({id,dependencies:[],payload:{exact:id}});
    try {
      a.append([edit(fixture.drafts[0]!) ]); b.append([edit(fixture.drafts[1]!) ]); c.append([edit(fixture.drafts[2]!) ]);
      await Promise.all([a.settled(),b.settled(),c.settled()]); state=await inspect();
      check(intact(state.rows), "journal after concurrent appends");
      check(JSON.stringify(state.rows.filter((row:any)=>typeof row.sequence === "number").map((row:any)=>row.sequence).sort()) === "[1,2,3]", "numeric generated keys");
      check(state.entry.length===3 && state.scope.length===3 && state.user.length===3, "draft indexes");
      check(await box.count(fixture.scope.user)===2 && await box.count(fixture.other.user)===1, "counts");
      const adopted=await b.adopt(); check(adopted.length===1 && adopted[0].id===fixture.drafts[0], "adoption");
      b.remove([fixture.drafts[0],fixture.journalKey]); await b.settled(); state=await inspect(); check(intact(state.rows), "remove preserves journal");
      check(await box.count(fixture.scope.user)===1, "count after remove");
      check(await box.clear(fixture.scope.user)===1 && await box.clear(fixture.other.user)===1, "scoped clear");
      state=await inspect(); check(state.rows.length===1 && intact(state.rows) && state.entry.length===0 && state.scope.length===0 && state.user.length===0, "clear preserves only journal");
      check(await box.clear(fixture.scope.user)===0, "repeat clear");
      return { checks: 12, numericKeys: [1,2,3], journalSurvived: true };
    } finally {await Promise.all([a.close(),b.close(),c.close()]); db.close();}
  }, {fragment, fixture});
  console.log(JSON.stringify({ engine: "chromium", version: browser.version(), isolatedOrigin: true, predecessorSha256: "e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0", ...outcome }));
  await context.close();
} finally { await browser?.close(); server.stop(true); }
