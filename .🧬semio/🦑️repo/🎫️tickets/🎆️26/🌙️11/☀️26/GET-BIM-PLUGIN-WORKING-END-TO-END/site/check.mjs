/** 🔎️ Opens the finished site in a real browser as a first-time visitor, draws nothing by itself, checks that documents are kept, reloads and checks that they come back.
 * usage: bun check.mjs <url> <folder for pictures> [locale] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
const [url, out, locale = "en-GB"] = process.argv.slice(2); mkdirSync(out, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: process.env.CHANNEL || undefined, args: ["--enable-gpu", "--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale }), page = await context.newPage(), errors = [], failed = [];
page.on("pageerror", error => errors.push((error.stack ?? String(error)).slice(0, 900))); page.on("console", line => line.type() === "error" && errors.push(line.text().slice(0, 700)));
page.on("response", reply => reply.status() >= 400 && failed.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname)}`));
const kept = () => page.evaluate(async () => { const names = (await indexedDB.databases()).map(row => row.name); if (!names.includes("semio-site")) return null; const db = await new Promise(done => { const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result); }); const rows = await new Promise(done => { const store = db.transaction("documents").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll(); values.onsuccess = () => done(keys.result.map((key, index) => [key.slice(0, 90), values.result[index].bytes.byteLength])); }); db.close(); return rows; });
const start = Date.now(); await page.goto(url); try { await page.waitForSelector("canvas", { timeout: Number(process.env.WAIT ?? 60000) }); } catch {
  await page.screenshot({ path: `${out}/stuck-${locale}.png` });
  console.log(JSON.stringify({ stuck: true, text: (await page.evaluate(() => document.body.innerText)).slice(0, 700), errors: [...new Set(errors)].slice(0, 12), failed: [...new Set(failed)].slice(0, 12) }, null, 1)); await browser.close(); process.exit(1);
} const canvas = Date.now() - start;
await page.waitForTimeout(20000); await page.screenshot({ path: `${out}/first-${locale}.png` });
const first = { controlled: await page.evaluate(() => !!navigator.serviceWorker.controller), kept: await kept() };
await page.reload(); await page.waitForTimeout(20000); await page.screenshot({ path: `${out}/again-${locale}.png` });
console.log(JSON.stringify({ canvasMs: canvas, first, again: await kept(), lang: await page.evaluate(() => document.documentElement.lang), menu: (await page.evaluate(() => document.body.innerText)).split("\n").filter(Boolean).slice(0, 9), errors: [...new Set(errors)].slice(0, 8), failed: [...new Set(failed)].slice(0, 12) }, null, 1));
await browser.close();
