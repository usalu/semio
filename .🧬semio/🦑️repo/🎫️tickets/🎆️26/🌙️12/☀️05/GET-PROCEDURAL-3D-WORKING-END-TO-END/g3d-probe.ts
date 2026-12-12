/** 🔬️ Loads the served app in headless Chromium and prints every console line of the page and its workers, failed requests and the node statuses after a wait; usage: bun g3d-probe.ts [example label] [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const [label = "", seconds = "40"] = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
const out: string[] = [];
const noise = /turn phase|guest linear|react-world-frame|receiving exit|plugin_exchange entry|typed-operation silent|more-work streak/;
const keep = process.env.PROBE_KEEP ? new RegExp(process.env.PROBE_KEEP) : null;
const note = (s: string) => { if (keep ? keep.test(s) : (!noise.test(s) || process.env.PROBE_ALL)) out.push(s.slice(0, process.env.PROBE_ALL ? 5000 : 1500)); };
page.on("console", m => { const t = m.text(); if (!/typed-operation slots|Download the React|vite\]|GL Driver/.test(t)) note("[page " + m.type() + "] " + t); });
page.on("pageerror", e => note("[pageerror] " + e.message));
page.on("worker", w => { note("[worker+] " + decodeURIComponent(w.url()).slice(-60)); w.on("console", m => note("[worker " + m.type() + "] " + m.text())); });
page.on("request", r => { const u = decodeURIComponent(r.url()); if (/wasm|extension-modules|playbook|plugin-modules/.test(u) && !/@fs/.test(u)) note("[req] " + u.replace("http://127.0.0.1:6018/", "").slice(-120)); });
page.on("requestfailed", r => note("[reqfail] " + r.url() + " " + r.failure()?.errorText));
page.on("response", r => { if (r.status() >= 400) note("[http " + r.status() + "] " + r.url()); });
page.on("websocket", ws => { note("[ws] " + ws.url()); const f = (d: string) => (e: { payload: string | Buffer }) => { const t = String(e.payload); if (/activation|extension|flow|plugin-modules/.test(t)) note("[ws " + d + "] " + t.slice(0, 260)); }; ws.on("framesent", f("tx")); ws.on("framereceived", f("rx")); });
if (process.env.PROBE_DIAG) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
if (label) { await page.locator("[role=combobox]").first().click(); await page.getByRole("option", { name: label }).click(); }
await page.locator("[id='framework.panel.artifact']").click();
const t0 = Date.now();
for (let i = 0; i < Number(seconds) / 5; i++) { await page.waitForTimeout(5000); const s = await page.$$eval("[role=treeitem]", els => els.filter(e => /nodes␟n:/.test(e.id)).map(e => e.textContent!.trim().replace(/ (Evaluated|Queued|Computing)$/, m => m[1])).join(",")); out.push("[t+" + Math.round((Date.now() - t0) / 1000) + "s] " + s); }
if (process.env.PROBE_EVAL) { const r = await page.evaluate(async (e) => { try { return String(await (new Function("return (async()=>{" + e + "})()"))()); } catch (x) { return "ERR " + String(x); } }, process.env.PROBE_EVAL); note("[eval] " + r); await page.waitForTimeout(Number(process.env.PROBE_AFTER ?? "15") * 1000); }
const st = await page.$$eval("[role=treeitem]", els => els.filter(e => /nodes␟n:/.test(e.id)).map(e => e.textContent!.trim()));
console.log(out.join("\n"));
console.log("STATUS", st.join(" | "));
await browser.close();
