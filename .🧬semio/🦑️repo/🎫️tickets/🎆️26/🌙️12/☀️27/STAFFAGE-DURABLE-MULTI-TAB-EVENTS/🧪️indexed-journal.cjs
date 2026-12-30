const fs = require('node:fs');
const http = require('node:http');
const ts = require('typescript');
const { chromium, webkit } = require('playwright');
const path = '🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/💾️persistence/🗄️journal/🟦️.ts';
const js = ts.transpileModule(fs.readFileSync(path, 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText.replaceAll('export ', '') + '\nglobalThis.IndexedJournal = IndexedJournal; globalThis.JOURNAL_LIMIT = JOURNAL_LIMIT;';
const storePath = '🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts';
const source = fs.readFileSync(storePath, 'utf8').replace(/^import .*;\n/gm, '');
const stubs = 'const PLANAR_VIEWPOINTS=["elevation","front","plan"], STYLE_IDS=["realistic"], DEFAULT_CAMERA="isometric", isLanguage=(x)=>x==="en"||x==="de", isCameraPreset=(x)=>x==="isometric", useSyncExternalStore=()=>{};\n';
const storeJs = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText.replaceAll('export ', '') + '\nglobalThis.ArchiveStore = ArchiveStore; globalThis.browserStorage = browserStorage;';
const bundle = js + '\n' + stubs + storeJs;
const server = http.createServer((_req, res) => { res.writeHead(200, { 'content-type': 'text/html' }); res.end('<!doctype html><title>Journal</title>'); });
(async () => {
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const origin = `http://127.0.0.1:${server.address().port}`;
  try {
    for (const [name, engine] of [['chromium', chromium], ['webkit', webkit]]) {
      const browser = await engine.launch(name === "chromium" ? { channel: "chrome", headless: true } : { headless: true });
      try {
        const context = await browser.newContext();
        const page = await context.newPage();
        await page.goto(origin);
        await page.addScriptTag({ content: js });
        const result = await page.evaluate(async () => {
          const fold = (state, event) => { if (event.fail) throw new Error('forced'); return { count: state.count + event.amount }; };
          const a = new IndexedJournal('bounded-journal-test', fold), b = new IndexedJournal('bounded-journal-test', fold);
          const seed = { count: 0 };
          await Promise.all(Array.from({ length: 300 }, (_, i) => (i % 2 ? a : b).commit(seed, { amount: 1 })));
          let aborted = false; try { await a.commit(seed, { fail: true }); } catch { aborted = true; }
          const originalDelete = IDBObjectStore.prototype.delete;
          IDBObjectStore.prototype.delete = function (...args) { const result = originalDelete.apply(this, args); if (this.name === "events") this.transaction.abort(); return result; };
          let interrupted = false; try { await a.commit(seed, { amount: 1 }); } catch { interrupted = true; } finally { IDBObjectStore.prototype.delete = originalDelete; }
          const head = await b.read(seed);
          const db = await new Promise((resolve, reject) => { const r = indexedDB.open('bounded-journal-test', 1); r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); });
          const count = await new Promise((resolve, reject) => { const tx = db.transaction('events'); const r = tx.objectStore('events').count(); r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); });
          db.close();
          return { count, head, aborted, interrupted, limit: JOURNAL_LIMIT };
        });
        if (result.head.revision !== 300 || result.head.state.count !== 300 || result.count !== result.limit || !result.aborted || !result.interrupted) throw new Error(`${name}: ${JSON.stringify(result)}`);
        console.log(`${name}: 300 concurrent commits, ${result.count} retained, interrupted compaction rolled back`);
        const tabs = await Promise.all([context.newPage(), context.newPage()]);
        for (const tab of tabs) { await tab.goto(origin); await tab.addScriptTag({ content: bundle }); await tab.evaluate(() => { const host = browserStorage(); globalThis.archive = new ArchiveStore(host.area, ["dark-line"], host.durable); archive.watch(window); }); }
        await Promise.all(tabs.map((tab) => tab.waitForFunction(() => archive.mode === "durable")));
        await Promise.all(tabs.map((tab, k) => tab.evaluate((offset) => { for (let i = 0; i < 80; i++) archive.dispatch({ type: "favorite-added", asset: `asset-${offset}-${i}` }); }, k)));
        await Promise.all(tabs.map((tab) => tab.waitForFunction(() => archive.mode === "durable" && archive.getSnapshot().favorites.length === 160, null, { timeout: 30000 })));
        const fresh = await context.newPage(); await fresh.goto(origin); await fresh.addScriptTag({ content: bundle });
        await fresh.evaluate(() => { const host = browserStorage(); globalThis.archive = new ArchiveStore(host.area, ["dark-line"], host.durable); });
        await fresh.waitForFunction(() => archive.mode === "durable" && archive.getSnapshot().favorites.length === 160, null, { timeout: 30000 });
        const retained = await fresh.evaluate(async () => { const db = await new Promise((resolve, reject) => { const r = indexedDB.open('semio.staffage.v1', 1); r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); }); const count = await new Promise((resolve, reject) => { const r = db.transaction('events').objectStore('events').count(); r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); }); db.close(); return count; });
        if (retained !== 128) throw new Error(`${name}: retained ${retained}`);
        console.log(`${name}: two tabs converged after 160 edits and reload, ${retained} retained`);
        const offline = await context.newPage(); await offline.goto(origin); await offline.addScriptTag({ content: bundle });
        await offline.evaluate(() => { const host = browserStorage(), real = host.area.journal; globalThis.blocked = true; const journal = { read: (seed) => real.read(seed), commit: (seed, event) => blocked ? Promise.reject(new Error("unavailable")) : real.commit(seed, event) }; globalThis.archive = new ArchiveStore({ ...host.area, journal }, ["dark-line"], true); archive.watch(window); });
        await offline.waitForFunction(() => archive.mode === "durable");
        await offline.evaluate(() => archive.dispatch({ type: "favorite-added", asset: "offline-edit" }));
        await offline.waitForFunction(() => archive.mode === "volatile");
        await tabs[0].evaluate(() => { for (let i = 0; i < 150; i++) archive.dispatch({ type: "favorite-added", asset: `later-${i}` }); });
        await tabs[0].waitForFunction(() => archive.mode === "durable" && archive.getSnapshot().favorites.length === 310, null, { timeout: 30000 });
        await offline.evaluate(() => { blocked = false; archive.reload(); });
        await offline.waitForFunction(() => archive.mode === "durable" && archive.getSnapshot().favorites.length === 311, null, { timeout: 30000 });
        await fresh.evaluate(() => archive.reload());
        await fresh.waitForFunction(() => archive.mode === "durable" && archive.getSnapshot().favorites.includes("offline-edit") && archive.getSnapshot().favorites.length === 311, null, { timeout: 30000 });
        console.log(`${name}: volatile edit recovered after another tab compacted 150 newer events`);
        await context.close();
      } finally { await browser.close(); }
    }
  } finally { server.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
