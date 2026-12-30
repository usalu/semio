/** 🀄️ Exercises the actual published WFC directory through the GitHub Pages host adapter. */
import { packedLabelsV1 } from "./wfc-packed-label.ts";
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { lstat } from "node:fs/promises";
import { resolve } from "node:path";
import type { Locator, Page } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { browserContextTouchV1, isPackedBrowserV1, packedViewportCasesV1 } from "./wfc-browser-options.ts";
import { PNG } from "pngjs";
import { SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { currentPublicationBytes } from "./wfc-packed-budget.ts";
import { assertPackedExampleV1 } from "./wfc-packed-example.ts";
import { anyTerminalPatternV1, terminalStateV1 } from "./wfc-locale-control.ts";
import { TOOL_RUN_LABELS } from "../../../../../../../🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🟦️.ts";
import { assertReducedMotionStylesV1 } from "./wfc-reduced-motion.ts";
import { measureCompletedResponses } from "./startup-transfer.ts";
import browserCases from "./wfc-browser-cases.json" with { type: "json" };
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };

const folder = process.argv[2];
assert.ok(folder, "Pass the published packed WFC directory");
const root = resolve(folder);
const gitHubFileLimit = 100 * 1024 * 1024;
const gitHubPagesLimit = 1_000_000_000;
const receiptPath = resolve(root, SITE_MANIFEST);
const receiptStat = await lstat(receiptPath);
assert.ok(receiptStat.isFile(), "Publication receipt must be a regular file");
assert.ok(receiptStat.size <= gitHubFileLimit, "Publication receipt exceeds the GitHub file limit");
const receipt = readFileSync(receiptPath);
const publicationManifestSha256 = packedReceiptDigestV1(receipt);
const manifest = JSON.parse(receipt.toString("utf8")) as { version: number; assetReleases?: string[]; files: { path: string; bytes: number; sha256: string }[] };
assert.equal(manifest.version, 1, "Expected the dedicated site publication manifest");
for (const file of manifest.files) {
  assert.ok(Number.isSafeInteger(file.bytes) && file.bytes >= 0, "Invalid manifest byte count " + file.path);
  assert.ok(file.bytes <= gitHubFileLimit, "GitHub cannot accept the published file " + file.path);
}
const publishedBytes = manifest.files.reduce((sum, file) => sum + file.bytes, receipt.byteLength);
assert.ok(publishedBytes <= gitHubPagesLimit, "Publication exceeds the GitHub Pages site limit");

const pages = new Set(manifest.files.map(file => file.path));
assert.equal(pages.size, manifest.files.length, "Duplicate path in publication manifest");
for (const required of ["index.html", "404.html", ".nojekyll"]) assert.ok(pages.has(required), required + " missing from published pages");
for (const file of manifest.files) {
  assert.ok(file.path.split("/").every(part => part && part !== "." && part !== ".." && !part.includes("\\")), "Invalid manifest path " + file.path);
  const local = resolve(root, file.path);
  assert.ok(local.length <= 256, "Publication path exceeds 256 characters " + file.path);
  assert.match(file.sha256, /^[a-f0-9]{64}$/u);
}
for (const editor of site.editors) assert.ok(pages.has(editor.variant + "/index.html"), editor.variant + " missing from published pages");
assert.ok(currentPublicationBytes(manifest) <= site.budgetBytes, "Publication exceeds the WFC site budget");
assert.deepEqual(site.editors.map(row => row.variant), ["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"]);
const name = process.argv[3] ?? "chromium";
assert.ok(isPackedBrowserV1(name), "Expected chromium, webkit or firefox");
const engines = await loadPlaywrightV1(resolve(import.meta.dir, "../../../../../../..")) as typeof import("playwright");
const engine = engines[name];
const browser = await engine.launch({ headless: true, ...(name === "chromium" && !existsSync(engine.executablePath()) ? { channel: "chrome" } : {}) });
const hosted = await servePackedSiteV1(root, publicationManifestSha256).catch(async error => { await browser.close(); throw error; });
const { origin } = hosted;
console.log(JSON.stringify({ browser: name, stage: "receipt-verified", publicationManifestSha256 }));
const timeout = browserCases.timeoutMs;

async function ready(page: Page, variant: string) {
  await page.waitForFunction(() => document.querySelector('[data-shell-ready]') || document.querySelector('[data-shell-error]') || document.querySelector('[data-shell-not-found]'), null, { timeout });
  assert.equal(await page.locator('[data-shell-error], [data-shell-not-found]').count(), 0, variant + " shell error");
  assert.equal(await page.locator('[data-shell-ready]').count() > 0, true, variant + " shell ready");
  assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), variant);
  assert.equal(await page.locator("[data-site-loading]").count(), 0, variant + " loading screen");
}

function exampleAddress(editor: typeof site.editors[number]): string {
  const url = new URL("/" + editor.variant + "/", origin);
  assert.ok(editor.example, editor.variant + " has no published example");
  url.searchParams.set("example", editor.example);
  return url.href;
}

let labels: Map<string, ReturnType<typeof packedLabelsV1>>;

async function exampleReady(page: Page, editor: typeof site.editors[number], locale: "en" | "de", mobile: boolean) {
  assert.equal((await page.goto(exampleAddress(editor)))?.status(), 200);
  await ready(page, editor.variant);
  assert.equal(new URL(page.url()).searchParams.get("example"), editor.example);
  const label = labels.get(editor.variant)?.example[locale];
  assert.ok(label, editor.variant + " example has no label for " + locale);
  await assertPackedExampleV1(page, label, mobile, timeout);
}

async function verifyFirstVisit() {
  const chooser = await browser.newContext({ locale: "fr-CH" });
  chooser.setDefaultNavigationTimeout(timeout);
  try {
    const page = await chooser.newPage();
    assert.equal((await page.goto(origin + "/"))?.status(), 200);
    assert.equal((await page.locator("html").getAttribute("lang")) ?? "", "", "unmatched locale selects no language");
    assert.equal(await page.locator('button[data-locale][aria-pressed="true"]').count(), 0);
    for (const locale of ["en", "de"]) assert.ok(await page.locator('h1 [lang="' + locale + '"]').isVisible());
    await page.locator('button[data-locale="de"]').press("Enter");
    await page.reload();
    assert.equal(await page.locator("html").getAttribute("lang"), "de");
    assert.equal(await page.locator('button[data-locale="de"]').getAttribute("aria-pressed"), "true");
  } finally { await chooser.close(); }

  const direct = await browser.newContext({ locale: "de" });
  direct.setDefaultNavigationTimeout(timeout);
  try {
    const page = await direct.newPage();
    const editor = site.editors[0];
    await exampleReady(page, editor, "de");
    assert.equal(await page.locator("html").getAttribute("lang"), "de");
  } finally { await direct.close(); }
}

async function activateWindow(page: Page, window: string, activate: (control: Locator) => Promise<void>) {
  const tab = page.locator('[data-slot="mode-dock-tab"][data-window-id^="' + window + '"]').first();
  if (await tab.getAttribute("data-active") !== "true") await activate(tab.locator('[role="tab"]'));
}

async function stableCanvasDigest(canvas: Locator, excluded: string | null, timeout: number): Promise<string | null> {
  const deadline = Date.now() + timeout;
  let previous: string | null = null;
  while (Date.now() < deadline) {
    const sampleTimeout = Math.min(deadline - Date.now(), 5000);
    let timer: ReturnType<typeof setTimeout> | undefined;
    const timeLimit = new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new Error("Timed out reading the preview canvas")), sampleTimeout);
    });
    const pixels = await Promise.race([
      canvas.evaluate(node => node instanceof HTMLCanvasElement && node.width && node.height ? node.toDataURL() : null, undefined, { timeout: sampleTimeout }),
      timeLimit,
    ]).finally(() => clearTimeout(timer));
    const digest = pixels && pixels !== "data:," ? createHash("sha256").update(pixels).digest("hex") : null;
    if (digest !== null && digest !== excluded && digest === previous) return digest;
    previous = digest;
    await new Promise(resolve => setTimeout(resolve, 200));
  }
  return null;
}

async function waitForWorldProjection(page: Page, selector: string, solved: boolean) {
  await page.waitForFunction(({ selector, solved }) => {
    const row = [...document.querySelectorAll(selector)].find(node => node.hasAttribute("data-status-json") && node.getClientRects().length > 0);
    const status = JSON.parse(row?.getAttribute("data-status-json") ?? "null");
    if (!Number.isInteger(status?.solved) || !Number.isInteger(status?.cells)) return false;
    return solved ? status.solved > 0 && status.solved === status.cells : status.solved === 0;
  }, { selector, solved }, { timeout });
}

async function fillAndPreview(page: Page, variant: string, locale: "en" | "de", touch: boolean) {
  const activate = (control: Locator) => touch ? control.tap() : control.click();
  const scenario = browserCases.variants.find(row => row.variant === variant);
  assert.ok(scenario, variant + " acceptance scenario");
  const surfaceSelector = '[data-surface-id="window:' + scenario.previewWindow + '"], [data-surface-id="' + scenario.preview + '"]';
  const world = page.locator(':is(' + surfaceSelector + ')[data-status-json]:visible').first();
  const canvas = page.locator('canvas:is(' + surfaceSelector + '):visible, :is(' + surfaceSelector + ') canvas:visible').first();
  await activateWindow(page, scenario.previewWindow, activate);
  if (!touch) await page.mouse.move(0, 0);
  let before: string | null = null;
  if (scenario.projection === "canvas") {
    await canvas.waitFor({ timeout });
    before = await stableCanvasDigest(canvas, null, timeout);
    assert.ok(before, variant + " initial preview canvas must have a stable frame");
  } else {
    await world.waitFor({ timeout });
    await waitForWorldProjection(page, surfaceSelector, false);
  }

  await activateWindow(page, scenario.authorWindow, activate);
  const tool = page.locator('[id="tool.fill"]').first();
  if (!await tool.isVisible()) await activate(page.locator('[id="framework.category.tool"]').first());
  assert.equal(await tool.getAttribute("aria-label"), labels.get(variant)?.fill[locale], variant + " Fill label in " + locale);
  if (await tool.getAttribute("aria-selected") !== "true") await activate(tool);
  const start = page.locator('[data-ui-node-key="framework.toolRun.ready.toolRunStart"]');
  if (!await start.isVisible()) await activate(page.locator('[id="framework.panel.toolRun"]').first());
  const fillRequestedAt = performance.now();
  await activate(start);

  const activeStatus = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]:not([data-ui-node-key^="framework.toolRun.ready"])').last();
  const settled = anyTerminalPatternV1();
  const terminal = activeStatus.filter({ hasText: settled });
  await terminal.waitFor({ timeout });
  const fillSettledAt = performance.now();
  const result = (await terminal.innerText()).trim();
  const state = terminalStateV1(result, locale);
  assert.ok(state === "finalized" || state === "complete", variant + " Fill ended with wrong locale or state: " + result);
  const key = await terminal.getAttribute("data-ui-node-key");
  assert.ok(key?.endsWith(".status"));
  const scope = key.slice(0, -7);
  if (state !== "finalized") await activate(page.locator('[data-ui-node-key="' + scope + '.toolRunFinalize"]'));
  const finalStatus = page.locator('[data-ui-node-key="' + key + '"]');
  await page.waitForFunction(({key, labels}) => labels.some(label => document.querySelector(`[data-ui-node-key="${key}"]`)?.textContent?.trim().startsWith(label)), {key, labels: Object.values(TOOL_RUN_LABELS.stateFinalized)}, {timeout});
  assert.equal(terminalStateV1((await finalStatus.innerText()).trim(), locale), "finalized", variant + " finalized status language");
  const finalizeObservedAt = performance.now();

  await activateWindow(page, scenario.previewWindow, activate);
  if (!touch) await page.mouse.move(0, 0);
  await canvas.waitFor({ timeout });
  const resultDigest = scenario.projection === "canvas" ? await stableCanvasDigest(canvas, before, timeout) : null;
  if (scenario.projection === "canvas") {
    assert.ok(resultDigest, variant + " finalized preview canvas must differ from its initial frame");
  } else {
    await waitForWorldProjection(page, surfaceSelector, true);
  }
  const started = Date.now();
  let painted = false;
  while (!painted && Date.now() - started < 15_000) {
    const frame = PNG.sync.read(await canvas.screenshot({ timeout: 5000 }));
    const firstPixel = frame.data.readUInt32BE(0);
    for (let pixel = 4; pixel < frame.data.length && !painted; pixel += 4) painted = frame.data.readUInt32BE(pixel) !== firstPixel;
    if (!painted) await new Promise(resolve => setTimeout(resolve, 200));
  }
  assert.ok(painted, variant + " finalized preview must contain painted pixels");
  console.log(JSON.stringify({ browser: name, locale, variant, stage: "fill-finalized", touch, fillSettleMilliseconds: Math.round(fillSettledAt - fillRequestedAt), finalizedPreviewMilliseconds: Math.round(performance.now() - finalizeObservedAt), ...(resultDigest ? { previewSha256: resultDigest } : { world: JSON.parse(await world.getAttribute("data-status-json") ?? "null") }) }));
}

const requestedVariant = process.env.WFC_SMOKE_VARIANT;
const requestedLocale = process.env.WFC_SMOKE_LOCALE;
const requestedViewport = process.env.WFC_SMOKE_VIEWPORT;
const reducedMotion = process.env.WFC_SMOKE_REDUCED_MOTION;
assert.ok(reducedMotion === undefined || reducedMotion === "1", "Expected 1 for WFC_SMOKE_REDUCED_MOTION");
assert.ok(requestedVariant === undefined || site.editors.some(editor => editor.variant === requestedVariant), "Unknown WFC_SMOKE_VARIANT");
assert.ok(requestedLocale === undefined || requestedLocale === "en" || requestedLocale === "de", "Expected en or de for WFC_SMOKE_LOCALE");
const viewportCases = packedViewportCasesV1(requestedViewport);

try {
  const descriptor = JSON.parse((await hosted.readWfcDescriptor()).toString("utf8"));
  labels = new Map(site.editors.map(editor => { assert.ok(editor.example); return [editor.variant, packedLabelsV1(descriptor, editor.variant, editor.example)]; }));
  await verifyFirstVisit();
  for (const locale of ["en", "de"] as const) for (const row of viewportCases) {
    const viewport = { width: row.width, height: row.height };
    const mobile = row.name === "mobile";
    const touch = row.touch;
    if (requestedLocale && requestedLocale !== locale) continue;
    const context = await browser.newContext({ locale, viewport, ...browserContextTouchV1(name, mobile, touch), ...(reducedMotion === "1" ? { reducedMotion: "reduce" as const } : {}) });
    context.setDefaultNavigationTimeout(timeout);
    const page = await context.newPage();
    const failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    page.on("requestfailed", request => { if (!request.failure()?.errorText.includes("ERR_ABORTED")) failures.push(request.url() + " " + request.failure()?.errorText); });
    page.on("response", response => { if (response.status() >= 400) failures.push(response.status() + " " + response.url()); });
    try {
      assert.equal((await page.goto(origin + "/"))?.status(), 200);
      assert.equal(await page.locator("html").getAttribute("lang"), locale);
      assert.equal(await page.locator("h1").innerText(), site.title[locale]);
      for (const editor of site.editors) {
        const link = page.locator('a[href^="/' + editor.variant + '/"]');
        assert.equal(await link.count(), 1, editor.variant + " start link");
        assert.ok((await link.innerText()).includes(editor.name[locale]));
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, "start page overflows viewport");
      for (const editor of site.editors) {
        if (requestedVariant && requestedVariant !== editor.variant) continue;
        console.log(JSON.stringify({ browser: name, locale, viewport, viewportName: row.name, variant: editor.variant, stage: "open" }));
        const opening = performance.now();
        const finishTransfer = measureCompletedResponses(context, request => new URL(request.url()).origin === origin);
        const link = page.locator('a[href^="/' + editor.variant + '/"]');
        await Promise.all([page.waitForURL(url => url.pathname === "/" + editor.variant + "/"), touch ? link.tap() : link.press("Enter")]);
        await ready(page, editor.variant);
        const milliseconds = Math.round(performance.now() - opening);
        const transferResult = finishTransfer();
        const windowTransferBytes = await page.evaluate(() => performance.getEntriesByType("resource").reduce((sum, entry) => sum + (entry as PerformanceResourceTiming).transferSize, 0));
        const transfer = await transferResult;
        console.log(JSON.stringify({ browser: name, locale, viewport, viewportName: row.name, variant: editor.variant, stage: "ready", firstEditorInContext: editor === site.editors[0], milliseconds, windowTransferBytes, ...transfer }));
        assert.equal(new URL(page.url()).pathname, '/' + editor.variant + '/');
        if (!touch && editor.variant === "bitmap") {
          await page.goBack();
          assert.equal(new URL(page.url()).pathname, "/");
          assert.equal(await page.locator("h1").innerText(), site.title[locale]);
          await page.goForward();
          await ready(page, editor.variant);
        }
        await page.reload();
        await ready(page, editor.variant);
        await exampleReady(page, editor, locale, touch);
        if (reducedMotion === "1") {
          const scope = page.locator('.semio-scope[data-reduced-motion="reduce"]').first();
          await scope.waitFor({ timeout });
          const descendant = scope.locator("*").first();
          await descendant.waitFor({ state: "attached", timeout });
          const style = await descendant.evaluate(node => { const css = getComputedStyle(node); return { animationDuration: css.animationDuration, animationIterationCount: css.animationIterationCount, transitionDuration: css.transitionDuration, scrollBehavior: css.scrollBehavior }; });
          assertReducedMotionStylesV1(style);
        }
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, editor.variant + " overflows the page viewport");
        await fillAndPreview(page, editor.variant, locale, touch);
        await page.goto(origin + "/");
      }
      assert.deepEqual(failures, [], "browser and resource errors");
      assert.equal((await page.goto(origin + "/wfc-route-does-not-exist/"))?.status(), 404);
      assert.equal(await page.locator("html").getAttribute("lang"), locale);
      assert.ok(await page.getByRole("alert").isVisible(), "404 must explain the missing page");
      assert.ok(await page.locator('a[href^="/bitmap/"]').isVisible(), "404 must offer editor navigation");
    } finally { await context.close(); }
  }

} finally {
  try { await browser.close(); } finally { await hosted.close(); }
}
