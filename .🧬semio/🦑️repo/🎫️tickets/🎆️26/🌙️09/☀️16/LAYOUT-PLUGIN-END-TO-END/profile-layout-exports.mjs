import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true });
  await page.addInitScript(() => {
    window.__exportProfile = { counts: {}, operations: {}, errors: [] };
    const record = (direction, message) => {
      const profile = window.__exportProfile, kind = message?.kind ?? "unknown", key = `${direction}:${kind}`;
      profile.counts[key] = (profile.counts[key] ?? 0) + 1;
      if (message?.ok === false && profile.errors.length < 10) profile.errors.push(String(message.error ?? message.fault ?? kind));
      if (kind !== "original-turn-receipt" || !message.receipt) return;
      const { input, spent, workUnitsSpent, nativeRemaining } = message.receipt;
      const op = String(input.operation), row = profile.operations[op] ??= { receipts: 0, zero: 0, work: 0, items: 0, bytes: 0, capacity: 0, released: 0 };
      row.receipts++; row.zero += Number(workUnitsSpent === 0); row.work += Number(workUnitsSpent); row.items += Number(spent.copiedItems); row.bytes += Number(spent.copiedBytes); row.capacity += Number(spent.retainedCapacityBytes); row.released += Number(spent.releasedBytes); row.epoch = String(input.epoch); row.remaining = nativeRemaining;
    };
    const WorkerBase = window.Worker;
    window.Worker = class extends WorkerBase {
      constructor(...args) { super(...args); this.addEventListener("message", e => record("worker", e.data)); }
      postMessage(message, ...options) { record("host", message); return super.postMessage(message, ...options); }
    };
  });
  page.on("pageerror", error => console.error("pageerror", error.message));
  page.on("console", message => { if (message.type() === "error" && !message.text().startsWith("[stallprobe] ")) console.error("console", message.text()); });
  await page.goto("http://127.0.0.1:6079/?plugin=layout&example=demo");
  await page.locator('html[data-semio-os-ready="layout"]').waitFor({ state: "attached", timeout: 180000 });
  const artifact = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  const tab = page.locator('[data-tab-id="framework.panel.artifact"]:visible');
  if (!await artifact.count()) await tab.click();
  await artifact.locator('[id="panel:framework.panel.artifact/layout-document.page.page-1"]:visible').click();
  await tab.click(); await artifact.waitFor({ state: "hidden" });
  for (const [label, action] of [["Export Svg", "exportSvg"], ["Export Png", "exportPng"]]) {
    await page.evaluate(() => { window.__exportProfile = { counts: {}, operations: {}, errors: [] }; });
    const start = Date.now(); let download;
    page.once("download", event => { download = event; });
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill(label);
    await page.locator(`[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.${action}"]:visible`).click();
    while (!download && Date.now() - start < 300000) {
      await page.waitForTimeout(10000);
      console.log(JSON.stringify({ action, ms: Date.now() - start, profile: await page.evaluate(() => window.__exportProfile) }));
    }
    if (!download) throw Error(`${action} timed out`);
    console.log(JSON.stringify({ action, ms: Date.now() - start, filename: download.suggestedFilename(), failure: await download.failure(), profile: await page.evaluate(() => window.__exportProfile) }));
  }
} finally { await browser.close(); }
