/** 🛑 Exercises exact typed Layout export cancellation through the real Tasks window. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { createExportAdmissionTrace, installExportObservation, startedExportInvocations } from "./layout-export-observation.mjs";
import { validateMedia } from "./media-oracles.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const run = process.env.SEMIO_PROBE_OUT ?? "export-operation-cancel";
assert.ok(/^[a-z0-9-]{1,52}$/.test(run));
const output = join(ticket, "🗑️generated", run);
mkdirSync(output);
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const report = { downloads: [], errors: [], complete: false };

try {
  const page = await browser.newPage({ viewport: { width: 1750, height: 1100 }, locale: "en-US", acceptDownloads: true });
  await installExportObservation(page, { attributeRequests: true });
  const { admission, drainObservations } = createExportAdmissionTrace(page);
  report.admission = admission;
  page.on("pageerror", error => report.errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error" && !message.text().startsWith("[stallprobe] ")) report.errors.push(message.text());
  });
  page.on("download", event => report.downloads.push(event.suggestedFilename()));
  await page.goto(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout&example=demo");
  await page.locator('html[data-semio-os-ready="layout"]').waitFor({ state: "attached", timeout: 180000 });

  const dialog = page.locator('[role="dialog"]:visible').filter({ has: page.locator('[data-slot="command-input"]') });
  const hotkey = process.platform === "darwin" ? "Meta+p" : "Control+p";
  const command = async (label, selector) => {
    await page.keyboard.press(hotkey);
    await dialog.locator('[data-slot="command-input"]').fill(label);
    await dialog.locator(selector).click({ timeout: 8000 });
  };
  const exportCommand = (label, id) => command(label, `[data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.${id}"]`);
  const openTasks = () => command("Open Tasks", '[data-command-item-id$=".openTaskManager"]');
  const tasks = page.locator('[data-semio-task-manager-window]:visible');
  await openTasks();
  await tasks.waitFor();
  await page.evaluate(() => { window.__exportProfile.observing = true; });
  await exportCommand("Export Png", "exportPng");
  if (!await tasks.isVisible()) await openTasks();

  const row = tasks.locator('[data-semio-task-manager-lane="operation"]').filter({ hasText: /export\s*png/i });
  await row.waitFor({ timeout: 20000 });
  report.task = await row.getAttribute("data-semio-task-manager-task");
  assert.match(report.task, /^operation:/);
  const progress = row.locator('[data-semio-task-manager-progress]');
  assert.equal(await progress.getAttribute("aria-valuenow"), null);

  await drainObservations();
  const starts = startedExportInvocations(admission, "exportPng");
  assert.equal(starts.length, 1, "an exact accepted PNG operation");
  const started = starts[0];
  const matchesActor = event => event.actor === started.actor && event.activation === started.activation;
  const exactHex = value => BigInt(value).toString(16).padStart(16, "0");
  const exact = { operationId: exactHex(started.started.operationId), generation: exactHex(started.started.generation) };
  report.operation = { ...started.started, actor: started.actor, activation: started.activation };
  assert.deepEqual(report.downloads, [], "the export was still active");
  const cancelAt = await page.evaluate(() => performance.now());
  await row.locator('[data-semio-task-manager-cancel]').click();

  const deadline = performance.now() + 30000;
  let wake, cancellation, terminal;
  while (performance.now() < deadline) {
    await drainObservations();
    wake = admission.wakes.find(event => event.atMs >= cancelAt && matchesActor(event));
    cancellation = admission.commands.find(event => event.atMs >= cancelAt && matchesActor(event) &&
      event.instance === started.target && event.cancellation?.operationId === exact.operationId && event.cancellation.generation === exact.generation);
    terminal = admission.frames.find(event => event.atMs >= cancelAt && matchesActor(event) &&
      event.target === started.target && event.operation === started.started.operationId);
    if (wake && cancellation && terminal && !await row.isVisible()) break;
    await page.waitForTimeout(100);
  }
  assert.ok(wake, "the admitted operation sent an activation-bound wake");
  assert.ok(cancellation, "the guest received the exact cancellation authority");
  assert.ok(terminal, "the cancelled guest operation published its terminal frame");
  assert.equal(await row.count(), 0, "the task retired after guest settlement");
  report.cancellation = { wakeMs: wake.atMs - cancelAt, commandMs: cancellation.atMs - cancelAt, terminalMs: terminal.atMs - cancelAt };
  assert.deepEqual(report.downloads, [], "the cancelled export produced no download");
  assert.deepEqual(admission.errors, []);
  assert.equal(admission.dropped, 0);
  await page.evaluate(() => { window.__exportProfile.observing = false; });

  const next = page.waitForEvent("download", { timeout: 180000 });
  await exportCommand("Export Svg", "exportSvg");
  const control = await next;
  assert.equal(await control.failure(), null);
  const svg = join(output, "subsequent.svg");
  await control.saveAs(svg);
  report.control = await validateMedia("svg", readFileSync(svg));
  assert.deepEqual(report.downloads, [control.suggestedFilename()]);
  assert.deepEqual(report.errors, []);
  report.complete = true;
} catch (error) {
  report.failure = String(error.stack ?? error);
  process.exitCode = 1;
} finally {
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
  await browser.close();
}
