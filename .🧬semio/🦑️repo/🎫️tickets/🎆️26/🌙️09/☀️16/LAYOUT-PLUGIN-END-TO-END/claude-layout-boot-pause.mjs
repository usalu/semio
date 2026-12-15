/** ⏸️ Headless boot stall locator: after load, pauses the page's V8 isolate through CDP several times and prints the JS call stacks of a blocked main thread.
 * Usage: bun claude-layout-boot-pause.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout";
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
const cdp = await page.context().newCDPSession(page);
await cdp.send("Debugger.enable");
let resolvePause;
cdp.on("Debugger.paused", (e) => resolvePause?.(e));
await page.goto(url, { waitUntil: "domcontentloaded" });
for (const at of [8000, 6000, 6000]) {
  await new Promise((r) => setTimeout(r, at));
  const paused = new Promise((r) => { resolvePause = r; });
  await cdp.send("Debugger.pause");
  const e = await Promise.race([paused, new Promise((r) => setTimeout(() => r(null), 10000))]);
  if (!e) { console.log("no pause within 10 s (not in JS)"); continue; }
  console.log(`--- paused (${e.reason})`);
  for (const f of e.callFrames.slice(0, 18)) console.log(`  ${f.functionName || "<anon>"} ${f.url.replace(/^.*?:\d+\//, "/").slice(-150)}:${f.location.lineNumber + 1}:${f.location.columnNumber + 1}`);
  await cdp.send("Debugger.resume");
}
await browser.close();
