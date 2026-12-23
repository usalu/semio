/** 🥾️ Watches one cold boot in a fresh browser: ready beacon, visible text, unfinished and failed requests. Usage: bun claude-boot-watch.mjs <url> [seconds] */
import { writeFileSync } from "node:fs";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
Object.assign(process.env, repoToolCacheEnv("/Users/ueli/Documents/semio"));
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
const open = new Map(); let done = 0;
page.on("request", (r) => open.set(r, Date.now()));
page.on("requestfinished", (r) => { open.delete(r); done++; });
page.on("requestfailed", (r) => { open.delete(r); console.log("FAILED", decodeURI(r.url()).slice(-140), r.failure()?.errorText); });
page.on("response", (r) => { if (r.status() >= 400) console.log("HTTP", r.status(), decodeURI(r.url()).slice(-140)); });
page.on("console", (m) => { if (!/TRACE/.test(m.text())) console.log(m.type(), m.text().slice(0, 300)); });
page.on("pageerror", (e) => console.log("PAGEERROR", String(e).slice(0, 400)));
await page.goto(process.argv[2], { waitUntil: "commit" });
const end = Date.now() + 1000 * Number(process.argv[3] ?? 60);
while (Date.now() < end) {
  await page.waitForTimeout(10000);
  const s = await Promise.race([page.evaluate(() => ({ ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), text: document.body.innerText.replace(/\s+/g, " ").slice(0, 200) })), new Promise((r) => setTimeout(() => r("main thread blocked"), 5000))]);
  console.log(JSON.stringify(s), "finished", done, "open", open.size, [...open.keys()].slice(0, 4).map((r) => decodeURI(r.url()).slice(-110)));
  if (s.ready) break;
}
await page.screenshot({ path: "🗑️generated/boot-watch.png", timeout: 5000 }).catch((e) => console.log("no screenshot"));
await browser.close();
