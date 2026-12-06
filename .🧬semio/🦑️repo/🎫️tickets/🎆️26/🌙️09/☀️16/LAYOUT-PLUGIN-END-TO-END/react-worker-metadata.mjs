/** 🧭 Observes only worker message kinds and asset counts during real Layout boot. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  await page.addInitScript(() => {
    const records = []; window.__workerMetadata = records;
    const describe = (value, depth = 0) => {
      if (!value || typeof value !== "object" || depth > 5) return undefined;
      if (Array.isArray(value)) return { length: value.length, children: value.slice(0, 20).map(v => describe(v, depth + 1)).filter(Boolean) };
      const result = {};
      for (const [key, child] of Object.entries(value)) {
        if (["kind", "type", "event", "actorId", "requestId", "code"].includes(key) && typeof child === "string") result[key] = child;
        else if (key === "ok" && typeof child === "boolean") result[key] = child;
        else if (/asset/i.test(key)) result[key] = Array.isArray(child) ? { length: child.length } : child && typeof child === "object" ? { keys: Object.keys(child).slice(0, 30) } : typeof child;
        else if (child && typeof child === "object" && !(child instanceof Uint8Array) && !(child instanceof ArrayBuffer)) { const nested = describe(child, depth + 1); if (nested && Object.keys(nested).length) result[key] = nested; }
      }
      return result;
    };
    const Original = window.Worker;
    window.Worker = class extends Original { constructor(url, options) { super(url, options); this.__traceUrl = String(url); this.addEventListener("message", e => { if (records.length < 500 && /shard-worker/.test(this.__traceUrl)) records.push({ direction: "in", url: this.__traceUrl, message: describe(e.data) }); }); } postMessage(message, transfer) { if (records.length < 500 && /shard-worker/.test(this.__traceUrl)) records.push({ direction: "out", url: this.__traceUrl, message: describe(message) }); return super.postMessage(message, transfer); } };
  });
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-ready") || document.documentElement.hasAttribute("data-semio-os-error"), null, { timeout: 120000 });
  await page.waitForTimeout(3000);
  const result = await page.evaluate(() => ({ ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), records: window.__workerMetadata }));
  writeFileSync(join(ticket, "🗑️generated/react-worker-metadata-corrected.json"), JSON.stringify(result, null, 2));
  console.log(`Captured ${result.records.length} shard-worker messages, ready=${result.ready}, error=${result.error}`);
} finally { await browser.close(); }
