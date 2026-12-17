/** 🗄️ Dumps IndexedDB, OPFS and localStorage keys of the Layout page before and after a reload (storage forensics for the reload-persistence ticket). */
import { chromium } from "playwright";
const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const page = await context.newPage();
page.on("console", (m) => { const t = m.text(); if (/persist|store|reload|restor|replay|opfs|genesis|birth|document/i.test(t)) console.log("[console]", t.slice(0, 300)); });
const ready = async () => { for (let i = 0; i < 240; i++) { await page.waitForTimeout(1000); if (await page.evaluate(() => document.documentElement.getAttribute("data-semio-os-ready")).catch(() => null) === "layout") return i; } return -1; };
const dump = () => page.evaluate(async () => {
  const out = { idb: [], ls: (() => { try { return Object.keys(localStorage); } catch { return "denied"; } })(), opfs: [] };
  for (const d of (await indexedDB.databases?.()) ?? []) {
    const db = await new Promise((res, rej) => { const r = indexedDB.open(d.name); r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); });
    const stores = {};
    for (const s of db.objectStoreNames) stores[s] = await new Promise((res) => { const q = db.transaction(s).objectStore(s).count(); q.onsuccess = () => res(q.result); q.onerror = () => res(-1); });
    out.idb.push({ name: d.name, stores }); db.close();
  }
  const walk = async (dir, path) => { for await (const [name, h] of dir.entries()) { if (h.kind === "directory") await walk(h, `${path}${name}/`); else out.opfs.push(`${path}${name} ${(await h.getFile()).size}`); } };
  try { await walk(await navigator.storage.getDirectory(), "/"); } catch (e) { out.opfsError = String(e); }
  return out;
});
page.on("request", (r) => { if (/backbone|folder|archive|stream|data/i.test(r.url()) && !/\.(ts|tsx|js|wasm|css)(\?|$)/.test(r.url())) console.log("[req]", r.method(), r.url().slice(0, 200)); });
await page.goto(url, { waitUntil: "domcontentloaded" });
console.log("ready after", await ready());
console.log(JSON.stringify(await dump(), null, 1).slice(0, 4000));
await page.reload({ waitUntil: "domcontentloaded" });
console.log("ready2 after", await ready());
console.log(JSON.stringify(await dump(), null, 1).slice(0, 4000));
await browser.close();
