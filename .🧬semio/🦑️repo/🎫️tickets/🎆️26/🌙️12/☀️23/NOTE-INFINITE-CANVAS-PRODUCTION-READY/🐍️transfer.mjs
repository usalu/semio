/** 📦️ Lists what the built site downloads until it settles, largest first, raw and as gzip (what GitHub Pages sends for text types): node 🐍️transfer.mjs [url] */
import { chromium } from "playwright";
import { gzipSync } from "node:zlib";
const browser = await chromium.launch(), page = await browser.newPage(), rows = [], pending = [];
page.on("response", (r) => pending.push(r.body().then((b) => rows.push([decodeURIComponent(new URL(r.url()).pathname), b.length, gzipSync(b, { level: 6 }).length]), () => {})));
await page.goto(process.argv[2] ?? "http://127.0.0.1:6081/");
await page.waitForTimeout(12000); await Promise.all(pending);
rows.sort((a, b) => b[1] - a[1]);
const mb = (n) => (n / 2 ** 20).toFixed(2).padStart(7);
for (const [name, raw, gz] of rows.slice(0, 22)) console.log(mb(raw), mb(gz), name);
console.log("total", rows.length, "files", mb(rows.reduce((s, r) => s + r[1], 0)), "MB raw", mb(rows.reduce((s, r) => s + r[2], 0)), "MB gzip");
await browser.close();
