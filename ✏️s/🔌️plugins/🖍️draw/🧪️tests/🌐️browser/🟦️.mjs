/** 🌐️ Exercises the served Draw guest through real pointer input and independently parses its export. */
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import Ajv from "ajv";
import { openCommandForm } from "./🎛️commands.mjs";
import { assertPdfDifference, assertPdfPainting } from "./🔮️oracle.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(root, "🔣️.json"), "utf8"));
const validate = new Ajv({ strict: true, allErrors: true }).compile(JSON.parse(readFileSync(join(root, "📐️.json"), "utf8")));
assert(validate(fixture), JSON.stringify(validate.errors));
const args = process.argv.slice(2);
const flag = name => args[args.indexOf(name) + 1];
for (const name of ["--serve", "--locale", "--output"]) assert(args.includes(name) && flag(name) && !flag(name).startsWith("--"), `${name} required`);
assert(fixture.locales.includes(flag("--locale")), "Explicit supported locale required");
const output = resolve(flag("--output"));
mkdirSync(output, { recursive: true });
const folder = join(output, "document");
assert(join(folder, ".semio", "canonical-bootstrap.db").length <= 256, "Generated persistence path exceeds 256 characters");
assert(!existsSync(folder), "Acceptance requires a fresh document folder; choose a new output directory");
mkdirSync(folder, { recursive: true });
const url = new URL(flag("--serve"));
url.searchParams.set("plugin", "draw");
const report = { url: url.href, locale: flag("--locale"), steps: [], errors: [] };
const writeReport = () => writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const cancellation = new AbortController();
const cancel = signal => {
  cancellation.abort();
  report.failure = `Cancelled by ${signal}`;
  process.exitCode = 1;
  void browser.close().catch(() => undefined);
};
const interrupt = () => cancel("SIGINT");
const terminate = () => cancel("SIGTERM");
process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);
const context = await browser.newContext({ locale: report.locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
const page = await context.newPage();
await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
report.documentLoads = 0;
page.on("domcontentloaded", () => report.documentLoads++);
const errors = report.errors;
const workerObservers = [];
page.on("worker", worker => {
  workerObservers.push(worker.evaluate(() => {
    self.addEventListener("error", event => console.error("Draw worker error", event.message));
    self.addEventListener("unhandledrejection", event => console.error("Draw worker rejection", String(event.reason)));
  }).catch(error => errors.push(`Worker observation failed: ${error}`)));
});
page.on("pageerror", error => errors.push(String(error)));
page.on("console", message => {
  const value = message.text();
  if (message.type() === "error" || message.type() === "warning" && value.includes("refused: dispatch-failed")) errors.push(value);
});
const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const statusSelector = '[id="drawing-composite"] [data-slot="engagement-status"]';
const status = page.locator(statusSelector);
const setEngagement = async open => {
  if (await status.isVisible() !== open) await engagement.click({ timeout: 15000 });
  await status.waitFor({ state: open ? "visible" : "hidden", timeout: 15000 });
};
const state = () => page.evaluate(selector => {
  const status = document.querySelector(selector)?.textContent?.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
  return { ready: document.documentElement.dataset.semioOsReady, error: document.documentElement.dataset.semioOsError, layers: status ? Number(status[1]) : null, selected: status ? Number(status[2]) : null, locale: status ? (status[0].includes("ausgewählt") ? "de" : "en") : null };
}, statusSelector);
const waitStatus = async (field, expected, minimum = false, restoring = false) => {
  const started = Date.now();
  let deadline = started + 30000;
  let lastProgress = null;
  let observed = null;
  do {
    assert.equal(errors.length, 0, errors.join("\n"));
    await setEngagement(true);
    observed = (await state())[field];
    const progress = restoring ? await page.locator('[data-semio-history-reprojection="load"] [data-semio-history-reprojection-announcement]').allTextContents() : [];
    if (progress.length && progress[0] !== lastProgress) {
      lastProgress = progress[0];
      deadline = started + 120000;
      (report.replayProgress ??= []).push({ elapsedMs: Date.now() - started, status: lastProgress });
    }
    if (!progress.length && observed !== null && (minimum ? observed >= expected : observed === expected)) return;
    await delay(100, undefined, { signal: cancellation.signal });
  } while (Date.now() < deadline);
  throw Error(`Expected ${minimum ? "at least " : ""}${expected} ${field}, last read ${observed}`);
};
const waitLayers = (expected, minimum) => waitStatus("layers", expected, minimum);
const waitSelected = expected => waitStatus("selected", expected);
const paintedPixels = async (surface, { color, tolerance }) => page.evaluate(async ({ png, color, tolerance }) => {
  const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
  const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  const { data } = context.getImageData(0, 0, image.width, image.height);
  let pixels = 0;
  for (let index = 0; index < data.length; index += 4) if (color.every((value, channel) => Math.abs(data[index + channel] - value) <= tolerance)) pixels += 1;
  return pixels;
}, { png: (await surface.screenshot()).toString("base64"), color, tolerance });
const waitPainted = async (surface, expected) => {
  const deadline = Date.now() + 30000;
  for (;;) {
    const pixels = await paintedPixels(surface, expected);
    if (pixels >= expected.minimumPixels) return pixels;
    if (Date.now() >= deadline) throw Error(`Expected ${expected.minimumPixels} pixels of ${expected.color}, last counted ${pixels}`);
    await delay(250, undefined, { signal: cancellation.signal });
  }
};
const initialEventLogBytes = async path => {
  const deadline = Date.now() + 30000;
  while (Date.now() < deadline) {
    const bytes = statSync(path, { throwIfNoEntry: false })?.size ?? 0;
    if (bytes > 0) return bytes;
    await delay(100, undefined, { signal: cancellation.signal });
  }
  throw Error("Attaching the folder did not write its initial event log");
};
const click = id => page.locator(`[id="${id}"]`).first().click({ timeout: 15000 });
const syncPanel = page.locator('[data-slot="panel"][id="framework.panelTab.s-sync-status"]').first();
const closeSyncPanel = async () => {
  await page.keyboard.press("Escape");
  if (await syncPanel.waitFor({ state: "hidden", timeout: 2000 }).then(() => false, () => true)) await click("s-sync-status");
  await syncPanel.waitFor({ state: "hidden", timeout: 15000 });
};
const openFolderCard = async () => {
  if (!(await syncPanel.isVisible())) await click("s-sync-status");
  const utility = page.locator('[id="framework.sync.folder"]').first();
  if (!(await utility.isVisible())) await click("ui.utilities.group.sync");
  await utility.click({ timeout: 15000 });
  await page.locator('[id="framework.sync.folder.path"]').waitFor({ state: "visible", timeout: 15000 });
};
const waitSaved = async () => {
  await page.waitForFunction(() => [...document.querySelectorAll('[data-semio-sync-status]')].some(element => /(?:^|·)\s*(?:saved|gespeichert)(?:\s*·|$)/i.test(element.textContent ?? "")), undefined, { timeout: 60000 });
};
const note = async step => {
  await Promise.all(workerObservers);
  assert.equal(errors.length, 0, errors.join("\n"));
  await setEngagement(true);
  const current = await state();
  assert.equal(current.ready, fixture.ready, JSON.stringify(current));
  assert.equal(current.error, undefined, JSON.stringify(current));
  assert.equal(current.locale, report.locale, "Draw must render the explicitly requested language");
  report.steps.push({ step, ...current });
  writeReport();
  if (step === "rectangle" || step === "reload") await page.screenshot({ path: join(output, `${step}.png`) });
  console.log(`[draw-browser] ${step}`);
};
const exportPdf = async name => {
  const started = performance.now();
  const attempt = { name };
  (report.exportAttempts ??= []).push(attempt);
  await setEngagement(true);
  const form = await openCommandForm(page, fixture.exportCommand);
  await form.arg("format").click({ timeout: 15000 });
  await page.getByRole("option", { name: "PDF", exact: true }).click({ timeout: 15000 });
  console.log("[draw-browser] waiting for PDF export");
  await form.execute.evaluate(button => {
    const sample = { frames: 0, maxFrameGapMs: null, progress: [] };
    let last, nextProgress = 0, frame;
    const tick = () => {
      const time = performance.now();
      sample.frames++;
      sample.maxFrameGapMs = Math.max(sample.maxFrameGapMs ?? 0, time - last);
      last = time;
      if (time >= nextProgress) {
        nextProgress = time + 250;
        const bars = [...document.querySelectorAll('progress, [role="progressbar"]')].map(bar => ({
          label: bar.getAttribute("aria-label") ?? bar.getAttribute("aria-labelledby"),
          value: bar.getAttribute("aria-valuenow") ?? bar.getAttribute("value"),
          maximum: bar.getAttribute("aria-valuemax") ?? bar.getAttribute("max"),
        }));
        const previous = sample.progress.at(-1);
        if ((!previous || JSON.stringify(previous.bars) !== JSON.stringify(bars)) && sample.progress.length < 100)
          sample.progress.push({ elapsedMs: Math.round(time - sample.started), bars });
      }
      frame = requestAnimationFrame(tick);
    };
    const start = () => {
      sample.started = last = performance.now();
      frame = requestAnimationFrame(tick);
    };
    button.addEventListener("click", start, { once: true, capture: true });
    window.__semioExportObservation = () => {
      button.removeEventListener("click", start, { capture: true });
      cancelAnimationFrame(frame);
      if (sample.started === undefined) return { frames: 0, maxFrameGapMs: null, progress: [] };
      const stopped = performance.now();
      return { frames: sample.frames, maxFrameGapMs: sample.maxFrameGapMs, tailGapMs: stopped - last, observedMs: stopped - sample.started, progress: sample.progress };
    };
  });
  let download;
  try {
    [download] = await Promise.all([
      page.waitForEvent("download", { timeout: 120000 }),
      form.execute.click({ timeout: 15000 }).then(() => { attempt.clickMs = Math.round(performance.now() - started); }),
    ]);
    attempt.downloadMs = Math.round(performance.now() - started);
  } finally {
    attempt.responsiveness = await page.evaluate(() => {
      const stop = window.__semioExportObservation;
      delete window.__semioExportObservation;
      return stop?.();
    }).catch(() => undefined);
  }
  const pdfPath = join(output, name);
  await download.saveAs(pdfPath);
  assert.equal(await download.failure(), null);
  const pixels = await assertPdfPainting(readFileSync(pdfPath), fixture.export.pages);
  (report.exportDurationsMs ??= {})[name] = Math.round(performance.now() - started);
  await setEngagement(false);
  return pixels;
};
await page.addInitScript(faults => {
  const NativeWorker = globalThis.Worker;
  globalThis.Worker = class extends NativeWorker {
    constructor(...arguments_) {
      super(...arguments_);
      this.addEventListener("message", event => {
        if (faults.includes(event.data?.kind)) console.error("Draw guest fault", JSON.stringify(event.data));
      });
      this.addEventListener("error", event => console.error("Draw worker error", event.message));
      this.addEventListener("messageerror", () => console.error("Draw worker message error"));
    }
  };
}, fixture.guestFaults);
try {
  console.log("[draw-browser] opening default Draw session");
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal((await state()).ready, fixture.ready, JSON.stringify(await state()));
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  const picker = page.locator('[id="playground.navbar.fixture"]').first();
  await picker.getByText(fixture.example.label, { exact: true }).waitFor({ state: "visible", timeout: 60000 });
  await waitLayers(fixture.minimumBootLayers, true);
  const before = (await state()).layers;
  await setEngagement(false);
  const canvasSurface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  report.bootPixels = await waitPainted(canvasSurface, fixture.bootPaint);
  const labels = report.locale === "de"
    ? { artifact: "Dokument", catalogue: "Katalog", inspection: "Inspektion", path: "Pfad" }
    : { artifact: "Artifact", catalogue: "Catalogue", inspection: "Inspection", path: "Path" };
  const openPanel = async (id, name) => {
    const button = page.locator(`button[id="${id}"]`).first();
    assert((await button.innerText()).includes(name), `Localized panel label required: ${name}`);
    const panel = page.locator(`[data-slot="panel"][id="framework.panelTab.${id}"]`).first();
    if (!(await panel.isVisible())) await button.click({ timeout: 15000 });
    await panel.waitFor({ state: "visible", timeout: 15000 });
    return panel;
  };
  const layersPanel = await openPanel("framework.panel.artifact", labels.artifact);
  assert.equal(await layersPanel.getByText(fixture.artifactPanelAddRow.labels[report.locale], { exact: true }).count(), 0, "The Artifact panel lists only the layer tree; layers are added through the Catalogue");
  const layerRow = layersPanel.locator(`[role="treeitem"][id="panel:framework.panel.artifact/${fixture.exampleLayer}"]`);
  await layerRow.click({ timeout: 15000 });
  await waitSelected(1);
  const inspectionPanel = await openPanel("framework.panel.inspection", labels.inspection);
  await inspectionPanel.locator(`[id*="/drawing-inspector."]`).first().waitFor({ state: "visible", timeout: 15000 });
  const cataloguePanel = await openPanel("framework.panel.catalogue", labels.catalogue);
  await cataloguePanel.getByText(labels.path, { exact: true }).first().waitFor({ state: "visible", timeout: 15000 });
  const kindSelector = '[id^="panel:framework.panel.catalogue/"][role="treeitem"]';
  await page.waitForFunction(({ selector, count }) =>
    (document.getElementById("framework.panelTab.framework.panel.catalogue")?.querySelectorAll(selector).length ?? 0) >= count,
  { selector: kindSelector, count: fixture.catalogueLayerKinds }, { timeout: 15000 });
  assert.equal(await cataloguePanel.locator(kindSelector).count(), fixture.catalogueLayerKinds, "The Catalogue lists exactly the draggable layer kinds");
  await openPanel("framework.panel.artifact", labels.artifact);
  await note("boot");
  await picker.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.example.label, exact: true }).waitFor({ state: "visible", timeout: 15000 });
  assert.deepEqual((await page.getByRole("option").allInnerTexts()).map(text => text.trim()), [fixture.emptyExample.labels[report.locale], fixture.example.label, fixture.blankExample.labels[report.locale]], "Draw advertises the empty document, Demo and Blank Drawing");
  await page.getByRole("option", { name: fixture.blankExample.labels[report.locale], exact: true }).click({ timeout: 15000 });
  await waitLayers(0);
  await waitSelected(0);
  await note("blank");
  await picker.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.example.label, exact: true }).click({ timeout: 15000 });
  await waitLayers(before);
  await waitSelected(0);
  assert((await picker.innerText()).includes(fixture.example.label));
  await note("example");
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  const press = async key => {
    await canvasSurface.focus();
    await page.keyboard.press(`${mod}+${key}`);
  };
  await layerRow.click({ timeout: 15000 });
  await waitSelected(1);
  await press("c");
  await note("copy");
  await press("v");
  await waitLayers(before + fixture.layerDelta);
  await waitSelected(1);
  await note("paste");
  await press("x");
  await waitLayers(before);
  await waitSelected(0);
  await note("cut");
  await openFolderCard();
  await page.locator('[id="framework.sync.folder.path"]').fill(folder);
  await page.getByRole("button", { name: /^(attach|verbinden)$/i }).click({ timeout: 15000 });
  await page.locator('[id="framework.sync.folder.path"]').waitFor({ state: "hidden", timeout: 15000 });
  await openFolderCard();
  await page.getByRole("button", { name: /^(detach|trennen)$/i }).waitFor({ state: "visible", timeout: 15000 });
  await closeSyncPanel();
  await note("attach");
  const eventPath = join(folder, ".semio", "events.semio");
  const beforeEventBytes = await initialEventLogBytes(eventPath);
  const beforePixels = await exportPdf("before.pdf");
  await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click({ timeout: 15000 });
  await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().click({ timeout: 15000 });
  for (const pressed of fixture.utilityPressStates) {
    await click(fixture.utility);
    await page.waitForFunction(({ id, pressed }) => {
      return document.getElementById(id)?.getAttribute("aria-pressed") === String(pressed);
    }, { id: fixture.utility, pressed }, { timeout: 15000 });
  }
  const rect = await canvas.boundingBox();
  assert(rect && rect.width > 0 && rect.height > 0, "Nonempty Draw canvas required");
  const [x0, y0] = fixture.gesture.from, [x1, y1] = fixture.gesture.to;
  await page.mouse.move(rect.x + rect.width * x0, rect.y + rect.height * y0);
  await page.mouse.down();
  await page.mouse.move(rect.x + rect.width * x1, rect.y + rect.height * y1, { steps: fixture.gesture.steps });
  await page.mouse.up();
  await waitLayers(before + fixture.layerDelta);
  await note("rectangle");
  await press("z");
  await waitLayers(before);
  await note("undo");
  await press("Shift+z");
  await waitLayers(before + fixture.layerDelta);
  await note("redo");
  await openFolderCard();
  await waitSaved();
  report.persistence = { folder, beforeEventBytes, eventLogBytes: statSync(eventPath).size };
  assert(report.persistence.eventLogBytes - beforeEventBytes >= fixture.persistence.minimumEventGrowthBytes, "Current rectangle/history events must grow the fresh folder log");
  await closeSyncPanel();
  await note("persisted");
  report.export = assertPdfDifference(beforePixels, await exportPdf("drawing.pdf"));
  await note("export");
  console.log("[draw-browser] reloading persisted document");
  await page.reload({ waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal((await state()).ready, fixture.ready, JSON.stringify(await state()));
  assert.equal((await state()).error, undefined, JSON.stringify(await state()));
  await click(fixture.persistence.reconnect);
  await waitStatus("layers", before + fixture.layerDelta, false, true);
  await openFolderCard();
  await page.getByRole("button", { name: /^(detach|trennen)$/i }).waitFor({ state: "visible", timeout: 15000 });
  await waitSaved();
  await closeSyncPanel();
  const restored = await exportPdf("reopened.pdf");
  report.restored = { width: restored.width, height: restored.height, digest: restored.digest };
  assert.deepEqual(report.restored, report.export.after, "The reopened drawing must render the same PDF pixels as the saved edit");
  await note("reload");
  assert.equal(report.documentLoads, fixture.documentLoads, "Only the journey may load the page");
  assert.deepEqual(report.steps.map(row => row.step), fixture.steps);
} catch (error) {
  report.failure ??= String(error);
  report.visibleAtFailure = await page.evaluate(() => ({
    focused: document.activeElement?.id,
    notices: [...document.querySelectorAll('[data-notice-code], [role="alert"]')].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim() })),
    replay: document.querySelector("[data-semio-history-reprojection-announcement]")?.textContent,
  })).catch(() => undefined);
  await page.screenshot({ path: join(output, "failure.png") }).catch(() => undefined);
  throw error;
} finally {
  writeReport();
  await browser.close();
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", terminate);
}
