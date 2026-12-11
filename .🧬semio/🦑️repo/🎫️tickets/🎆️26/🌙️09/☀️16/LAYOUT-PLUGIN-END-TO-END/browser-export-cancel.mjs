import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const output = join(ticket, "🗑️generated", "export-cancellation");
mkdirSync(output, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: output });
const report = { downloads: [], errors: [], complete: false };
try {
  const page = await browser.newPage({ viewport: { width: 1750, height: 1100 }, locale: "en-US", acceptDownloads: true });
  await page.addInitScript(() => {
    window.exportCancellation = { startJob: 0, cancelJob: 0, usefulReceipts: 0 };
    const WorkerBase = window.Worker;
    window.Worker = class extends WorkerBase {
      constructor(...args) {
        super(...args);
        this.addEventListener("message", ({ data }) => {
          if (data?.kind === "original-turn-receipt" && Number(data.receipt?.workUnitsSpent) > 0) window.exportCancellation.usefulReceipts++;
        });
      }
      postMessage(message, ...options) {
        if (message?.kind === "startJob" || message?.kind === "cancelJob") window.exportCancellation[message.kind]++;
        return super.postMessage(message, ...options);
      }
    };
  });
  page.on("pageerror", error => report.errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error" && !message.text().startsWith("[stallprobe] ")) report.errors.push(message.text());
  });
  page.on("download", event => report.downloads.push(event.suggestedFilename()));
  await page.goto(process.env.SEMIO_LAYOUT_BROWSER_URL ?? "http://127.0.0.1:6079/?plugin=layout&example=demo");
  await page.locator('html[data-semio-os-ready="layout"]').waitFor({ state: "attached", timeout: 180000 });

  const dialog = page.locator('[role="dialog"]:visible').filter({ has: page.locator('[data-slot="command-input"]') });
  const hotkey = process.platform === "darwin" ? "Meta+p" : "Control+p";
  async function command(query, itemSelector) {
    await page.keyboard.press(hotkey);
    await dialog.locator('[data-slot="command-input"]').fill(query);
    await dialog.locator(itemSelector).click();
  }
  const exportCommand = (label, verb) => command(label, `[data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.${verb}"]`);
  const taskWindow = page.locator('[data-semio-task-manager-window]:visible');
  const taskRows = taskWindow.locator('[data-semio-task-manager-lane="job"]');
  const taskManager = () => command("Task Manager", '[data-command-item-id$=".openTaskManager"]');

  await taskManager();
  await taskWindow.waitFor();
  const prior = await taskRows.evaluateAll(rows => rows.map(row => row.getAttribute("data-semio-task-manager-task")));
  const before = await page.evaluate(() => ({ ...window.exportCancellation }));
  await exportCommand("Export Png", "exportPng");
  await page.waitForFunction(value => window.exportCancellation.startJob > value.startJob && window.exportCancellation.usefulReceipts >= value.usefulReceipts + 25, before, { timeout: 30000 });
  if (!await taskWindow.isVisible()) await taskManager();
  const taskId = await page.waitForFunction(old => {
    const rows = [...document.querySelectorAll('[data-semio-task-manager-lane="job"]')];
    const pending = rows.filter(row => row.getClientRects().length > 0)
      .map(row => row.getAttribute("data-semio-task-manager-task")).filter(id => !old.includes(id));
    return pending.length === 1 ? pending[0] : null;
  }, prior, { timeout: 20000 }).then(handle => handle.jsonValue());
  const task = taskRows.locator(`[data-semio-task-manager-cancel=${JSON.stringify(taskId)}]`);
  report.task = taskId;
  report.progressBeforeCancel = await taskWindow.locator(`[data-semio-task-manager-task=${JSON.stringify(taskId)}] [data-semio-task-manager-progress]`).getAttribute("data-semio-task-manager-progress");
  const started = Date.now();
  await task.click();
  await page.waitForFunction(value => window.exportCancellation.cancelJob > value, before.cancelJob, { timeout: 20000 });
  await task.waitFor({ state: "detached", timeout: 30000 });
  report.cancelMs = Date.now() - started;
  report.worker = await page.evaluate(() => ({ ...window.exportCancellation }));
  assert.deepEqual(report.downloads, [], "the cancelled export produced a file");

  const control = page.waitForEvent("download", { timeout: 180000 });
  await exportCommand("Export Svg", "exportSvg");
  const download = await control;
  const svg = join(output, "subsequent.svg");
  await download.saveAs(svg);
  const { window } = new JSDOM(readFileSync(svg, "utf8"), { contentType: "image/svg+xml" });
  assert.equal(window.document.documentElement.localName, "svg");
  assert.ok(window.document.querySelectorAll("rect, path, text").length > 0);
  window.close();
  assert.equal(await download.failure(), null);
  assert.deepEqual(report.downloads, [download.suggestedFilename()]);
  assert.deepEqual(report.errors, []);
  report.complete = true;
} catch (error) {
  report.failure = String(error.stack ?? error);
  process.exitCode = 1;
} finally {
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
  await browser.close();
}
