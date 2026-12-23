/** 🧵️ Pauses a page whose main thread is blocked during a cold boot and prints the call stack. Usage: bun claude-boot-stack.mjs <url> [width] [height] */
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = process.env.SEMIO_PROBE_BROWSERS ?? repoToolCacheEnv("/Users/ueli/Documents/semio").PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: Number(process.argv[3] ?? 1600), height: Number(process.argv[4] ?? 1000) } })).newPage();
const cdp = await page.context().newCDPSession(page);
const urls = new Map();
cdp.on("Debugger.scriptParsed", (s) => urls.set(s.scriptId, s.url));
let resume = 0;
cdp.on("Debugger.paused", async ({ callFrames }) => {
  console.log(`--- pause ${++resume}, ${callFrames.length} frames`);
  for (const f of callFrames.slice(0, 32)) {
    let where = urls.get(f.location.scriptId) ?? f.url; try { where = decodeURI(where); } catch {}
    console.log(`${f.functionName || "(anonymous)"}  ${where.replace(/\?.*/u, "").slice(-95)}:${f.location.lineNumber + 1}`);
  }
  await cdp.send("Debugger.resume");
});
await cdp.send("Debugger.enable");
await page.goto(process.argv[2], { waitUntil: "commit" });
await new Promise((r) => setTimeout(r, 20000));
const alive = await Promise.race([page.evaluate(() => document.documentElement.getAttribute("data-semio-os-ready") ?? "not ready"), new Promise((r) => setTimeout(() => r("blocked"), 4000))]);
console.log("main thread:", alive);
for (let i = 0; i < 3 && alive === "blocked"; i++) { await cdp.send("Debugger.pause"); await new Promise((r) => setTimeout(r, 2500)); }
await browser.close();
