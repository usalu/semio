/** 📋️ Exercises Layout clipboard commands and native text editing through the real React shell. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { validateCanvasCapture } from "./media-oracles.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-clipboard", ["report.json", "console.txt", "failure.png", "blueprint.png"]);
mkdirSync(outDir, { recursive: true });
const url = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
url.searchParams.set("plugin", "layout"); url.searchParams.set("example", "demo");
const report = { url: url.href, complete: false, steps: [] }, logs = [], start = Date.now();
let browser, page, cancelled;
const save = () => { writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2)); writeFileSync(join(outDir, "console.txt"), logs.map(x => JSON.stringify(x)).join("\n")); };
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const timer = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130), terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const id = value => `[id=${JSON.stringify(value)}]`;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true });
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", permissions: ["clipboard-read", "clipboard-write"] });
  page = await context.newPage(); page.setDefaultTimeout(15000);
  page.on("console", message => logs.push({ type: message.type(), text: message.text() }));
  page.on("pageerror", error => logs.push({ type: "pageerror", text: String(error) }));
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible" }); assert.equal(await locator.count(), 1, `${label} uniqueness`); assert.ok(await locator.isEnabled(), `${label} enabled`); return locator; };
  const click = async (locator, label) => (await one(locator, label)).click();
  const faults = () => logs.filter(x => (x.type === "error" || x.type === "pageerror" || /trapped|panicked|action failed|shell fault|unreachable/i.test(x.text)) && !x.text.includes("contributions push refused empty pack"));
  const step = (name, detail) => { assert.deepEqual(faults(), [], `${name} console faults`); report.steps.push({ name, detail, ms: Date.now() - start }); save(); };
  const artifact = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  const inspector = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.inspection"]:visible');
  const openPanel = async (name, panel) => { if (!await panel().count()) await click(page.locator(`[data-tab-id=${JSON.stringify(name)}]:visible`), name); await one(panel(), name + " panel"); };
  const frames = async (pageNumber = 1) => artifact().locator('[role="treeitem"][id^="panel:framework.panel.artifact/"]').evaluateAll((rows, targetPage) => rows.map(e => ({ id: e.id.slice("panel:framework.panel.artifact/".length), text: e.textContent?.trim() ?? "" })).filter(e => new RegExp(`Page ${targetPage}\\s*·\\s*(text|image|rect)`, "i").test(e.text)).sort((a,b) => a.id.localeCompare(b.id)), pageNumber);
  const waitFrames = async (label, predicate) => {
    const end = Date.now() + 60000;
    let last;
    while (Date.now() < end) {
      const refusal = logs.find(entry => entry.type === "error" && entry.text.includes("original-turn.native-return-refused"));
      if (refusal) throw Error(`${label}: ${refusal.text.split("\n")[0]}`);
      last = await frames();
      if (predicate(last)) return last;
      await page.waitForTimeout(250);
    }
    throw Error(`${label}: ${JSON.stringify(last)}`);
  };
  const windowCoverage = process.env.SEMIO_LAYOUT_CLIPBOARD_WINDOW_COVERAGE === "1";
  const dockSelector = windowId => `[data-slot="mode-dock-tab"][data-window-id=${JSON.stringify(windowId)}]`;
  const focusWindow = async windowId => {
    const dock = page.locator(dockSelector(windowId) + ":visible");
    if (await dock.getAttribute("data-active") !== "true") {
      await click(dock.getByRole("tab"), `${windowId} dock tab`);
    }
    await dock.and(page.locator('[data-active="true"]')).waitFor({ state: "visible" });
  };
  const pageOption = async (windowId, pageId) => {
    const trigger = page.locator(`${id(windowId + "/page")}[role="combobox"]:visible`);
    if (!await trigger.count()) {
      const segment = windowId.split(/[-_ .]+/).filter(Boolean).map((part, index) => index ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("");
      await click(page.locator(`${id(`framework.window.${segment}.measures.unfold`)}:visible`), "Window Options");
    }
    const current = await (await one(trigger, `${windowId} Page option`)).getAttribute("data-published-value");
    if (current === pageId) return;
    await click(trigger, `${windowId} Page option`);
    const popup = await trigger.getAttribute("aria-controls");
    assert.ok(popup, "Page listbox identity");
    await click(page.locator(`${id(popup)} [role="option"][data-value=${JSON.stringify(pageId)}]:visible`), "target page");
    try {
      await page.waitForFunction(([element, published]) => document.getElementById(element)?.getAttribute("data-published-value") === published, [windowId + "/page", pageId], { timeout: 45000 });
    } catch (error) {
      const published = await trigger.getAttribute("data-published-value", { timeout: 1000 }).catch(() => null);
      throw new Error(`${windowId} Page expected ${pageId}; started at ${current}; published ${published}`, { cause: error });
    }
  };
  const pauseClipboardRead = () => page.evaluate(() => {
    const clipboard = navigator.clipboard;
    const nativeRead = clipboard.readText.bind(clipboard);
    const original = Object.getOwnPropertyDescriptor(clipboard, "readText");
    const restore = () => {
      if (original) Object.defineProperty(clipboard, "readText", original);
      else delete clipboard.readText;
    };
    globalThis.layoutClipboardRead = { started: false, release: restore };
    Object.defineProperty(clipboard, "readText", {
      configurable: true,
      value: async () => {
        const text = await nativeRead();
        return new Promise(resolve => {
          globalThis.layoutClipboardRead = {
            started: true,
            release: () => { restore(); resolve(text); },
          };
        });
      },
    });
  });
  const select = async frame => { await openPanel("framework.panel.artifact", artifact); await click(artifact().locator(`${id("panel:framework.panel.artifact/" + frame)}:visible`), `select ${frame}`); await focusWindow("layout-blueprint"); };
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  const clipboardText = () => page.evaluate(() => navigator.clipboard.readText());
  const waitClipboard = async (previous, label) => { const end = Date.now() + 60000; let text = ""; while (Date.now() < end) { text = await clipboardText(); if (text && text !== previous) return text; await page.waitForTimeout(250); } throw Error(`${label}: system clipboard did not publish new text`); };
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" || !!document.documentElement.getAttribute("data-semio-os-error"), undefined, { timeout: 240000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const canvas = page.locator('[data-surface-id="window:layout-blueprint"] canvas:not([aria-hidden="true"]):visible');
  await one(canvas, "Blueprint canvas"); const capture = await canvas.screenshot(); await validateCanvasCapture(capture); writeFileSync(join(outDir, "blueprint.png"), capture);
  await openPanel("framework.panel.artifact", artifact);
  const baseline = await waitFrames("demo frames", rows => ["frame-text-1", "frame-image-1", "frame-1"].every(id => rows.some(row => row.id === id)));
  step("demo", { baseline });
  await select("frame-text-1"); const oldClipboard = await clipboardText(); await page.keyboard.press(`${mod}+c`); const first = await waitClipboard(oldClipboard, "copy text frame");
  await select("frame-image-1"); await page.keyboard.press(`${mod}+c`); const latest = await waitClipboard(first, "copy image frame");
  assert.notEqual(latest, first, "successive copy publications differ"); step("copy-latest", { firstBytes: first.length, latestBytes: latest.length });
  if (process.env.SEMIO_LAYOUT_CLIPBOARD_REMOUNT_COVERAGE === "1") {
    const dock = page.locator(dockSelector("layout-blueprint"));
    await pauseClipboardRead();
    try {
      await canvas.click({ button: "right" });
      await click(page.getByRole("menuitem", { name: "Paste", exact: true }), "Blueprint Paste before closing");
      await page.waitForFunction(() => globalThis.layoutClipboardRead?.started);
      await click(dock.locator('[data-slot="mode-dock-tab-close"]:visible'), "close Blueprint");
      await dock.waitFor({ state: "detached" });
      await page.keyboard.press(mod + "+p");
      const search = page.locator('input[id$="ui.search.input"]:visible');
      await one(search, "command palette");
      await search.fill("Blueprint");
      await click(page.locator('[data-command-item-id="window.layout-blueprint"]:visible'), "reopen Blueprint from the palette");
      await dock.waitFor({ state: "visible" });
      await one(canvas, "reopened Blueprint canvas");
      const refused = page.waitForEvent("console", { predicate: message =>
        message.type() === "warning" && /paste refused: owner-mismatch .*window=layout-blueprint/.test(message.text()),
      });
      await page.evaluate(() => globalThis.layoutClipboardRead?.release());
      await refused;
      await openPanel("framework.panel.artifact", artifact);
      assert.deepEqual(await frames(), baseline, "the reopened window does not receive the retired Paste");
      step("paste-refuses-retired-window-mount", { window: "layout-blueprint", frames: baseline.length });
    } finally {
      await page.evaluate(() => globalThis.layoutClipboardRead?.release());
    }
  }
  let previewOwner, previewBefore;
  if (windowCoverage) {
    previewOwner = await page.locator('[data-slot="mode-dock-tab"][data-window-id*="preview"]:visible').first().getAttribute("data-window-id");
    assert.ok(previewOwner, "Preview is mounted beside Blueprint");
    await pageOption("layout-blueprint", "page-1");
    await pageOption(previewOwner, "page-2");
    await openPanel("framework.panel.artifact", artifact);
    previewBefore = await frames(2);
    await focusWindow("layout-blueprint");
    await pauseClipboardRead();
    try {
      await canvas.click({ button: "right" });
      await click(page.getByRole("menuitem", { name: "Paste", exact: true }), "Blueprint Paste context command");
      await page.waitForFunction(() => globalThis.layoutClipboardRead?.started);
      await focusWindow(previewOwner);
    } finally {
      await page.evaluate(() => globalThis.layoutClipboardRead?.release());
    }
  } else {
    await page.keyboard.press(`${mod}+v`);
  }
  await openPanel("framework.panel.artifact", artifact);
  let pasted = await waitFrames("paste image", rows => rows.length === baseline.length + 1 && baseline.every(row => rows.some(next => next.id === row.id)));
  const added = pasted.filter(row => !baseline.some(old => old.id === row.id)); assert.equal(added.length, 1); assert.match(added[0].text, /Page 1\s*·\s*image/i, "paste uses latest copied image rather than earlier text");
  step("paste-latest", { added: added[0], frames: pasted });
  if (windowCoverage) {
    assert.deepEqual(await frames(2), previewBefore, "the later Preview focus does not retarget Paste");
    step("paste-preserves-original-window", { preview: previewOwner, inserted: added[0].id });
  }
  if (process.env.SEMIO_LAYOUT_CLIPBOARD_IDENTITY_COVERAGE === "1") {
    await focusWindow("layout-blueprint");
    await page.keyboard.press(mod + "+z");
    await openPanel("framework.panel.artifact", artifact);
    await waitFrames("undo first Paste", rows => JSON.stringify(rows) === JSON.stringify(baseline));
    await focusWindow("layout-blueprint");
    await page.keyboard.press(mod + "+v");
    await openPanel("framework.panel.artifact", artifact);
    pasted = await waitFrames("paste after undo", rows => rows.length === baseline.length + 1);
    const repeated = pasted.filter(row => !baseline.some(old => old.id === row.id));
    assert.equal(repeated.length, 1);
    assert.match(repeated[0].text, /Page 1\s*·\s*image/i);
    assert.notEqual(repeated[0].id, added[0].id, "a new Paste admission gets a fresh frame after undo");
    step("paste-after-undo-has-fresh-identity", { first: added[0].id, repeated: repeated[0].id });
  }
  await select("frame-image-1"); await page.keyboard.press(`${mod}+x`); await openPanel("framework.panel.artifact", artifact);
  const cut = await waitFrames("cut original image", rows => rows.length === pasted.length - 1 && !rows.some(row => row.id === "frame-image-1") && pasted.filter(row => row.id !== "frame-image-1").every(row => rows.some(next => next.id === row.id)));
  step("cut", { frames: cut });
  await focusWindow("layout-blueprint"); await page.keyboard.press(`${mod}+z`); await openPanel("framework.panel.artifact", artifact);
  const restored = await waitFrames("undo cut", rows => JSON.stringify(rows) === JSON.stringify(pasted)); step("undo-cut", { frames: restored });
  await click(artifact().locator(`${id("panel:framework.panel.artifact/layout-document.page.page-1")}:visible`), "Page 1");
  await openPanel("framework.panel.inspection", inspector);
  const story = inspector().locator('textarea[id*="layout-play-inspector.global.story.story-1.content.span.0."]:visible');
  if (!await story.count()) await click(inspector().locator(':is([id="layout-play-inspector.global.story.story-1.content"],[id$="/layout-play-inspector.global.story.story-1.content"]):visible'), "story disclosure");
  await one(story, "story editor"); const original = await story.inputValue(); assert.ok(original.length > 0);
  await story.focus(); await page.keyboard.press(`${mod}+a`); await page.keyboard.press(`${mod}+c`); await page.keyboard.press(`${mod}+x`); assert.equal(await story.inputValue(), "", "focused text cut is native"); await page.keyboard.press(`${mod}+v`); assert.equal(await story.inputValue(), original, "focused text paste restores native text");
  await page.keyboard.press("Tab"); await openPanel("framework.panel.artifact", artifact);
  const afterText = await frames(); assert.deepEqual(afterText, pasted, "native editable clipboard did not mutate artifact frames");
  step("editable-suppression", { restoredTextLength: original.length, frames: afterText });
  report.complete = true; save();
} catch (error) { report.failure = String(error?.stack ?? error); if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); save(); console.error(report.failure); process.exitCode = 1; }
finally { clearTimeout(timer); process.off("SIGINT", interrupt); process.off("SIGTERM", terminate); await browser?.close().catch(() => {}); }
