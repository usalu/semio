/** 📂️ Opens a saved browser profile and reports how it loads. usage: reopen-run.mjs <url of the origin it was saved on> <COPY of the profile> <screenshot> */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
const [url, dir, shot] = process.argv.slice(2);
const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"], viewport: { width: 1400, height: 900 } });
const page = await context.newPage();
const logs = [];
const t0 = Date.now(); page.on("console", m => { if ((m.type() === "error" || m.type() === "warning" || /incomplete|not opened|read-back|record progress|Retiring/.test(m.text())) && !/^    at/.test(m.text())) logs.push(Math.round((Date.now() - t0) / 1000) + "s " + m.type() + " " + m.text().slice(0, 900)); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
await page.goto(url);
const head = () => page.evaluate(async () => { const db = await new Promise(r => { const o = indexedDB.open("semio-browser-documents"); o.onsuccess = () => r(o.result); }); const heads = await new Promise(r => { const q = db.transaction("heads").objectStore("heads").getAll(); q.onsuccess = () => r(q.result); }); db.close(); return heads.map(h => h.documentId.slice(0, 8) + " " + h.bytes + "B").join("; "); });
const state = () => page.evaluate(() => ({ shape: JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host")?.dataset.instancesJson ?? "null")?.length ?? null, gate: document.querySelector("[data-semio-document-opening]")?.innerText.replace(/\n/g, " ") ?? null, band: document.querySelector("[data-semio-browser-documents] [role=status]")?.textContent ?? null }));
let last = "";
for (let t = 0; t <= 90; t += 1) { const s = JSON.stringify(await state().catch(() => null)); if (s !== last) { console.log(t + "s", s); last = s; } await sleep(1000); if (/could not|nicht vollst/.test(s) && t > 10) break; if (/"shape":(\d+)/.exec(s)?.[1] > 15 && !/"gate":"Opening/.test(s)) break; }
console.log("store", await head());
await page.screenshot({ path: shot });
console.log([...new Set(logs)].slice(0, 10).join("\n"));
await context.close();
