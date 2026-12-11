/** ⏱️ Measures published page selection and canvas repaint on the live React Layout demo. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { countChangedCanvasPixels } from "./media-oracles.mjs";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const trace = process.argv.includes("--trace");
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? (trace ? "react-page-trace-observer" : "react-page-observer"), ["report.json"]);
mkdirSync(outDir, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const report = { renderer: "react", scenario: "demo Blueprint window page switch", trace, url: process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout&example=demo", wasm: [], samples: [], complete: false };
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
try {
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  const page = await context.newPage();
  if (trace) await page.addInitScript(() => {
    const records = [];
    window.__layoutPageTrace = records;
    const capture = (direction, value) => {
      if (value?.kind === "original-turn-receipt") return;
      if (records.length < 10000) records.push({ ms: performance.now(), direction, kind: value?.kind, requestId: value?.requestId, ok: value?.ok, events: value?.events?.map(event => ({ kind: event.kind, action: event.payload?.action?.action ?? event.payload?.action })), patches: value?.value?.uiPatches?.map(patch => ({ surface: typeof patch.surface === "string" ? patch.surface : patch.surface?.surface, operations: patch.ops?.length })) });
    };
    const Original = window.Worker;
    window.Worker = class extends Original {
      constructor(url, options) { super(url, options); this.__traceUrl = String(url); this.addEventListener("message", event => { if (/shard-worker/.test(this.__traceUrl)) capture("in", event.data); }); }
      postMessage(message, transfer) { if (/shard-worker/.test(this.__traceUrl)) capture("out", message); return super.postMessage(message, transfer); }
    };
  });
  const hashes = [];
  page.on("response", response => { if (/\.wasm(?:\?|$)/.test(response.url()) && response.ok()) hashes.push(response.body().then(bytes => ({ url: response.url(), sha256: createHash("sha256").update(bytes).digest("hex") })).catch(() => null)); });
  await page.goto(report.url);
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 180000 });
  const owner = "layout-blueprint";
  const toggle = page.locator('[id="framework.window.layoutBlueprint.measures.unfold"]:visible');
  const trigger = page.locator('[id="layout-blueprint/page"][role="combobox"]:visible');
  if (!await trigger.count()) await toggle.click();
  await trigger.waitFor({ state: "visible", timeout: 45000 });
  const canvas = page.locator('[data-surface-id="window:layout-blueprint"] canvas:not([aria-hidden="true"]):visible');
  await canvas.waitFor({ state: "visible", timeout: 45000 });
  await trigger.click();
  const controls = await trigger.getAttribute("aria-controls");
  const options = page.locator(`[id=${JSON.stringify(controls)}] [role="option"][data-value]:visible`);
  const values = await options.evaluateAll(nodes => nodes.map(node => node.getAttribute("data-value")));
  await trigger.press("Escape");
  assert.ok(values.length >= 2, "demo supplies two pages");
  const initial = await trigger.getAttribute("data-published-value");
  const pages = [initial, values.find(value => value !== initial)];
  assert.ok(pages.every(Boolean));
  report.pages = pages;
  const sample = async (target, keep) => {
    const before = await canvas.screenshot();
    await trigger.click();
    const list = await trigger.getAttribute("aria-controls");
    const option = page.locator(`[id=${JSON.stringify(list)}] [role="option"][data-value=${JSON.stringify(target)}]:visible`);
    await page.evaluate(target => {
      const state = { target, pointer: null, published: null, traceIndex: window.__layoutPageTrace?.length ?? 0 };
      window.__layoutPageObservation = state;
      const observer = new MutationObserver(() => {
        const control = document.getElementById("layout-blueprint/page");
        if (state.pointer !== null && state.published === null && control?.getAttribute("data-published-value") === target) { state.published = performance.now(); observer.disconnect(); }
      });
      observer.observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ["data-published-value"] });
      document.addEventListener("pointerdown", event => {
        if (event.target instanceof Element && event.target.closest('[role="option"]')?.getAttribute("data-value") === target) state.pointer = performance.now();
      }, { capture: true, once: true });
    }, target);
    const began = performance.now();
    await option.click();
    const inputMs = performance.now() - began;
    await trigger.and(page.locator(`[data-published-value=${JSON.stringify(target)}]`)).waitFor({ state: "visible", timeout: 45000 });
    const projectionMs = performance.now() - began;
    let changed = 0;
    do {
      changed = await countChangedCanvasPixels(before, await canvas.screenshot(), { inset: 1 });
      if (changed >= 20) break;
      await page.waitForTimeout(50);
    } while (performance.now() - began < 45000);
    assert.ok(changed >= 20, `canvas paints page ${target}`);
    const paintMs = performance.now() - began;
    assert.equal(await trigger.getAttribute("data-published-value"), target);
    if (keep) {
      const observed = await page.evaluate(() => {
        const state = window.__layoutPageObservation;
        return { pointer: state.pointer, published: state.published, hops: window.__layoutPageTrace?.slice(state.traceIndex).map(row => ({ ...row, ms: row.ms - state.pointer })) };
      });
      assert.ok(observed.pointer !== null && observed.published !== null && observed.published >= observed.pointer, "real pointer and publication timestamps");
      report.samples.push({ target, inputMs, projectionMs, paintMs, publicationMs: observed.published - observed.pointer, pageClock: { pointer: observed.pointer, published: observed.published }, changedPixels: changed, hops: observed.hops });
    }
  };
  for (let index = 0; index < (trace ? 5 : 24); index++) await sample(pages[(index + 1) % 2], index >= (trace ? 2 : 4));
  for (const field of ["inputMs", "projectionMs", "paintMs", "publicationMs"]) {
    const sorted = report.samples.map(row => row[field]).sort((a, b) => a - b);
    report[field] = { p50: sorted[Math.ceil(sorted.length * 0.5) - 1], p95: sorted[Math.ceil(sorted.length * 0.95) - 1] };
  }
  report.wasm = (await Promise.all(hashes)).filter(Boolean);
  report.complete = true;
  save();
  console.log(JSON.stringify({ outDir, samples: report.samples.length, inputMs: report.inputMs, projectionMs: report.projectionMs, publicationMs: report.publicationMs, paintMs: report.paintMs, wasm: report.wasm }));
} catch (error) {
  report.failure = String(error?.stack ?? error);
  save();
  throw error;
} finally { await browser.close(); }
