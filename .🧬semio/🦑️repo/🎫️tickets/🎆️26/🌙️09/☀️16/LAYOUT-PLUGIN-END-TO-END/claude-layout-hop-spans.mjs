/** 🔬️ Dumps the page's `hop:` User Timing measures after boot to show which stages ran and which never closed. */
import { chromium } from "playwright";
const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto(url, { waitUntil: "domcontentloaded" });
await new Promise((r) => setTimeout(r, Number(process.env.SEMIO_WAIT_MS ?? 15000)));
const rows = await page.evaluate(() => performance.getEntriesByType("measure").map((m) => `${m.name} n=1 start=${m.startTime.toFixed(0)} dur=${m.duration.toFixed(0)} ${JSON.stringify(m.detail ?? null).slice(0, 200)}`));
console.log(rows.length, "measures");
console.log(rows.join("\n"));
await browser.close();
