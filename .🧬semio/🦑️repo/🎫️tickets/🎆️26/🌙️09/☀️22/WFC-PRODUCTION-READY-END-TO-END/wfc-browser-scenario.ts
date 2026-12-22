/** 🀄️ WFC acceptance inputs for the repository-owned browser journey. */
import { appendFileSync, readFileSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import type { Response } from "playwright";
import { incompleteStepProgress, pausedStepWitness, progressiveStepWitness, stepProgress, type StepPreview } from "./wfc-step-witness.ts";
import { bitmapPinProjection } from "./wfc-bitmap-pin-witness.ts";
import { graphHistoryObserved } from "./wfc-graph-history-witness.ts";
import { authoredCanvasSurface } from "./wfc-commit-trace.ts";
import { readSlotRows, SlotWitness, slotWindowKey } from "./wfc-graph-slot-witness";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { page, renderer, OUT, stamp, mod, currentLocale, cancelled, expectedReloads, setExpectedReloads, setProbeReloadAt } from "@semio-tech/framework-time-travel-ts/testing/state";
import { verdict, note } from "@semio-tech/framework-time-travel-ts/testing/report";
import { waitUntil, sleep } from "@semio-tech/framework-time-travel-ts/testing/page";
import { openHistory } from "@semio-tech/framework-time-travel-ts/testing/history";
import { closePanels, openTab, resolveDomId, waitForBoot } from "@semio-tech/framework-time-travel-ts/testing/chrome";
import { attachFolder } from "@semio-tech/framework-time-travel-ts/testing/history-session";
import { productLabelCataloguesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { resolveLabelV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import { click, clickCommandRow, clickUncovered, fillStagedArgument, submitStagedVerb, unfoldActionsRail, readShell, witness } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";

type Form = { action: string; args: Record<string, string>; window?: string };
type Workload = { forms: Form[]; slots?: { count: number; idPrefix: string; columns: number; spacing: number } };
type ReloadSurface = { window: string; surface: string; meaning: string };
type SurfaceWitness = { pixels: string; accessibility: string; geometry: string | null };
type Variant = { reloadSurfaces: ReloadSurface[]; variant: string; port: number; authorWindow: string; previewWindow: string; projection: "canvas" | "grid3d" | "wfc3d"; preview: string; forms: Form[]; workload: Workload; keep?: string; keepWindow?: string; examples: { directory: string; ids: string[] }; history: { form: Form } };
type Cases = { schema: string; timeoutMs: number; setupTimeoutMs: number; pauseHoldMs: number; acceptance: { steps: number[] }; variants: Variant[]; controlCoverage: { pause: string; abort: string; terminalRace: string } };
type Run = { scope: string; status: string; progress: string };
type Context = { folder: string; ledger: string[]; controlsPrepared: boolean; pinnedOutput: string | null; pinProjection: string | null; importedSlots: number | null };
const cases = JSON.parse(readFileSync(new URL("./wfc-browser-cases.json", import.meta.url), "utf8")) as Cases;
if (cases.schema !== "semio.wfc.browser-cases/v1" || cases.timeoutMs > 120000 || cases.setupTimeoutMs > 900000 || cases.controlCoverage.pause !== "observed-held-resumed" || cases.controlCoverage.abort !== "observed-active-aborted" || cases.controlCoverage.terminalRace !== "coverage-gap") throw new Error("WFC browser case contract");
const terminal = /^(Finalized|Abgeschlossen|Aborted|Abgebrochen|Faulted|Failed|Fehlgeschlagen)/u;
const finalized = /^(Finalized|Abgeschlossen)/u;
const ready = /^(Complete, ready to finalize|Fertig, bereit zum Abschließen)/u;

/** 🔭️ Chromium observes the public tool-run ARIA projection, independently of WFC's job implementation. */
async function readRun(): Promise<Run | null> {
  return page.evaluate(() => {
    const nodes = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].filter(node => !(node.getAttribute("data-ui-node-key") ?? "").startsWith("framework.toolRun.ready"));
    const node = nodes.at(-1);
    if (!node) return null;
    const scope = node.getAttribute("data-ui-node-key")!.slice(0, -7);
    const progress = document.querySelector('[data-ui-node-key="' + scope + '.progress"]');
    return { scope, status: (node.textContent ?? "").trim(), progress: progress?.getAttribute("aria-valuetext") ?? progress?.getAttribute("aria-valuenow") ?? "" };
  });
}

async function control(action: string, scope?: string): Promise<boolean> {
  const key = scope ? '[data-ui-node-key="' + scope + "." + action + '"]' : '[data-ui-node-key$=".' + action + '"]';
  return await click(page, key) === "ok";
}

async function runPanel(): Promise<boolean> {
  const panel = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"], [data-ui-node-key="framework.toolRun.ready.toolRunStart"]');
  if (await panel.first().isVisible()) return true;
  await openTab("framework.panel.toolRun");
  return (await waitUntil(() => panel.first().isVisible(), visible => visible, 2500, 100)).ok;
}

function renderedSurface(windowId: string, sceneId: string) {
  return page.locator('[data-surface-id="window:' + windowId + '"]:visible, [data-surface-id="' + sceneId + '"]:visible').first();
}

async function previewDigest(variant: Variant): Promise<string | null> {
  await closePanels();
  if (!(await activateWindow(variant.previewWindow))) return null;
  await page.mouse.move(0, 0);
  return surfaceDigest(variant.previewWindow, variant.preview, variant.projection === "canvas");
}

async function bitmapPins(variant: Variant, report = true): Promise<string | null> {
  const surface = renderedSurface(variant.previewWindow, variant.preview);
  const observed = await surface.evaluate(root => {
    const layers = (root.matches("[data-wfc-trace-layers]") ? root : root.querySelector("[data-wfc-trace-layers]"))?.getAttribute("data-wfc-trace-layers") ?? null;
    let ids: string[] = []; try { const parsed = JSON.parse(layers ?? "null"); if (Array.isArray(parsed)) ids = parsed.flatMap(row => typeof row?.id === "string" ? [row.id] : []); } catch {}
    return { layers, bytes: layers === null ? null : new TextEncoder().encode(layers).length, layerCount: ids.length, pinCount: ids.filter(id => id.startsWith("out-pin-")).length, idSample: ids.slice(0, 8), pinSample: ids.filter(id => id.startsWith("out-pin-")).slice(0, 8), notices: [...document.querySelectorAll("[data-notice-code]")].filter(node => node.getClientRects().length > 0).map(node => ({ code: node.getAttribute("data-notice-code"), text: (node.textContent ?? "").trim().slice(0, 500) })) };
  }, undefined, { timeout: 750 }).catch(() => null);
  const projection = bitmapPinProjection(observed?.layers ?? null);
  const progress = report ? await page.locator("progress, [role=progressbar]").evaluateAll(nodes => nodes.filter(node => node.getClientRects().length > 0).map(node => ({ text: (node.textContent ?? "").trim().slice(0, 200), value: node.getAttribute("value") ?? node.getAttribute("aria-valuenow"), max: node.getAttribute("max") ?? node.getAttribute("aria-valuemax"), label: node.getAttribute("aria-label") }))).catch(() => []) : [];
  if (report) note("bitmap.pin-layers.observation", { progress, bytes: observed?.bytes ?? null, layerCount: observed?.layerCount ?? null, pinCount: observed?.pinCount ?? null, idSample: observed?.idSample ?? [], pinSample: observed?.pinSample ?? [], notices: observed?.notices ?? [], projection });
  return projection;
}

async function bitmapPainted(variant: Variant): Promise<boolean> {
  const surface = renderedSurface(variant.previewWindow, variant.preview);
  return surface.evaluate(root => {
    const canvas = root instanceof HTMLCanvasElement ? root : root.querySelector("canvas");
    if (!canvas || !canvas.width || !canvas.height) return false;
    const copy = document.createElement("canvas"); copy.width = canvas.width; copy.height = canvas.height;
    const context = copy.getContext("2d", { willReadFrequently: true }); if (!context) return false;
    context.drawImage(canvas, 0, 0); const pixels = context.getImageData(0, 0, copy.width, copy.height).data;
    for (let i = 4; i < pixels.length; i += 4) if (pixels[i] !== pixels[0] || pixels[i + 1] !== pixels[1] || pixels[i + 2] !== pixels[2] || pixels[i + 3] !== pixels[3]) return true;
    return false;
  }, undefined, { timeout: 750 }).catch(() => false);
}

async function surfaceDigest(windowId: string, sceneId: string, readCanvas = false, stableScreenshotPath?: string): Promise<string | null> {
  const surface = renderedSurface(windowId, sceneId);
  if (!(await waitUntil(() => surface.count(), count => count > 0, 8000, 100)).ok) return null;
  let previous: string | null = null;
  const stable = await waitUntil(async () => {
    const pixels = readCanvas ? await surface.evaluate(element => {
      const candidates = element instanceof HTMLCanvasElement ? [element] : [...element.querySelectorAll("canvas")];
      const canvas = candidates.find(node => {
        const bounds = node.getBoundingClientRect();
        return node.width > 0 && node.height > 0 && bounds.width > 0 && bounds.height > 0 && getComputedStyle(node).visibility === "visible";
      });
      if (!canvas) return null;
      const image = canvas.toDataURL();
      return image === "data:," ? null : image;
    }).catch(() => null) : await surface.screenshot({ timeout: 8000 });
    if (pixels === null) return null;
    const current = createHash("sha256").update(pixels).digest("hex");
    const matches = current === previous;
    previous = current;
    if (matches && stableScreenshotPath && typeof pixels !== "string") writeFileSync(stableScreenshotPath, pixels);
    return matches ? current : null;
  }, digest => digest !== null, 8000, 250);
  return stable.ok ? stable.value : null;
}

async function grid2dCanvasObservation(variant: Variant, phase: string): Promise<void> {
  if (variant.variant !== "grid2d") return;
  const surface = renderedSurface(variant.previewWindow, variant.preview);
  const observation = await surface.evaluate(element => {
    const canvas = element instanceof HTMLCanvasElement ? element : element.querySelector("canvas");
    if (!canvas) return { error: "canvas absent" };
    const rect = canvas.getBoundingClientRect();
    const dimensions = { width: canvas.width, height: canvas.height, cssWidth: rect.width, cssHeight: rect.height, dpr: devicePixelRatio };
    try {
      const image = document.createElement("canvas");
      image.width = canvas.width; image.height = canvas.height;
      const context = image.getContext("2d", { willReadFrequently: true });
      if (!context) return { ...dimensions, error: "2d context unavailable" };
      context.drawImage(canvas, 0, 0);
      const pixels = context.getImageData(0, 0, image.width, image.height).data;
      const counts = new Map<string, number>();
      for (let i = 0; i < pixels.length; i += 4) {
        const color = Array.from(pixels.subarray(i, i + 4), value => value.toString(16).padStart(2, "0")).join("");
        counts.set(color, (counts.get(color) ?? 0) + 1);
      }
      return { ...dimensions, bare: counts.get("1e293bff") ?? 0, colors: [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12), png: image.toDataURL() };
    } catch (error) { return { ...dimensions, error: String(error) }; }
  }).catch(error => ({ error: String(error) }));
  const guestLayers = process.env.WFC_COMMIT_TRACE === "1" ? await surface.evaluate(element => (element.matches("[data-wfc-trace-layers]") ? element : element.querySelector("[data-wfc-trace-layers]"))?.getAttribute("data-wfc-trace-layers") ?? null).catch(() => null) : null;
  if (process.env.WFC_COMMIT_TRACE === "1") note("grid2d.preview.guest-layers." + phase, guestLayers === null ? { unavailable: true } : { bytes: Buffer.byteLength(guestLayers), sha256: createHash("sha256").update(guestLayers).digest("hex") });
  const { png, ...detail } = observation as typeof observation & { png?: string };
  const canvas = surface.locator("canvas").first();
  const inventory = await page.locator("canvas:visible").evaluateAll(canvases => canvases.map((canvas, index) => {
    const rect = canvas.getBoundingClientRect();
    return { index, width: canvas.width, height: canvas.height, x: rect.x, y: rect.y, cssWidth: rect.width, cssHeight: rect.height, nearestSurface: canvas.closest("[data-surface-id]")?.getAttribute("data-surface-id") ?? null };
  }));
  const screenshot = await canvas.screenshot({ timeout: 8000 }).catch(() => null);
  const composited = await surface.screenshot({ timeout: 8000 }).catch(() => null);
  if (screenshot) writeFileSync(join(OUT, `grid2d-${currentLocale}-${phase}-canvas.png`), screenshot);
  if (composited) writeFileSync(join(OUT, `grid2d-${currentLocale}-${phase}-composited.png`), composited);
  const visibleColors = screenshot ? await page.evaluate(async encoded => {
    const bytes = Uint8Array.from(atob(encoded), character => character.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const image = document.createElement("canvas"); image.width = bitmap.width; image.height = bitmap.height;
    const context = image.getContext("2d", { willReadFrequently: true });
    if (!context) { bitmap.close(); return null; }
    context.drawImage(bitmap, 0, 0); bitmap.close();
    const pixels = context.getImageData(0, 0, image.width, image.height).data;
    const counts = new Map<string, number>();
    for (let i = 0; i < pixels.length; i += 4) {
      const color = Array.from(pixels.subarray(i, i + 4), value => value.toString(16).padStart(2, "0")).join("");
      counts.set(color, (counts.get(color) ?? 0) + 1);
    }
    return { width: image.width, height: image.height, bare: counts.get("1e293bff") ?? 0, colors: [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12) };
  }, screenshot.toString("base64")).catch(() => null) : null;
  const telemetry = { ...detail, canvasDigest: png ? createHash("sha256").update(png).digest("hex") : null, visibleCanvasDigest: screenshot ? createHash("sha256").update(screenshot).digest("hex") : null, visibleColors, inventory, surfaceId: await surface.getAttribute("data-surface-id") };
  writeFileSync(join(OUT, `grid2d-${currentLocale}-${phase}-canvas.json`), JSON.stringify(telemetry, null, 2));
  note("grid2d.preview.canvas." + phase, telemetry);
}

async function worldProjection(variant: Variant): Promise<{ solved: number; total: number } | null> {
  const surface = renderedSurface(variant.previewWindow, variant.preview);
  if (!(await surface.count())) {
    await closePanels();
    if (!(await activateWindow(variant.previewWindow)) || !(await surface.count())) return null;
  }
  const status = JSON.parse(await surface.getAttribute("data-status-json") ?? "null");
  return status && Number.isInteger(status.solved) && Number.isInteger(status.cells) ? { solved: status.solved, total: status.cells } : null;
}

async function projection(variant: Variant, empty: string | null, solved: boolean): Promise<boolean> {
  if (variant.projection === "canvas") {
    const pixels = await previewDigest(variant);
    return pixels !== null && empty !== null && (solved ? pixels !== empty : pixels === empty);
  }
  const state = await worldProjection(variant);
  return state !== null && (solved ? state.solved > 0 && state.solved === state.total : state.solved === 0);
}

async function solvedPreviewIdentity(variant: Variant, empty: string | null): Promise<string | null> {
  if (variant.projection === "canvas") {
    const current = await previewDigest(variant);
    return empty !== null && current !== empty ? current : null;
  }
  await closePanels();
  if (!(await activateWindow(variant.previewWindow))) return null;
  const state = await worldProjection(variant);
  if (!state || state.solved === 0 || state.solved !== state.total) return null;
  const world = renderedSurface(variant.previewWindow, variant.preview);
  const meshes = await world.getAttribute("data-meshes-json");
  const instances = await world.getAttribute("data-instances-json");
  return meshes !== null && instances !== null ? createHash("sha256").update(JSON.stringify([state, meshes, instances])).digest("hex") : null;
}

export function dismissedPreviewWitness(removed: boolean, solved: string | null, rendered: string | null): boolean {
  return removed && solved !== null && rendered === solved;
}

async function recordFillDispatch(variant: Variant, phase: string, afterMs: number): Promise<void> {
  const turns = await page.evaluate(after => performance.getEntriesByType("measure").flatMap(entry => {
    if (!["semio.hop.arm", "semio.hop.invoke", "semio.hop.decode"].includes(entry.name) || entry.startTime < after) return [];
    const detail = (entry as PerformanceMeasure).detail;
    const action = detail?.actionId ?? detail?.action;
    return action === "commit-fill" || action === "commit-fill-solve" || action === "toolRunFinalize"
      ? [{ span: entry.name, start: entry.startTime, duration: entry.duration, detail }] : [];
  }), afterMs);
  note(variant.variant + "." + phase + ".completion-dispatch", turns);
}

async function refreshAfterEdit(variant: Variant, empty: string | null, context: Context): Promise<void> {
  const seed = variant.forms.find(form => Object.keys(form.args).includes("seed"));
  if (!verdict(variant.variant + ".revision.seed-form-available", seed !== undefined) || seed === undefined) return;
  if (!(await forms(variant, context, [{ ...seed, args: { seed: "4002" } }], "same-extent-revision"))) return;
  const staleHidden = await waitUntil(() => projection(variant, empty, false), value => value, 10000, 250);
  verdict(variant.variant + ".revision.hides-prior-solution", staleHidden.ok);
  await grid2dCanvasObservation(variant, "after-revision");
  const traceAfter = await page.evaluate(() => performance.now());
  const scope = await start(variant);
  if (!verdict(variant.variant + ".revision.refill-starts", scope !== null) || scope === null) return;
  const deadline = Date.now() + cases.timeoutMs;
  let run: Run | null = null;
  while (Date.now() < deadline && !cancelled.aborted) {
    await runPanel();
    run = await readRun();
    if (!run || run.scope !== scope || terminal.test(run.status)) break;
    if (ready.test(run.status)) await control("toolRunFinalize", scope);
    await sleep(25);
  }
  if (!verdict(variant.variant + ".revision.refill-completes", run?.scope === scope && finalized.test(run.status), { run })) return;
  const beforeFocus = variant.projection === "canvas" ? null : await worldProjection(variant);
  const restored = await waitUntil(() => solvedPreviewIdentity(variant, empty), value => value !== null, 10000, 250);
  verdict(variant.variant + ".revision.refill-renders-solution", restored.ok, { beforeFocus, projection: restored.value });
  await recordFillDispatch(variant, "revision", traceAfter);
}


async function stage(key: string, value: string): Promise<string> {
  const slider = page.locator('[id$=".arg.' + key + '"][role="slider"], [id$=".arg.' + key + '"] [role="slider"]').first();
  if (!(await slider.count())) return fillStagedArgument(page, key, value, "__unused_live_id__");
  await slider.focus();
  let current = Number(await slider.getAttribute("aria-valuenow"));
  for (let turn = 0; turn < 512 && current !== Number(value) && !cancelled.aborted; turn += 1) {
    await slider.press(current < Number(value) ? "ArrowRight" : "ArrowLeft");
    const next = Number(await slider.getAttribute("aria-valuenow"));
    if (current === next) break;
    current = next;
  }
  return key + "=" + current;
}

async function activateWindow(prefix: string): Promise<boolean> {
  const selector = '[data-slot="mode-dock-tab"][data-window-id^="' + prefix + '"]';
  const activeTab = page.locator(selector + '[data-active="true"]');
  if ((await activeTab.count()) === 0 && await clickUncovered(page, selector + ' [role="tab"]') !== "ok") return false;
  const active = await waitUntil(() => activeTab.count(), count => count > 0, 10000, 100);
  return active.ok;
}

async function authoredHistory() {
  const snapshot = await readShell(page);
  return witness({ ...snapshot, ledger: snapshot.ledger.filter(entry => windowedDocumentEntry(entry.id)) });
}

const historyLabels = (ledger: readonly string[]): string[] => ledger.map(row => row.replace(/^.*framework\.history\.entry\.\d+~?:/u, ""));
const windowedDocumentEntry = (id: string): boolean => id.includes("framework.history.commands␟framework.history.entry.") && !id.includes(".revert");

/** 📜️ Waits for the public History pane to expose an exact graph edit count. */
async function waitGraphAuthoredHistory(variant: Variant, expected: number | null, deadline: number, previous: readonly string[] = []) {
  let value = await authoredHistory(), panel = false, body = false, nextOpen = 0, lastSample = "", lastRecorded = 0;
  const started = Date.now();
  while (Date.now() < deadline && !cancelled.aborted) {
    panel = await page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.history"]').isVisible().catch(() => false);
    let opened: boolean | null = null;
    if (!panel && Date.now() >= nextOpen) {
      nextOpen = Date.now() + 3000;
      opened = await openHistory().catch(() => false);
      panel = await page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.history"]').isVisible().catch(() => false);
    }
    body = panel && await page.locator('[id="panel:framework.panel.history/framework.history.actions"]').isVisible().catch(() => false);
    if (body) value = await authoredHistory();
    const elapsedMs = Date.now() - started, signature = JSON.stringify({ panel, body, edits: value.edits, opened });
    if (signature !== lastSample || elapsedMs - lastRecorded >= 10000) {
      note(variant.variant + ".author.history-progress", { elapsedMs, panel, body, edits: value.edits, expected, opened });
      lastSample = signature; lastRecorded = elapsedMs;
    }
    if (graphHistoryObserved(panel, body, value.edits, expected, previous, historyLabels(value.ledger))) return { ok: true, value, panel, body, elapsedMs };
    await sleep(Math.min(500, Math.max(0, deadline - Date.now())));
  }
  return { ok: false, value, panel, body, elapsedMs: Date.now() - started };
}

async function forms(variant: Variant, context: Context, entries: Form[] = variant.forms, purpose = "author"): Promise<boolean> {
  const deadline = Date.now() + cases.setupTimeoutMs;
  for (const [index, form] of entries.entries()) {
    if (cancelled.aborted || Date.now() >= deadline) {
      verdict(variant.variant + "." + purpose + ".within-setup-bound", false, { prepared: index, requested: entries.length, boundMs: cases.setupTimeoutMs, cancelled: cancelled.aborted });
      return false;
    }
    const graph = variant.variant === "wfc2d" || variant.variant === "wfc3d";
    if (!(await openHistory())) await openHistory();
    const initial = graph ? await waitGraphAuthoredHistory(variant, null, Math.min(deadline, Date.now() + 180000)) : null;
    const before = initial?.value ?? await authoredHistory();
    if (initial && !initial.ok) { verdict(variant.variant + "." + purpose + ".history-ready", false, initial); return false; }
    await closePanels();
    const focused = await activateWindow(form.window ?? variant.authorWindow);
    let opened = await clickCommandRow(page, form.action);
    let lane = "command";
    if (opened === "absent") {
      await closePanels();
      await unfoldActionsRail(page);
      opened = await clickUncovered(page, '[data-slot="window-action-pane"] [id="action.' + form.action + '"]');
      lane = "action";
    }
    const filled: string[] = [];
    if (focused && opened === "ok") for (const [key, value] of Object.entries(form.args)) filled.push(await stage(key, value));
    const seated = filled.length === Object.keys(form.args).length && filled.every((read, index) => read === Object.entries(form.args)[index]!.join("="));
    const name = variant.variant + "." + purpose + ".form." + index + "." + form.action;
    if (!focused || opened !== "ok" || !seated) {
      const rail = await page.evaluate(() => [...document.querySelectorAll(`[data-slot=window-action-pane], [data-slot=window-pane-chrome-toggle], [id^="action."]`)].map(node => ({ id: node.id, label: node.getAttribute("aria-label"), expanded: node.getAttribute("aria-expanded"), disabled: node.getAttribute("aria-disabled"), text: node.textContent?.trim().slice(0, 400) })));
      verdict(name, false, { focused, opened, lane, filled, before, rail, submitted: "not attempted: public form was not seated" });
      return false;
    }
    const dispatchAfter = graph ? await page.evaluate(() => performance.now()) : 0;
    const submitted = await submitStagedVerb(page, form.action);
    await closePanels();
    if (!graph && !(await openHistory())) await openHistory();
    const changed = graph
      ? await waitGraphAuthoredHistory(variant, before.edits + 1, Math.min(deadline, Date.now() + 180000), historyLabels(before.ledger))
      : await waitUntil(authoredHistory, read => before.edits >= 0 && read.edits === before.edits + 1, 30000);
    const diagnostics = graph ? await page.evaluate(({ after, action }) => ({
      notices: [...document.querySelectorAll("[data-notice-code]")].filter(node => (node as HTMLElement).offsetParent !== null).map(node => ({ code: node.getAttribute("data-notice-code"), text: (node.textContent ?? "").trim().slice(0, 300) })),
      spans: performance.getEntriesByType("measure").flatMap(entry => { const detail = (entry as PerformanceMeasure).detail; return ["semio.hop.arm", "semio.hop.invoke", "semio.hop.decode"].includes(entry.name) && entry.startTime >= after && (detail?.actionId ?? detail?.action) === action ? [{ name: entry.name, duration: entry.duration, detail }] : []; }).slice(-20),
    }), { after: dispatchAfter, action: form.action }).catch(() => null) : null;
    if (!verdict(name, submitted === "ok" && changed.ok, { lane, filled, before, after: changed.value, submitted, diagnostics })) return false;
    context.ledger = changed.value.ledger;
  }
  return verdict(variant.variant + "." + purpose + ".within-setup-bound", Date.now() <= deadline, { prepared: entries.length, boundMs: cases.setupTimeoutMs });
}

/** 🧩️ Workload construction expands only public create-slot forms, never private guest state. */
export function controlWorkloadForms(variant: Variant, locale: string): Form[] {
  const entries = [...variant.workload.forms];
  const slots = variant.workload.slots;
  if (slots) for (let index = 0; index < slots.count; index += 1) entries.push({
    action: "create-slot",
    args: { id: slots.idPrefix + locale + "-" + index.toString().padStart(3, "0"), x: String((index % slots.columns) * slots.spacing), y: String(Math.floor(index / slots.columns) * slots.spacing), width: "1", height: "1" },
  });
  return entries;
}

async function start(variant: Variant): Promise<string | null> {
  await closePanels();
  if (!(await activateWindow(variant.authorWindow))) return null;
  const tool = page.locator('[id="tool.fill"]').first();
  if (!(await tool.isVisible())) await click(page, '[id="framework.category.tool"]');
  if (!(await waitUntil(() => tool.isVisible(), visible => visible, 8000, 100)).ok) {
    note(variant.variant + ".fill.tool-missing", { rows: await page.locator('[id^="tool."]').evaluateAll(rows => rows.map(row => row.id)) });
    return null;
  }
  if (await tool.getAttribute("aria-selected") !== "true") await tool.click({ timeout: 8000 });
  const selected = await waitUntil(() => tool.getAttribute("aria-selected"), value => value === "true", 5000, 100);
  if (!selected.ok) return null;
  await runPanel();
  const previous = (await readRun())?.scope;
  const started = await control("toolRunStart", "framework.toolRun.ready")
    || (previous !== undefined && await control("toolRunStart", previous));
  if (!started) {
    note(variant.variant + ".fill.keyboard-start", await page.evaluate(() => [...document.querySelectorAll('[id="tool.fill"], [data-slot="panel"], [data-ui-node-key^="framework.toolRun"]')].map(e => ({ id: e.id, key: e.getAttribute("data-ui-node-key"), pressed: e.getAttribute("aria-pressed"), selected: e.getAttribute("aria-selected"), text: e.textContent?.trim().slice(0, 100) }))));
    await page.keyboard.press(mod + "+Enter");
  }
  const began = await waitUntil(readRun, run => run !== null && run.scope !== previous, 10000, 16);
  return began.ok ? began.value!.scope : null;
}

/** ⏸️ The same running operation must remain paused at a stable, strictly incomplete count. */
export function pausedIncompleteWitness(scope: string, running: Run | null, first: Run | null, second: Run | null, total: number): boolean {
  if (!running || running.scope !== scope || !/^(Running|Läuft)/u.test(running.status) || !first || !second || first.scope !== scope || second.scope !== scope || !/^(Paused|Pausiert)/u.test(first.status) || !/^(Paused|Pausiert)/u.test(second.status) || first.progress !== second.progress) return false;
  const count = /(\d+)\s+(?:of|von)\s+(\d+)/u.exec(first.progress);
  return count !== null && Number(count[2]) === total && total > 0 && Number(count[1]) < total;
}

export function bitmapPinnedWitness(empty: string | null, pinned: string | null, reopened: string | null): { authored: boolean; reopened: boolean } {
  const authored = empty !== null && pinned !== null && pinned !== empty;
  return { authored, reopened: authored && reopened !== null && reopened === pinned };
}

/** 🔭️ A slow graph may mount its public preview after the first canvas sample. */
async function graphPreviewBaseline(variant: Variant): Promise<string | null> {
  const started = Date.now();
  const result = await waitUntil(() => previewDigest(variant).catch(() => null), value => value !== null, 60000, 500);
  if (!result.ok) {
    const observation = await page.evaluate(({ windowId, surfaceId }) => {
      const windows = [...document.querySelectorAll<HTMLElement>('[data-window-id]')].filter(node => node.dataset.windowId === windowId).map(node => ({ id: node.dataset.windowId, active: node.getAttribute("data-active"), rect: (() => { const r = node.getBoundingClientRect(); return { width: r.width, height: r.height }; })() }));
      const surfaces = [...document.querySelectorAll<HTMLElement>('[data-surface-id]')].filter(node => node.dataset.surfaceId === surfaceId).map(node => ({ id: node.dataset.surfaceId, rect: (() => { const r = node.getBoundingClientRect(); return { width: r.width, height: r.height }; })(), canvases: [...(node instanceof HTMLCanvasElement ? [node] : node.querySelectorAll("canvas"))].map(canvas => { const r = canvas.getBoundingClientRect(); return { width: canvas.width, height: canvas.height, cssWidth: r.width, cssHeight: r.height, visibility: getComputedStyle(canvas).visibility }; }) }));
      return { windowCount: windows.length, windows, surfaceCount: surfaces.length, surfaces };
    }, { windowId: variant.previewWindow, surfaceId: variant.preview }).catch(error => ({ error: String(error) }));
    note("wfc2d.preview.baseline-diagnostic", { boundMs: 60000, elapsedMs: Date.now() - started, observation });
  }
  return result.ok ? result.value : null;
}

/** 🎞️ Samples the existing visible preview without closing the scoped run controls. */
async function pausedPreviewIdentity(variant: Variant): Promise<string | null> {
  const surface = renderedSurface(variant.previewWindow, variant.preview);
  if (!(await surface.count())) return null;
  if (variant.projection !== "canvas") {
    const projection = await surface.evaluate(root => {
      const meshes = root.getAttribute("data-meshes-json"), instances = root.getAttribute("data-instances-json");
      return meshes === null && instances === null ? null : JSON.stringify([meshes, instances]);
    }).catch(() => null);
    if (projection !== null) return createHash("sha256").update(projection).digest("hex");
  }
  return surfaceDigest(variant.previewWindow, variant.preview, variant.projection === "canvas").catch(() => null);
}

async function solve(variant: Variant, context: Context): Promise<void> {
  const empty = variant.variant === "wfc2d" ? await graphPreviewBaseline(variant) : await previewDigest(variant);
  verdict(variant.variant + ".preview.visible-before-solve", empty !== null);
  if (process.env.WFC_COMMIT_TRACE === "1" && variant.variant === "grid2d") page.on("console", message => { if (message.text().startsWith("[wfc-commit-trace]")) note("grid2d.commit.trace", message.text()); });
  await grid2dCanvasObservation(variant, "before-fill");
  const progressiveEmpty = await pausedPreviewIdentity(variant);
  await openHistory();
  const before = await authoredHistory();
  const startedAt = Date.now();
  const traceAfter = await page.evaluate(() => performance.now());
  const started = await start(variant);
  if (!verdict(variant.variant + ".fill.start", started !== null) || started === null) return;
  const scope = started;
  const observations = new Set<string>();
  let pauseRequested = false;
  let pauseObserved = false;
  let pauseRaceRecorded = false;
  let resumed = false;
  let stepped = false;
  const stepSamples: StepPreview[] = [];
  const deadline = startedAt + cases.timeoutMs;
  let run: Run | null = null;
  while (Date.now() < deadline && !cancelled.aborted) {
    run = await readRun();
    if (!run || run.scope !== scope) break;
    if (run.progress) observations.add(run.progress);
    if (!pauseRequested && !pauseRaceRecorded && (terminal.test(run.status) || ready.test(run.status))) {
      pauseRaceRecorded = true;
      note(variant.variant + ".fill.pause-raced-with-completion", { run, requested: false, coverage: "gap: the workload completed before a pause was observed" });
    }
    if (!pauseRequested && !terminal.test(run.status) && !ready.test(run.status)) {
      pauseRequested = await control("toolRunPause", scope);
      if (pauseRequested) {
        const held = await waitUntil(readRun, value => value?.scope === scope && (/^(Paused|Pausiert)/u.test(value.status) || terminal.test(value.status) || ready.test(value.status)), 5000, 25);
        await sleep(cases.pauseHoldMs);
        const later = await readRun();
        if (held.value?.progress) observations.add(held.value.progress);
        if (held.value && later && (terminal.test(held.value.status) || ready.test(held.value.status) || terminal.test(later.status) || ready.test(later.status))) {
          pauseRaceRecorded = true;
          note(variant.variant + ".fill.pause-raced-with-completion", { held: held.value, later, coverage: "gap: active pause/resume was not observed" });
        } else {
          pauseObserved = held.ok && held.value?.scope === scope && later?.scope === scope && /^(Paused|Pausiert)/u.test(held.value.status) && /^(Paused|Pausiert)/u.test(later.status) && held.value.progress === later.progress;
          verdict(variant.variant + ".fill.pause-holds", pauseObserved, { held: held.value, later });
          if (pauseObserved) {
            let beforeStep = later;
            const firstProgress = incompleteStepProgress(beforeStep);
            if (firstProgress !== null) { const identity = await pausedPreviewIdentity(variant); stepSamples.push({ progress: firstProgress, identity: progressiveEmpty === null || identity === progressiveEmpty ? null : identity }); }
            for (let attempt = 0; attempt < 2; attempt++) {
              const clicked = await control("toolRunStep", scope);
              const previous = stepProgress(beforeStep);
              const advanced = clicked && previous !== null ? await waitUntil(readRun, value => value?.scope === scope && /^(Paused|Pausiert)/u.test(value.status) && (stepProgress(value) ?? -1) > previous, 10000, 50) : null;
              if (!advanced?.ok || !advanced.value) { note(variant.variant + ".fill.step-gap", { attempt, clicked, before: beforeStep, after: advanced?.value ?? null }); break; }
              await sleep(cases.pauseHoldMs);
              const afterHold = await readRun();
              const witnessed = pausedStepWitness(scope, beforeStep, advanced.value, afterHold);
              stepped ||= witnessed;
              const progress = incompleteStepProgress(advanced.value);
              if (witnessed && progress !== null) { const identity = await pausedPreviewIdentity(variant); stepSamples.push({ progress, identity: progressiveEmpty === null || identity === progressiveEmpty ? null : identity }); }
              if (!witnessed) break;
              beforeStep = afterHold;
            }
          }
          resumed = await control("toolRunResume", scope);
          verdict(variant.variant + ".fill.resume", resumed);
        }
      }
      run = await readRun();
      if (!run || run.scope !== scope) break;
    }
    if (ready.test(run.status)) await control("toolRunFinalize", scope);
    if (terminal.test(run.status)) break;
    await sleep(25);
  }
  const completed = run?.scope === scope && finalized.test(run.status) && Date.now() <= deadline;
  if (!completed) await control("toolRunAbort", scope);
  verdict(variant.variant + ".fill.completes-within-bound", completed, { run, boundMs: cases.timeoutMs });
  verdict(variant.variant + ".fill.progress-visible", observations.size > 0, { observations: [...observations].slice(0, 12) });
  verdict(variant.variant + ".fill.progress-advances", observations.size > 1, { observations: [...observations].slice(0, 12) });
  verdict(variant.variant + ".fill.pause-resume-observed", pauseObserved && resumed, { pauseRequested, pauseObserved, resumed });
  verdict(variant.variant + ".fill.step-observed", stepped, { scope, samples: stepSamples });
  verdict(variant.variant + ".fill.progressive-preview", progressiveStepWitness(stepSamples), { scope, samples: stepSamples });
  if (!pauseObserved || !resumed) note(variant.variant + ".fill.pause-coverage-gap", { reason: "positive paused hold and resume were not both observed on the configured workload; completion is separate coverage" });
  if (context.importedSlots !== null) {
    const total = context.importedSlots;
    const progress = [...observations];
    const observed = progress.some(value => new RegExp(`\\d+ (?:of|von) ${total}(?:\\D|$)`, "u").test(value));
    const world = !observed && variant.projection === "wfc3d" ? await worldProjection(variant) : null;
    verdict(variant.variant + ".fill.imported-workload-size", observed || world?.total === total, { total, progress, world });
  }
  if (!completed) return;
  const rendered = await waitUntil(() => solvedPreviewIdentity(variant, empty), value => value !== null, 10000, 250);
  verdict(variant.variant + ".fill.renders-solution", rendered.ok);
  await grid2dCanvasObservation(variant, "solved");
  const digest = rendered.ok ? rendered.value : null;
  await runPanel();
  const dismissed = await control("toolRunDismiss", scope);
  const removed = dismissed && (await waitUntil(readRun, run => run?.scope !== scope, 10000, 100)).ok;
  if (variant.variant === "grid2d") await grid2dCanvasObservation(variant, "after-dismiss").catch(error => note("grid2d.preview.canvas.after-dismiss", { error: String(error) }));
  const afterDismiss = await waitUntil(() => solvedPreviewIdentity(variant, empty), value => dismissedPreviewWitness(removed, digest, value), 10000, 250);
  if (variant.variant === "grid2d") await grid2dCanvasObservation(variant, "after-dismiss-settled").catch(error => note("grid2d.preview.canvas.after-dismiss-settled", { error: String(error) }));
  const retained = afterDismiss.ok ? afterDismiss.value : null;
  verdict(variant.variant + ".fill.preview-retained-after-dismiss", afterDismiss.ok, { digest, retained: afterDismiss.value, dismissed, removed });
  await recordFillDispatch(variant, "fill", traceAfter);
  await openHistory();
  const after = await authoredHistory();
  verdict(variant.variant + ".fill.read-only", after.edits >= 0 && after.edits === before.edits, { before, after });
  const abortScope = await start(variant);
  const abortState = await readRun();
  let active = abortScope !== null && abortState?.scope === abortScope && !terminal.test(abortState.status) && !ready.test(abortState.status);
  if (variant.variant === "wfc2d" && abortScope !== null && active) {
    const running = await waitUntil(readRun, value => value?.scope === abortScope && (/^(Running|Läuft)/u.test(value.status) || terminal.test(value.status) || ready.test(value.status)), 5000, 25);
    const requested = running.ok && /^(Running|Läuft)/u.test(running.value?.status ?? "") && await control("toolRunPause", abortScope);
    const held = requested ? await waitUntil(readRun, value => value?.scope === abortScope && (/^(Paused|Pausiert)/u.test(value.status) || terminal.test(value.status) || ready.test(value.status)), 5000, 25) : null;
    if (held?.ok && /^(Paused|Pausiert)/u.test(held.value?.status ?? "")) await sleep(cases.pauseHoldMs);
    const later = await readRun();
    active = !!held?.ok && pausedIncompleteWitness(abortScope, running.value, held.value, later, context.importedSlots ?? variant.workload.slots?.count ?? 0);
    verdict(variant.variant + ".fill.abort-paused-incomplete", active, { requested, running: running.value, held: held?.value ?? null, later });
  }
  let abortObserved = false;
  if (abortScope && abortState?.scope === abortScope && (terminal.test(abortState.status) || ready.test(abortState.status))) {
    note(variant.variant + ".fill.abort-raced-with-completion", { run: abortState, coverage: "gap: active-work cancellation was not observed" });
    if (ready.test(abortState.status)) {
      const requested = await control("toolRunAbort", abortScope);
      const aborted = await waitUntil(readRun, value => value?.scope === abortScope && /^(Aborted|Abgebrochen)/u.test(value.status), 10000, 25);
      verdict(variant.variant + ".fill.abort-before-finalize", requested && aborted.ok, { before: abortState, run: aborted.value, coverage: "completed-result abort only; active-work cancellation is not claimed" });
    }
  } else if (active) {
    const requested = await control("toolRunAbort", abortScope!);
    const aborted = await waitUntil(readRun, value => value?.scope === abortScope && /^(Aborted|Abgebrochen)/u.test(value.status), 10000, 25);
    abortObserved = requested && aborted.ok;
    verdict(variant.variant + ".fill.abort", abortObserved, { before: abortState, run: aborted.value });
    await openHistory();
    const abortedHistory = await authoredHistory();
    const sameLedger = variant.variant !== "wfc2d" || JSON.stringify(historyLabels(abortedHistory.ledger)) === JSON.stringify(historyLabels(after.ledger));
    verdict(variant.variant + ".fill.abort-writes-nothing", abortObserved && abortedHistory.edits >= 0 && abortedHistory.edits === after.edits && sameLedger, { before: after, after: abortedHistory, sameLedger });
    const afterAbort = await waitUntil(() => solvedPreviewIdentity(variant, empty), value => dismissedPreviewWitness(abortObserved, retained, value), 10000, 250);
    verdict(variant.variant + ".fill.abort-preserves-prior-preview", afterAbort.ok, { retained, afterAbort: afterAbort.value });
  }
  verdict(variant.variant + ".fill.active-abort-observed", active && abortObserved, { scope: abortScope, before: abortState });
  if (!active || !abortObserved) note(variant.variant + ".fill.abort-coverage-gap", { reason: "the configured workload was not observed active and then aborted; aborting a completed result is separate coverage" });
  await openHistory();
  const afterControls = await authoredHistory();
  verdict(variant.variant + ".fill.control-runs-read-only", afterControls.edits >= 0 && afterControls.edits === after.edits, { before: after, after: afterControls });
  await refreshAfterEdit(variant, empty, context);
  await openHistory();
  const afterRevision = await authoredHistory();
  if (variant.keep) {
    await closePanels();
    const focused = await activateWindow(variant.keepWindow!);
    await unfoldActionsRail(page);
    const selector = '[data-slot="window-action-pane"] [id="action.' + variant.keep + '"]';
    const target = await page.locator(selector).evaluateAll(nodes => nodes.map(node => ({ tag: node.tagName, role: node.getAttribute("role"), ariaDisabled: node.getAttribute("aria-disabled"), disabled: node.hasAttribute("disabled"), visible: node.getClientRects().length > 0 && getComputedStyle(node).visibility === "visible", text: (node.textContent ?? "").trim(), rect: (() => { const r = node.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })() })));
    const dispatchAfter = await page.evaluate(() => performance.now());
    const kept = await clickUncovered(page, selector);
    await sleep(250);
    const immediate = await page.evaluate(({ after, action }) => ({
      dialogs: [...document.querySelectorAll('[role="dialog"], [role="alertdialog"]')].filter(node => (node as HTMLElement).offsetParent !== null).map(node => ({ text: (node.textContent ?? "").trim().slice(0, 600), buttons: [...node.querySelectorAll("button")].map(button => ({ text: (button.textContent ?? "").trim(), label: button.getAttribute("aria-label"), disabled: button.disabled })) })),
      spans: performance.getEntriesByType("measure").flatMap(entry => { const detail = (entry as PerformanceMeasure).detail; return ["semio.hop.arm", "semio.hop.invoke", "semio.hop.decode"].includes(entry.name) && entry.startTime >= after && (detail?.actionId ?? detail?.action) === action ? [{ name: entry.name, duration: entry.duration, detail }] : []; }),
    }), { after: dispatchAfter, action: variant.keep });
    note(variant.variant + ".keep-preview.immediate", { focused, kept, target, immediate });
    await openHistory();
    const pinned = await waitUntil(authoredHistory, read => afterRevision.edits >= 0 && read.edits === afterRevision.edits + 1, 30000);
    if (verdict(variant.variant + ".keep-preview-authors-pins", focused && kept === "ok" && pinned.ok, { focused, kept, target, immediate, before: afterRevision, after: pinned.value })) context.ledger = pinned.value.ledger;
    if (variant.variant === "bitmap") {
      if (process.env.WFC_CANVAS_WITNESS === "1") {
        await closePanels();
        await activateWindow(variant.previewWindow);
        const projected = await waitUntil(() => bitmapPins(variant, false), value => value !== null, 90000, 500);
        context.pinProjection = projected.value;
        await bitmapPins(variant);
        note("bitmap.pin-layers.settled", { phase: "after-pin", boundMs: 90000, ok: projected.ok, projection: projected.value });
      }
      const painted = await waitUntil(() => bitmapPainted(variant), value => value, 10000, 250);
      verdict("bitmap.keep-preview-canvas-painted", painted.ok, { nonuniform: painted.value });
      const output = await waitUntil(() => previewDigest(variant), value => bitmapPinnedWitness(empty, value, null).authored, 10000, 250);
      const witnessed = focused && kept === "ok" && pinned.ok && output.ok;
      context.pinnedOutput = witnessed ? output.value : null;
      verdict("bitmap.keep-preview-renders-authored-pins", witnessed, { empty, pinned: output.value });
      if (process.env.WFC_CANVAS_WITNESS === "1") {
        verdict("bitmap.keep-preview-complete-pin-projection", witnessed && context.pinProjection !== null, { projection: context.pinProjection, expectedPins: 4096 });
      }
    }
  }
  note(variant.variant + ".solve-persistence", { authored: "model, seed and pins", preview: "ephemeral/derived", bitmapPinSolution: variant.keep ?? "not applicable" });
}

/** 🔎️ Public pixels and accessibility labels witness authored rendering without reading guest state. */
async function surfaceWitness(target: ReloadSurface, readCanvas = false, stableScreenshotPath?: string): Promise<SurfaceWitness | null> {
  await closePanels();
  if (!(await activateWindow(target.window))) return null;
  await page.mouse.move(0, 0);
  const surface = renderedSurface(target.window, target.surface);
  if (!(await surface.count())) return null;
  const accessibility = await surface.evaluate((root: Element) => JSON.stringify([root, ...root.querySelectorAll('[role], [aria-label], [aria-valuetext], [data-ui-node-key]')].map(node => ({
    role: node.getAttribute("role"),
    label: node.getAttribute("aria-label"),
    value: node.getAttribute("aria-valuetext"),
    text: node.children.length === 0 ? (node.textContent ?? "").trim() : "",
  }))));
  const meshProjection = await surface.evaluate(root => {
    const meshes = root.getAttribute("data-meshes-json");
    const instances = root.getAttribute("data-instances-json");
    return meshes === null && instances === null ? null : JSON.stringify([meshes, instances]);
  });
  let geometry = meshProjection === null ? null : createHash("sha256").update(meshProjection).digest("hex");
  if (process.env.WFC_CANVAS_WITNESS === "1" && authoredCanvasSurface(target.surface)) {
    const witness = await surface.evaluate((root, bitmapInput) => {
      const layers = (root.matches("[data-wfc-trace-layers]") ? root : root.querySelector("[data-wfc-trace-layers]"))?.getAttribute("data-wfc-trace-layers") ?? null;
      const canvas = root instanceof HTMLCanvasElement ? root : root.querySelector("canvas");
      if (!layers || !canvas || !canvas.width || !canvas.height) return null;
      try {
        const records = JSON.parse(layers);
        if (!Array.isArray(records) || !records.length) return null;
        if (bitmapInput && !records.some(layer => typeof layer.id === "string" && /^in-\d+-\d+$/u.test(layer.id))) return null;
        const image = document.createElement("canvas"); image.width = canvas.width; image.height = canvas.height;
        const context = image.getContext("2d", { willReadFrequently: true }); if (!context) return null;
        context.drawImage(canvas, 0, 0); const data = context.getImageData(0, 0, image.width, image.height).data;
        let nonblank = false; for (let i = 4; i < data.length; i += 4) if (data[i] !== data[0] || data[i + 1] !== data[1] || data[i + 2] !== data[2] || data[i + 3] !== data[3]) { nonblank = true; break; }
        return nonblank ? layers : null;
      } catch { return null; }
    }, target.surface === "wfc.bitmap.input").catch(() => null);
    if (witness === null) return null;
    geometry = createHash("sha256").update(witness).digest("hex");
  }
  if (target.surface === "wfc.graph") {
    const frame = await graphFrame(surface);
    if (frame === null) return null;
    if (stableScreenshotPath) writeFileSync(stableScreenshotPath, frame);
    return { pixels: createHash("sha256").update(frame).digest("hex"), accessibility, geometry };
  }
  const pixels = await surfaceDigest(target.window, target.surface, readCanvas, stableScreenshotPath);
  if (pixels === null) return null;
  return { pixels, accessibility, geometry };
}

/** 🕸️ Captures every public virtual slot row after focusing its graph window. */
/** 📷️ Reads the live graph paint without moving the viewport. */
async function graphFrame(graph: ReturnType<typeof renderedSurface>): Promise<Buffer | null> {
  const painted = await graph.evaluate(root => {
    const image = document.createElement("canvas");
    for (const source of root.querySelectorAll("canvas")) {
      const bounds = source.getBoundingClientRect();
      const style = getComputedStyle(source);
      if (!source.width || !source.height || !bounds.width || !bounds.height || style.visibility !== "visible" || style.opacity === "0") continue;
      image.width = source.width;
      image.height = source.height;
      const context = image.getContext("2d", { willReadFrequently: true });
      if (!context) return null;
      try {
        context.drawImage(source, 0, 0);
        const pixels = context.getImageData(0, 0, image.width, image.height).data;
        for (let i = 4; i < pixels.length; i += 4) {
          if (pixels[i] !== pixels[0] || pixels[i + 1] !== pixels[1] || pixels[i + 2] !== pixels[2] || pixels[i + 3] !== pixels[3]) return image.toDataURL();
        }
      } catch {
        continue;
      }
    }
    return null;
  }, undefined, { timeout: 5000 }).catch(() => null);
  const png = painted?.match(/^data:image\/png;base64,(.+)$/u)?.[1];
  if (png) return Buffer.from(png, "base64");

  const canvas = graph.locator("canvas:visible").first();
  if (!await canvas.isVisible()) return null;
  const clip = await canvas.evaluate(element => {
    const bounds = element.getBoundingClientRect();
    const left = Math.max(0, Math.ceil(bounds.left));
    const top = Math.max(0, Math.ceil(bounds.top));
    const right = Math.min(innerWidth, Math.floor(bounds.right));
    const bottom = Math.min(innerHeight, Math.floor(bounds.bottom));
    if (right <= left || bottom <= top) return null;
    return { x: left, y: top, width: right - left, height: bottom - top };
  }, undefined, { timeout: 5000 }).catch(() => null);
  if (clip === null) return null;
  const screenshot = await page.screenshot({ clip, timeout: 8000 });
  const live = await page.evaluate(async encoded => {
    const bytes = Uint8Array.from(atob(encoded), character => character.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const image = document.createElement("canvas");
    image.width = bitmap.width;
    image.height = bitmap.height;
    const context = image.getContext("2d", { willReadFrequently: true });
    if (!context) { bitmap.close(); return false; }
    context.drawImage(bitmap, 0, 0);
    bitmap.close();
    const pixels = context.getImageData(0, 0, image.width, image.height).data;
    for (let i = 4; i < pixels.length; i += 4) {
      if (pixels[i] !== pixels[0] || pixels[i + 1] !== pixels[1] || pixels[i + 2] !== pixels[2] || pixels[i + 3] !== pixels[3]) return true;
    }
    return false;
  }, screenshot.toString("base64"));
  return live ? screenshot : null;
}

async function graphSlotGeometry(variant: Variant, target: ReloadSurface, phase: string): Promise<string | null> {
  if (variant.variant !== "wfc2d" && variant.variant !== "wfc3d") return null;
  const absent = (reason: string, observations?: unknown) => {
    note(variant.variant + ".reload.graph-witness-unavailable", { phase, reason, observations });
    return null;
  };
  await closePanels();
  if (!await activateWindow(target.window)) return absent("graph window could not be activated");
  const graph = renderedSurface(target.window, target.surface);
  const label = await graph.evaluate(root => {
    const diagram = root.matches('[aria-roledescription]') ? root : root.querySelector('[aria-roledescription]');
    return diagram?.getAttribute("aria-label") ?? "";
  }).catch(() => "");
  if (!/\b256\b/u.test(label)) return absent("graph slot count was unavailable", { label });
  const panel = page.locator('[id="framework.panelTab.framework.panel.artifact"]');
  if (!await panel.isVisible()) await openTab("framework.panel.artifact");
  if (!(await waitUntil(() => panel.isVisible(), value => value, 3000, 100)).ok) {
    await openTab("framework.panel.artifact");
    if (!(await waitUntil(() => panel.isVisible(), value => value, 10000, 200)).ok) return absent("Document panel was unavailable");
  }
  const key = slotWindowKey(variant.variant);
  const section = panel.locator('[data-slot="tree-section-row"][id="panel:framework.panel.artifact/' + key + '"]');
  if (await section.getAttribute("aria-expanded", { timeout: 5000 }) === "false") await section.click({ timeout: 5000 });
  const window = panel.locator('[data-tree-window-key="' + key + '"]');
  if (!(await waitUntil(() => window.count(), count => count === 1, 15000, 200)).ok) return absent("public slot tree was unavailable");
  const total = Number(await window.getAttribute("data-tree-window-total"));
  if (total !== 256) return absent("public slot count was unexpected", { total });
  const witness = new SlotWitness(variant.variant === "wfc2d" ? 2 : 3);
  const deadline = Date.now() + 60000;
  for (let turn = 0; turn < 1024 && Date.now() < deadline && !cancelled.aborted; turn++) {
    witness.add(await window.evaluate(readSlotRows));
    const missing = witness.firstMissing();
    if (missing === null) return createHash("sha256").update(JSON.stringify(witness.complete())).digest("hex");
    const moved = await window.evaluate((element, index) => {
      let parent = element.parentElement;
      while (parent && !(/^(auto|scroll)$/u.test(getComputedStyle(parent).overflowY) && parent.scrollHeight > parent.clientHeight)) parent = parent.parentElement;
      if (!parent) return false;
      const box = element.getBoundingClientRect();
      const bounds = parent.getBoundingClientRect();
      parent.scrollTop += box.top - bounds.top + box.height * (index / 256) - parent.clientHeight / 3;
      parent.dispatchEvent(new Event("scroll"));
      return true;
    }, missing);
    if (!moved) return absent("public slot tree could not scroll", { firstMissing: missing });
    await sleep(150);
  }
  return absent("public slot geometry sampling reached its bound", { firstMissing: witness.firstMissing() });
}

function captureArchiveDiagnostics(purpose: string): void {
  const path = join(OUT, `archive-${purpose}-${stamp}-${currentLocale}.ndjson`);
  page.on("console", message => {
    const text = message.text();
    if (/archive load made no progress|folder read-back could not be restored|plugin\.document-load\.failed|DocumentArchiveFaultError/u.test(text)) appendFileSync(path, JSON.stringify({ type: message.type(), text }) + "\n");
  });
}

/** 🔎️ Record the public Document tree while its virtual window is seated at Tiles. */
export function documentTreeObservation(): unknown {
  const panel = document.querySelector<HTMLElement>('[id="framework.panelTab.framework.panel.artifact"]');
  const describe = (element: Element) => ({ id: element.id, slot: element.getAttribute("data-slot"), role: element.getAttribute("role"), expanded: element.getAttribute("aria-expanded"), text: (element.textContent ?? "").trim().slice(0, 300) });
  const row = panel?.querySelector<HTMLElement>('[id="panel:framework.panel.artifact/tile:scenario-tile"]');
  const scenario = row ? { id: row.id, exactText: [...row.querySelectorAll("*")].filter(element => element.children.length === 0 && element.textContent?.trim() === "Scenario").map(element => element.textContent!.trim()), markup: row.outerHTML.slice(0, 4000) } : null;
  return { panel: panel ? describe(panel) : null, rows: panel ? [...panel.querySelectorAll('[data-slot="tree-section-row"], [data-slot="tree-item-row"]')].slice(0, 150).map(describe) : [], scenario };
}

async function observeDocumentTiles(variant: Variant, phase: string): Promise<void> {
  if (variant.variant !== "wfc2d" && variant.variant !== "wfc3d") return;
  try {
    await closePanels();
    await openTab("framework.panel.artifact");
    const panel = page.locator('[id="framework.panelTab.framework.panel.artifact"]');
    const heading = panel.getByText(currentLocale === "de" ? "Kacheln" : "Tiles", { exact: true });
    const seated = await waitUntil(() => heading.count(), count => count === 1, 30000, 250);
    const count = seated.value;
    if (count === 1) {
      await heading.scrollIntoViewIfNeeded({ timeout: 5000 });
      const section = heading.locator('xpath=ancestor-or-self::*[@data-slot="tree-section-row"][1]');
      if (await section.getAttribute("aria-expanded") === "false") await section.click({ timeout: 5000 });
      await waitUntil(() => panel.locator('[id="panel:framework.panel.artifact/tile:scenario-tile"]').count(), count => count === 1, 10000, 250);
    }
    note(variant.variant + ".document-tree." + phase, { headingCount: count, observation: await page.evaluate(documentTreeObservation) });
  } catch (error) {
    note(variant.variant + ".document-tree." + phase, { error: String(error) });
  } finally {
    await closePanels();
  }
}

/** 📐️ Record the authored Grid2D viewport independently on each side of reconnect. */
async function observeGrid2dAuthor(variant: Variant, phase: string): Promise<void> {
  if (variant.variant !== "grid2d") return;
  try {
    await closePanels();
    const focused = await activateWindow(variant.authorWindow);
    const surface = renderedSurface(variant.authorWindow, "wfc.grid2d.surface.grid");
    const count = await surface.count();
    const observation = count ? await surface.evaluate(element => ({
      id: element.id, attributes: Object.fromEntries([...element.attributes].filter(attribute => attribute.name.startsWith("data-")).map(attribute => [attribute.name, attribute.value.slice(0, 1000)])),
      rect: (() => { const r = element.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })(),
      canvases: [...(element instanceof HTMLCanvasElement ? [element] : element.querySelectorAll("canvas"))].map(canvas => { const r = canvas.getBoundingClientRect(); return { width: canvas.width, height: canvas.height, cssWidth: r.width, cssHeight: r.height, visibility: getComputedStyle(canvas).visibility }; }),
      text: (element.textContent ?? "").trim().slice(0, 1000), dpr: devicePixelRatio,
    })) : null;
    note("grid2d.author-viewport." + phase, { focused, count, observation });
  } catch (error) { note("grid2d.author-viewport." + phase, { error: String(error) }); }
}

/** 📜️ A restored graph requires its visible pane and the exact authored history prefix. */
export function graphReloadReady(expected: string[], actual: string[], panel: boolean, pane: boolean): boolean {
  return panel && pane && expected.length > 0 && expected.every((row, index) => row === actual[index]);
}

async function waitGraphReloadHistory(variant: Variant, expected: string[], reopenedAt: number) {
  const deadline = reopenedAt + 180000;
  const samples: Array<{ elapsedMs: number; panel: boolean; body: boolean; pane: boolean; badge: unknown; actual: string[]; opened: boolean | null }> = [];
  let nextOpen = 0, lastSample = "", lastRecorded = 0;
  let actual: string[] = [], panel = false, body = false, pane = false;
  while (Date.now() < deadline && !cancelled.aborted) {
    panel = await page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.history"]').isVisible().catch(() => false);
    let opened: boolean | null = null;
    if (!panel && Date.now() >= nextOpen && deadline - Date.now() > 24000) {
      nextOpen = Date.now() + 3000;
      opened = await openHistory().catch(() => false);
      panel = await page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.history"]').isVisible().catch(() => false);
    }
    body = panel && await page.locator('[id="panel:framework.panel.history/framework.history.actions"]').isVisible().catch(() => false);
    const target = variant.reloadSurfaces[0];
    pane = !!target && await renderedSurface(target.window, target.surface).first().isVisible().catch(() => false);
    const badge = await page.locator('[data-semio-history-reprojection="load"]').evaluateAll(nodes => nodes.map(node => ({ phase: node.getAttribute("data-semio-history-reprojection-phase"), text: (node.textContent ?? "").trim().slice(0, 300) }))).catch(() => []);
    actual = body ? historyLabels((await authoredHistory()).ledger) : [];
    const elapsedMs = Date.now() - reopenedAt;
    const signature = JSON.stringify({ panel, body, pane, badge, actual, opened });
    if (signature !== lastSample || elapsedMs - lastRecorded >= 10000) {
      const sample = { elapsedMs, panel, body, pane, badge, actual, opened };
      if (samples.length < 48) samples.push(sample);
      note(variant.variant + ".reload.history-progress", sample);
      lastSample = signature; lastRecorded = elapsedMs;
    }
    if (graphReloadReady(expected, actual, panel && body, pane)) return { ok: true, actual, panel, body, pane, samples, elapsedMs };
    await sleep(Math.min(500, Math.max(0, deadline - Date.now())));
  }
  return { ok: false, actual, panel, body, pane, samples, elapsedMs: Date.now() - reopenedAt };
}

async function reload(variant: Variant, context: Context): Promise<void> {
  captureArchiveDiagnostics("reconnect");
  context.folder = join(OUT, "wfc-folder-" + variant.variant + "-" + stamp + "-" + currentLocale);
  mkdirSync(context.folder, { recursive: true });
  const archiveIdentity = (response: Response): string | null => {
    const url = new URL(response.url());
    return response.status() === 200 && response.request().method() === "GET" && url.pathname === "/semio-backbone"
      ? url.searchParams.get("documentId") : null;
  };
  const written = page.waitForResponse(response => archiveIdentity(response) !== null, { timeout: 30000 }).catch(() => null);
  const attached = await attachFolder(context.folder);
  const files = await waitUntil(async () => readdirSync(context.folder), names => names.length > 0, 30000);
  const saved = await written;
  const savedDocument = saved === null ? null : archiveIdentity(saved);
  if (!verdict(variant.variant + ".folder-written", attached.card && attached.attachButton && files.ok && savedDocument !== null, { attached, entries: files.value, savedDocument })) return;
  await observeGrid2dAuthor(variant, "before-reconnect");
  const surfaces: Array<{ target: ReloadSurface; before: SurfaceWitness | null }> = [];
  const pinSurface = (target: ReloadSurface) => variant.variant === "bitmap" && target.window === variant.previewWindow;
  const viewportEvidence = (target: ReloadSurface, phase: string) => authoredCanvasSurface(target.surface) || variant.variant === "grid2d" || variant.variant === "wfc2d" || variant.variant === "wfc3d"
    ? join(OUT, `viewport-${stamp}-${currentLocale}-${target.window}-${phase}.png`) : undefined;
  const graphGeometry = new Map<string, string | null>();
  for (const target of variant.reloadSurfaces) {
    const before = await surfaceWitness(target, pinSurface(target), viewportEvidence(target, "before")).catch(error => { note(variant.variant + ".reload.surface-observation-error", { phase: "before", target, error: String(error) }); return null; });
    surfaces.push({ target, before });
    if (variant.variant === "bitmap" && target.window === variant.previewWindow && process.env.WFC_CANVAS_WITNESS === "1") note("bitmap.pin-layers.before-reconnect", { projection: await bitmapPins(variant) });
    if ((variant.variant === "wfc2d" || variant.variant === "wfc3d") && target.window === "wfc-graph") graphGeometry.set(target.surface, await graphSlotGeometry(variant, target, "before").catch(error => { note(variant.variant + ".reload.graph-observation-error", { phase: "before", error: String(error) }); return null; }));
  }
  await observeDocumentTiles(variant, "before-reconnect");
  await runPanel();
  const priorRun = await readRun();
  verdict(variant.variant + ".reload.ephemeral-run-witnessed", priorRun !== null, { priorRun });
  await openHistory();
  const visibleLedger = (await authoredHistory()).ledger;
  if (visibleLedger.length > context.ledger.length) context.ledger = visibleLedger;
  setExpectedReloads(expectedReloads + 1);
  setProbeReloadAt(Date.now());
  await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
  const booted = await waitForBoot("WFC persisted reload", 30, 1);
  const reconnect = page.locator('[data-semio-folder-reconnect="offered"] [id="s-folder-reconnect"]');
  const offered = await waitUntil(() => reconnect.isVisible(), visible => visible, 8000, 100);
  let reopened = false;
  let reopenedAt = Date.now();
  if (offered.ok) {
    let receivedAlready = false;
    const archive = page.waitForResponse(response => savedDocument !== null && archiveIdentity(response) === savedDocument, { timeout: 30000 }).then(response => { receivedAlready = true; return { response, at: Date.now() }; }).catch(() => null);
    let input = "click";
    let error: string | null = null;
    try { await reconnect.click({ timeout: 5000 }); } catch (reason) {
      error = String(reason);
      const target = await reconnect.evaluate(node => ({ visible: node.getClientRects().length > 0, disabled: (node as HTMLButtonElement).disabled, busy: node.getAttribute("aria-busy"), text: (node.textContent ?? "").trim() })).catch(() => null);
      if (!receivedAlready && target?.visible && !target.disabled && target.busy !== "true") {
        try { await reconnect.focus({ timeout: 3000 }); const focused = await reconnect.evaluate(node => document.activeElement === node); if (!receivedAlready && focused) { await page.keyboard.press("Enter"); input = "focused-enter"; } else input = receivedAlready ? "already-received" : "focus-failed"; } catch (reason) { input = "failed"; error += " / " + String(reason); }
      } else input = receivedAlready || target?.busy === "true" ? "already-received-or-busy" : "unavailable";
      note(variant.variant + ".reload.reconnect-input", { target, input, error, receivedAlready });
    }
    const received = await archive;
    reopened = received !== null;
    reopenedAt = received?.at ?? Date.now();
  }
  verdict(variant.variant + ".reload.same-folder-reopened", booted && offered.ok && reopened, { offered: offered.ok, savedDocument, reopened });
  await observeGrid2dAuthor(variant, "after-reconnect");
  const expected = historyLabels(context.ledger);
  if (variant.variant === "wfc2d" || variant.variant === "wfc3d") {
    const restored = booted && reopened ? await waitGraphReloadHistory(variant, expected, reopenedAt) : { ok: false, actual: [], panel: false, body: false, pane: false, samples: [], elapsedMs: 0 };
    note(variant.variant + ".reload.history-observations", { boundMs: 180000, ...restored });
    verdict(variant.variant + ".authored-history-survives-reload", booted && reopened && restored.ok, { expected, actual: restored.actual, panel: restored.panel, body: restored.body, pane: restored.pane, elapsedMs: restored.elapsedMs });
  } else {
    await openHistory();
    const restored = await waitUntil(authoredHistory, read => {
      const actual = historyLabels(read.ledger);
      return expected.length > 0 && expected.every((row, index) => row === actual[index]);
    }, 30000);
    verdict(variant.variant + ".authored-history-survives-reload", booted && reopened && restored.ok, { expected, actual: historyLabels(restored.value.ledger) });
  }
  await observeDocumentTiles(variant, "after-reconnect");
  if (variant.variant === "bitmap" && process.env.WFC_CANVAS_WITNESS === "1") {
    await closePanels();
    await activateWindow(variant.previewWindow);
    const projected = await waitUntil(() => bitmapPins(variant, false), value => context.pinProjection !== null && value === context.pinProjection, 90000, 500);
    await bitmapPins(variant);
    note("bitmap.pin-layers.settled", { phase: "after-reconnect", boundMs: 90000, ok: projected.ok, projection: projected.value });
    const painted = await waitUntil(() => bitmapPainted(variant), value => value, 10000, 250);
    verdict("bitmap.reload.pinned-canvas-painted", painted.ok, { nonuniform: painted.value });
  }
  for (const { target, before } of surfaces) {
    const graph = graphGeometry.has(target.surface);
    const graphBefore = graphGeometry.get(target.surface);
    const graphAfter = graph ? await graphSlotGeometry(variant, target, "after").catch(error => { note(variant.variant + ".reload.graph-observation-error", { phase: "after", error: String(error) }); return null; }) : null;
    const after = await waitUntil(() => surfaceWitness(target, pinSurface(target), viewportEvidence(target, "after")).catch(error => { note(variant.variant + ".reload.surface-observation-error", { phase: "after", target, error: String(error) }); return null; }), value => before !== null && value !== null
      && value.accessibility === before.accessibility
      && (graph || (before.geometry === null ? value.pixels === before.pixels : value.geometry === before.geometry)), 30000, 1000);
    const geometryRestored = !graph || (graphBefore != null && graphAfter === graphBefore);
    const meaning = graph ? "live graph accessibility and exact public slot geometry" : before?.geometry ? "rendered world geometry and accessibility labels, independent of orbit camera" : target.meaning;
    verdict(variant.variant + ".reload.surface." + target.surface, booted && reopened && before !== null && after.ok && geometryRestored, { target, before, after: after.value, graphBefore, graphAfter, meaning });
    if (variant.variant === "bitmap" && target.window === variant.previewWindow) {
      const pinned = context.pinnedOutput;
      if (process.env.WFC_CANVAS_WITNESS === "1") {
        const projection = await bitmapPins(variant);
        verdict("bitmap.reload.pin-projection-persists", booted && reopened && context.pinProjection !== null && projection === context.pinProjection, { before: context.pinProjection, after: projection, expectedPins: 4096 });
      }
      verdict("bitmap.reload.pinned-output-persists", booted && reopened && pinned !== null && before?.pixels === pinned && after.ok && after.value?.pixels === pinned, { pinned, before: before?.pixels ?? null, after: after.value?.pixels ?? null, meaning: "stable rendered pinned output; exact pin identities require snapshot replay laws" });
    }

  }
  await runPanel();
  const reset = await waitUntil(readRun, value => value === null, 10000, 100);
  const priorScopeAbsent = priorRun !== null && await page.locator('[data-ui-node-key="' + priorRun.scope + '.status"]').count() === 0;
  verdict(variant.variant + ".reload.tool-run-reset", booted && priorRun !== null && reset.ok && priorScopeAbsent, { before: priorRun, after: reset.value, priorScopeAbsent, meaning: "ephemeral framework tool-run UI is absent after boot; cache contents are checked by native revision/render laws" });
  note(variant.variant + ".reload.observer-limits", { exactSeed: "not publicly rendered in every editor; canonical snapshot/SPR tests remain required", authored: "matching rendered geometry, labels and bitmap kept pins, plus replayed history", ephemeral: "prior tool-run projection removed; no private guest or base-pack-only decoding" });
}

/** 📣️ Match the visible transfer notice code and its exact localized direct text. */
export function importNoticeOutcome({ filename, locale }: { filename: string; locale: string }): string | null {
  const root = document;
  const expected = locale === "de" ? `„${filename}“ als neues Dokument geöffnet.` : `Opened “${filename}” as a new document.`;
  const refused = locale === "de" ? `„${filename}“ konnte nicht als Dokument geöffnet werden.` : `“${filename}” could not be opened as a document.`;
  for (const notice of root.querySelectorAll('[data-notice-code]')) {
    if (!notice.getClientRects().length) continue;
    const text = [...notice.childNodes].filter(node => node.nodeType === 3).map(node => node.textContent ?? "").join("").trim();
    const code = notice.getAttribute("data-notice-code");
    if (code === "shell.documentTransfer.imported" && text === expected) return "opened";
    if (code === "shell.documentTransfer.import-failed" && text === refused) return "refused";
  }
  return null;
}

async function importDocument(path: string, purpose: string): Promise<boolean> {
  captureArchiveDiagnostics("import");
  const filename = path.split(/[\\/]/u).at(-1)!;
  await closePanels();
  await page.keyboard.press(mod + "+p");
  const input = page.locator("[role=dialog] [data-slot=command-input]").first();
  await input.fill(currentLocale === "de" ? "Dokument importieren" : "Import Document");
  const action = page.locator('[data-command-item-id$="editor.importArtifactDocument"]').first();
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 }).catch(() => null);
  const dispatched = await clickUncovered(page, '[data-command-item-id$="editor.importArtifactDocument"]');
  if (dispatched !== "ok" && await action.isVisible()) await input.press("Enter");
  const picker = await chooser;
  if (!verdict(purpose + ".public-import", picker !== null) || picker === null) return false;
  const archive = Bun.file(path);
  const bytes = archive.size;
  const digest = createHash("sha256");
  for await (const chunk of archive.stream()) digest.update(chunk);
  const sha256 = digest.digest("hex");
  await picker.setFiles(path);
  const outcome = await waitUntil(() => page.evaluate(importNoticeOutcome, { filename, locale: currentLocale }), value => value !== null, 90000, 175);
  return verdict(purpose + ".opened-as-document", outcome.ok && outcome.value === "opened", { filename, bytes, sha256, outcome: outcome.value });
}

async function replayArchive(): Promise<void> {
  const path = process.env.WFC_ARCHIVE_REPLAY;
  if (!path) throw new Error("An exact browser archive must be selected");
  if (!(await importDocument(path, "archive"))) return;
  if (!(await openHistory())) await openHistory();
  const restored = await waitUntil(authoredHistory, history => historyLabels(history.ledger).length >= 2, 20000);
  verdict("archive.authored-history", restored.ok, { expectedEdits: 2, actual: historyLabels(restored.value.ledger) });
}

async function prepareControls(variant: Variant, context: Context): Promise<void> {
  const archives = process.env.WFC_CONTROL_ARCHIVES;
  const slots = variant.workload.slots;
  if (archives && slots) {
    const fixture = join(archives, `${variant.variant}-${slots.count}.semio-archive`);
    if (!(await importDocument(fixture, variant.variant + ".control-workload"))) return;
    context.importedSlots = slots.count;
  }
  const authored = await forms(variant, context);
  const workload = context.importedSlots === null ? controlWorkloadForms(variant, currentLocale) : variant.workload.forms;
  context.controlsPrepared = authored && await forms(variant, context, workload, "control-workload");
}

async function smokeFill(variant: Variant): Promise<void> {
  const world = variant.projection === "wfc3d" ? await worldProjection(variant) : null;
  const before = variant.projection === "wfc3d" ? null : await previewDigest(variant);
  if (!verdict(variant.variant + ".smoke.preview-visible", world !== null || before !== null, { world })) return;
  const scope = await start(variant);
  if (!verdict(variant.variant + ".smoke.fill-starts", scope !== null) || scope === null) return;
  const finished = await waitUntil(async () => {
    const run = await readRun();
    if (run?.scope === scope && ready.test(run.status)) await control("toolRunFinalize", scope);
    return run;
  }, run => run?.scope === scope && terminal.test(run.status), cases.timeoutMs, 75);
  const completed = finished.ok && finalized.test(finished.value?.status ?? "");
  verdict(variant.variant + ".smoke.fill-finalized", completed, { run: finished.value });
  if (!completed) {
    await control("toolRunAbort", scope);
    return;
  }
  const visible = await waitUntil(() => projection(variant, before, true), value => value, 30000, 250);
  verdict(variant.variant + ".smoke.renders-solution", visible.ok, { projection: variant.projection, world: variant.projection === "canvas" ? null : await worldProjection(variant) });
}

/** 📚️ The bilingual example labels of one variant, read from the example modules the picker is built from, so a renamed or removed example refuses here instead of passing against stale text.
 * @see ../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts */
export function exampleLabels(variant: Pick<Variant, "examples">, locale: "en" | "de"): { id: string; label: string }[] {
  const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
  const catalogues = productLabelCataloguesV1(workspace, { examples: { kind: "rust-examples", directory: variant.examples.directory } });
  return variant.examples.ids.map(id => ({ id, label: resolveLabelV1(catalogues, "examples:examples[" + id + "].label", locale) }));
}

/** 🎯️ The first listed example whose label differs from the one the picker shows, or null when none does. */
export function nonDefaultExample(listed: readonly { id: string; label: string }[], shown: string): { id: string; label: string } | null {
  return listed.find(row => row.label !== shown.trim()) ?? null;
}

/** 🔁️ Undo returns the rendered input to its state before the edit, and redo returns it to the state after the edit; absent or unchanged renderings never witness it. */
export function undoRedoWitness(before: string | null, edited: string | null, undone: string | null, redone: string | null): { edited: boolean; undone: boolean; redone: boolean } {
  const changed = before !== null && edited !== null && edited !== before;
  return { edited: changed, undone: changed && undone !== null && undone === before, redone: changed && redone !== null && redone === edited };
}

async function inputWitness(variant: Variant): Promise<string | null> {
  const target = variant.reloadSurfaces[0]!;
  const witness = await surfaceWitness(target, variant.projection === "canvas");
  return witness === null ? null : createHash("sha256").update(JSON.stringify([witness.pixels, witness.accessibility, witness.geometry])).digest("hex");
}

async function selectExample(variant: Variant): Promise<void> {
  const name = variant.variant + ".example";
  const locale = currentLocale as "en" | "de";
  const listed = exampleLabels(variant, locale);
  verdict(name + ".catalogue-read", listed.length === variant.examples.ids.length && listed.length >= 2, { listed });
  await closePanels();
  const trigger = page.locator('[id="playground.navbar.fixture"]').first();
  const present = await waitUntil(() => trigger.isVisible().catch(() => false), visible => visible, 20000, 100);
  if (!verdict(name + ".picker-present", present.ok)) return;
  const shown = ((await trigger.textContent()) ?? "").trim();
  const chosen = nonDefaultExample(listed, shown);
  if (!verdict(name + ".non-default-available", chosen !== null, { shown, listed })) return;
  const before = await inputWitness(variant);
  if (!verdict(name + ".input-rendered-before", before !== null)) return;
  await trigger.click({ timeout: 8000 });
  const option = page.getByRole("option", { name: chosen!.label, exact: true }).first();
  const offered = await waitUntil(() => option.isVisible().catch(() => false), visible => visible, 8000, 100);
  if (!verdict(name + ".option-offered", offered.ok, { chosen })) return;
  await option.click({ timeout: 8000 });
  const selected = await waitUntil(async () => ((await trigger.textContent()) ?? "").trim(), text => text === chosen!.label, 15000, 100);
  if (!verdict(name + ".selected", selected.ok, { chosen, shown: selected.value })) return;
  const changed = await waitUntil(() => inputWitness(variant), value => value !== null && value !== before, 30000, 500);
  verdict(name + ".input-changes", changed.ok, { chosen, before, after: changed.value });
}

async function historyControl(kind: "undo" | "redo"): Promise<"ok" | "absent" | "disabled"> {
  await closePanels();
  if (!(await openHistory())) await openHistory();
  const domId = (await resolveDomId("framework.history." + kind + ".run")) ?? (await resolveDomId("framework.history." + kind));
  if (domId === null) return "absent";
  const control = page.locator('[id="' + domId + '"]').first();
  if (!(await control.isEnabled().catch(() => false))) return "disabled";
  await control.click({ timeout: 8000 });
  return "ok";
}

async function historyUndoRedo(variant: Variant, context: Context): Promise<void> {
  const name = variant.variant + ".history";
  const before = await inputWitness(variant);
  if (!verdict(name + ".input-rendered-before", before !== null)) return;
  if (!(await forms(variant, context, [variant.history.form], "history"))) return;
  const edited = await waitUntil(() => inputWitness(variant), value => value !== null && value !== before, 30000, 500);
  if (!verdict(name + ".edit-changes-input", edited.ok, { before, edited: edited.value })) return;
  const undoPressed = await historyControl("undo");
  if (!verdict(name + ".undo-pressed", undoPressed === "ok", { undoPressed })) return;
  const undone = await waitUntil(() => inputWitness(variant), value => value === before, 30000, 500);
  const redoPressed = undone.ok ? await historyControl("redo") : "absent";
  const redone = redoPressed === "ok" ? await waitUntil(() => inputWitness(variant), value => value === edited.value, 30000, 500) : null;
  const witnessed = undoRedoWitness(before, edited.value, undone.ok ? undone.value : null, redone?.ok ? redone.value : null);
  verdict(name + ".undo-restores-input", witnessed.undone, { before, undone: undone.value });
  verdict(name + ".redo-reapplies-edit", witnessed.redone, { redoPressed, edited: edited.value, redone: redone?.value ?? null });
}

/** 🧩️ One wrapper selects a catalog variant; the harness owns launch, locales, cancellation and reports. */
export function createWfcScenario(variantId: string, smoke = false, archiveReplay = false, acceptance = false): TimeTravelScenarioV1<Context> {
  const variant = cases.variants.find(row => row.variant === variantId);
  if (!variant) throw new Error("unknown WFC variant " + variantId);
  const steps = acceptance ? cases.acceptance.steps : archiveReplay ? [105] : smoke ? [104] : [101, 102, 103];
  return {
    variant: variantId, defaultServes: { react: "http://127.0.0.1:" + variant.port + "/", wgpu: "http://127.0.0.1:" + variant.port + "/" },
    bootWindowPrefix: variant.authorWindow, editorNumbers: [], paletteQuery: { en: "WFC", de: "WFC" },
    stepNumbers: steps, order: steps,
    context: () => ({ folder: "", ledger: [], controlsPrepared: false, pinnedOutput: null, pinProjection: null, importedSlots: null }),
    prepare: async () => renderer === "react" ? null : { name: "wfc.scenario.react-required", prerequisite: "these public DOM observers target React; WGPU needs a mirror observer", exempt: [] },
    beforeStep: async () => {}, afterSteps: async () => {},
    steps: { 101: async context => prepareControls(variant, context), 102: async context => { if (!verdict(variant.variant + ".controls.workload-ready", context.controlsPrepared)) return; try { await solve(variant, context); } finally { const run = await readRun().catch(() => null); if (run && !terminal.test(run.status)) await control("toolRunAbort", run.scope).catch(() => false); } }, 103: async context => reload(variant, context), 104: async () => smokeFill(variant), 105: replayArchive, 106: async () => selectExample(variant), 107: async context => historyUndoRedo(variant, context) },
    diagnostics: async () => ({ variant: variantId, run: await readRun(), shell: await readShell(page) }),
    exploreInventory: async () => ({ variant: variantId, shell: await readShell(page) }),
  };
}
