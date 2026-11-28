import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** 🔢️ Counts every lowered guest import by name inside the requester worker, printed every 10 s from inside the worker; usage: bun import-count-probe.mjs (PROBE_TOTAL ms). */
const out = join(import.meta.dirname, "🗑️generated"); mkdirSync(out, { recursive: true });
const url = process.env.SEMIO_BATTERY_URL ?? "http://127.0.0.1:6018/?plugin=generation3d";
const total = Number(process.env.PROBE_TOTAL ?? 150000);
const browser = await chromium.launch({ headless: true, args: ["--js-flags=--max-old-space-size=1024", "--renderer-process-limit=1", "--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal"] });
const cap = setTimeout(() => { browser.close().finally(() => process.exit(3)); }, total + 120000);
const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
let patched = false;
await ctx.route((u) => decodeURIComponent(u.toString()).split("?")[0].endsWith("semio_hub_procedural_component.js"), async (route) => {
  const res = await route.fetch(); let body = await res.text(); const before = body;
  body = body.replace("    _checkMayLeave(componentIdx);\n    \n    const meta = _getGlobalCurrentTaskMeta(componentIdx);", `    { const __k = importFn.fnName || importFn.name || "?"; const __c = (globalThis.__ic ??= {}); __c[__k] = (__c[__k] || 0) + 1; if (!globalThis.__icT) globalThis.__icT = setInterval(() => console.info("[DEBUG] IMPORTS " + Math.round(performance.now()) + " " + JSON.stringify(globalThis.__ic)), 10000); }\n    _checkMayLeave(componentIdx);\n    \n    const meta = _getGlobalCurrentTaskMeta(componentIdx);`);
  patched = body !== before; await route.fulfill({ response: res, body });
});
const lines = [];
const page = await ctx.newPage();
const t0 = Date.now();
const hook = (w) => w.on("console", (m) => { const t = m.text(); if (t.includes("IMPORTS")) lines.push(`${Date.now() - t0} ${t}`); });
page.on("worker", hook); ctx.on("worker", hook);
page.on("console", (m) => { const t = m.text(); if (t.includes("IMPORTS")) lines.push(`${Date.now() - t0} ${t}`); });
await page.goto(url, { waitUntil: "load" });
await new Promise((r) => setTimeout(r, total));
writeFileSync(join(out, "import-counts.txt"), `patched=${patched}\n${lines.join("\n")}\n`);
console.log(`patched=${patched} lines=${lines.length}`);
clearTimeout(cap); await browser.close();
