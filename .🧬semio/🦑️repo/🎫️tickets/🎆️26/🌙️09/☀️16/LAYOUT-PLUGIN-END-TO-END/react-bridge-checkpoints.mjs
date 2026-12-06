/** 🧭 Records bounded metadata from one noncanonical codec diagnostic boot. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { installBridgeDiagnostic } from "./react-bridge-diagnostic.mjs";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const report = { canonical: false, messages: [], checkpoints: [] };
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  page.on("console", message => { if (message.text().startsWith("BRIDGE_CHECK ") && report.checkpoints.length < 500) report.checkpoints.push(message.text()); });
  await installBridgeDiagnostic(page, report, true);
  await page.addInitScript(() => {
    const records = [], pending = new Map(), receipts = { count: 0, first: null, last: null }, started = performance.now();
    window.__layoutMetadata = { records, receipts, pending: () => [...pending.values()] };
    const safeCounters = receipt => { const result = {}; for (const [label, row] of [["input", receipt?.input], ["spent", receipt?.spent], ["remaining", receipt?.nativeRemaining ?? receipt?.remaining]]) { if (!row || typeof row !== "object") continue; result[label] = {}; for (const [key, value] of Object.entries(row)) if (["operation", "generation", "epoch", "maximumItems", "maximumCopyBytes", "maximumCapacityBytes", "maximumReleaseBytes", "maximumDepth", "copiedItems", "copiedBytes", "retainedCapacityBytes", "releasedBytes"].includes(key) && ["number", "bigint"].includes(typeof value)) result[label][key] = String(value); } return result; };
    const summarize = value => ({ kind: value?.kind, requestId: value?.requestId, actorId: value?.actorId, ok: value?.ok, events: value?.events?.map(e => ({ kind: e.kind, surface: typeof e.payload?.surface === "string" ? e.payload.surface : e.payload?.surface?.surface, action: e.payload?.action?.action ?? e.payload?.action })), assets: Array.isArray(value?.assets) ? value.assets.length : undefined, lifecycleReceipt: value?.value?.lifecycleReceipt == null ? undefined : { present: true, keys: Object.keys(value.value.lifecycleReceipt) }, patches: Array.isArray(value?.value?.uiPatches) ? value.value.uiPatches.map(p => ({ surface: typeof p.surface === "string" ? p.surface : p.surface?.surface, operations: Array.isArray(p.ops) ? p.ops.length : undefined })) : undefined });
    const capture = (direction, value) => { const ms = Math.round(performance.now() - started); if (value?.kind === "original-turn-receipt") { const sample = { ms, active: [...pending.keys()], counters: safeCounters(value.receipt) }; receipts.count++; receipts.first ??= sample; receipts.last = sample; return; } const summary = { ms, direction, ...summarize(value) }; if (direction === "out" && summary.requestId) pending.set(summary.requestId, summary); if (direction === "in" && summary.kind === "result") pending.delete(summary.requestId); if (records.length < 1000) records.push(summary); };
    const Original = window.Worker;
    window.Worker = class extends Original { constructor(url, options) { super(url, options); this.__url = String(url); this.addEventListener("message", e => { if (/shard-worker/.test(this.__url)) capture("in", e.data); }); } postMessage(message, transfer) { if (/shard-worker/.test(this.__url)) capture("out", message); return super.postMessage(message, transfer); } };
  });
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForTimeout(110000);
  const state = await page.evaluate(() => ({ ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), messages: window.__layoutMetadata.records, receipts: window.__layoutMetadata.receipts, pending: window.__layoutMetadata.pending() }));
  Object.assign(report, state);
} catch (error) { report.failure = String(error?.stack ?? error); process.exitCode = 1; }
finally { writeFileSync(join(ticket, "🗑️generated/react-bridge-checkpoints.json"), JSON.stringify(report, null, 2)); await browser.close(); }
