/** 🖼️ Imports the painted Drawing archive and observes its pixels across the real role switch. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { bluePaintCount } from "./browser-drawing-pixels.mjs";
import { attribute, editorApp, editorPreviewKind, editorPreviewSuffix, optionsToggle, pairedViewerWindow, viewerApp, viewerPreviewKind, windowBody } from "./browser-layout-window-targets.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/viewer-painted-drawing.fixture.json"), "utf8"));
const { x, y, width, height } = fixture.rectangle;
const interior = [x + 20, y + 20, width - 40, height - 40];
const exterior = [x - 30, y + 20, 20, height - 40];
const minimumInterior = interior[2] * interior[3] * 0.9;
const maximumExterior = 4;
const archiveName = "viewer-painted.semio-archive";
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-viewer-drawing",
  ["report.json", "console.txt", "failure.png", "editor-before.png", "editor-imported.png", "viewer-imported.png"]);
mkdirSync(outDir, { recursive: true });
const target = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
target.searchParams.set("plugin", "layout");
target.searchParams.set("example", "demo");
target.searchParams.set("role", "editor");
const logs = [];
const report = { url: target.href, complete: false, checks: [] };
let browser, page, cancelled;
function save() {
  writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  writeFileSync(join(outDir, "console.txt"), logs.map(item => JSON.stringify(item)).join("\n"));
}
function cancel(reason, code) {
  if (cancelled) return;
  cancelled = reason;
  report.failure = reason;
  save();
  void browser?.close().catch(() => {});
  process.exitCode = code;
  setTimeout(() => process.exit(code), 5000).unref();
}
const deadline = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130);
const terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);

const dock = '[data-slot="mode-dock-tab"][data-window-id]';
async function one(locator, label) {
  await locator.first().waitFor({ state: "visible", timeout: 30000 });
  assert.equal(await locator.count(), 1, label + " uniqueness");
  assert.ok(await locator.isEnabled(), label + " enabled");
  return locator;
}
const tab = windowId => page.locator(dock + attribute("data-window-id", windowId) + ' [role="tab"]:visible');
const body = (windowId, kind, app) => page.locator(windowBody(windowId, kind, app) + ":visible");
const canvas = owner => owner.locator('canvas:not([aria-hidden="true"]):visible');
function windowIds() {
  return page.locator(dock + ":visible").evaluateAll(tabs => [...new Set(tabs.map(tab => tab.dataset.windowId))]);
}
async function poll(label, observe, pass, ms = 120000) {
  const until = Date.now() + ms;
  let last;
  do {
    last = await observe();
    if (pass(last)) return last;
    await page.waitForTimeout(300);
  } while (Date.now() < until);
  assert.fail(label + ": " + JSON.stringify(last));
}
async function sample(locator, name) {
  const bytes = await locator.screenshot();
  if (name) writeFileSync(join(outDir, name), bytes);
  const paint = await sharp(bytes).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  return { interior: bluePaintCount(paint, interior), exterior: bluePaintCount(paint, exterior) };
}
const painted = counts => counts.interior >= minimumInterior && counts.exterior <= maximumExterior;
async function selectFixturePage(windowId) {
  const key = windowId + "/page";
  const option = page.locator(attribute("id", key) + '[role="combobox"]:visible');
  if (!await option.count()) {
    const unfold = page.locator(attribute("id", optionsToggle(windowId, "unfold")) + ":visible");
    await (await one(unfold, "Page Options")).click();
  }
  await one(option, "Page option");
  if (await option.getAttribute("data-published-value") !== fixture.pageId) {
    await option.click();
    const controls = await option.getAttribute("aria-controls");
    assert.ok(controls, "Page listbox identity");
    const choice = page.locator(attribute("id", controls) + ' [role="option"]' +
      attribute("data-value", fixture.pageId) + ":visible");
    await (await one(choice, "Painted page choice")).click();
  }
  await page.waitForFunction(([id, expected]) => document.getElementById(id)?.getAttribute("data-published-value") === expected,
    [key, fixture.pageId], { timeout: 60000 });
  const fold = page.locator(attribute("id", optionsToggle(windowId, "fold")) + ":visible");
  await (await one(fold, "Fold Page Options")).click();
  await option.waitFor({ state: "hidden" });
}
try {
  const archive = resolve(generated, archiveName);
  assert.equal(relative(generated, archive), archiveName, "fixture lives in generated output");
  const input = readFileSync(archive);
  assert.ok(input.length > 32, "painted archive was generated");
  report.archive = { name: archiveName, bytes: input.length, sha256: createHash("sha256").update(input).digest("hex") };
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true });
  page = await (await browser.newContext({ viewport: { width: 2400, height: 1800 }, deviceScaleFactor: 1, locale: "en-US" })).newPage();
  page.setDefaultTimeout(15000);
  page.on("console", message => logs.push({ type: message.type(), text: message.text() }));
  page.on("pageerror", error => logs.push({ type: "pageerror", text: String(error) }));
  await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-error") ||
    document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const before = await poll("Layout Editor window cohort", windowIds,
    ids => ids.includes("layout-preview") && ids.includes("layout-blueprint"));
  await (await one(tab("layout-preview"), "initial Editor Preview")).click();
  const baseline = await sample(await one(canvas(body(editorPreviewKind, editorPreviewKind, editorApp)), "initial canvas"), "editor-before.png");
  assert.ok(baseline.interior <= maximumExterior, "Demo lacks the archived paint");
  await (await one(tab("layout-blueprint"), "initial Blueprint")).click();

  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  const search = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
  await (await one(search, "command search")).fill("Import Document");
  const importId = "command.app.layout.s.layout.layout@1/*#editor.importArtifactDocument";
  const command = page.locator('[role="dialog"] ' + attribute("data-command-item-id", importId) + ":visible");
  const chooserEvent = page.waitForEvent("filechooser", { timeout: 30000 });
  await (await one(command, "Import Document command")).click();
  const chooser = await chooserEvent;
  assert.equal(chooser.isMultiple(), false);
  await chooser.setFiles(archive);
  const newPreviews = () => windowIds().then(ids => ids.filter(id => id.endsWith(editorPreviewSuffix) && !before.includes(id)));
  const [importedPreview] = await poll("archive creates an Editor Preview owner", newPreviews, ids => ids.length === 1);
  await (await one(tab(importedPreview), "imported Editor Preview")).click();
  await selectFixturePage(importedPreview);
  const editorOwner = await one(body(importedPreview, editorPreviewKind, editorApp), "imported Editor window");
  const editorInstance = await editorOwner.getAttribute("data-surface-session-instance-id");
  assert.match(editorInstance, /^\d+$/, "imported Editor instance");
  const editor = await one(canvas(editorOwner), "imported Editor canvas");
  const editorCounts = await poll("imported child paint in Editor Preview", () => sample(editor), painted);
  await sample(editor, "editor-imported.png");
  report.checks.push({ name: "editor-import", owner: importedPreview, session: editorInstance, baseline, paint: editorCounts });
  save();

  const role = page.locator('[id="playground.navbar.roles"] [data-role="viewer"]:visible');
  await (await one(role, "Viewer role")).click();
  const viewerPreview = pairedViewerWindow(importedPreview);
  await (await one(tab(viewerPreview), "imported document's Viewer Preview tab")).click();
  const viewerOwner = await one(body(viewerPreview, viewerPreviewKind, viewerApp), "imported Viewer window");
  const viewerInstance = await viewerOwner.getAttribute("data-surface-session-instance-id");
  assert.match(viewerInstance, /^\d+$/, "imported Viewer instance");
  assert.notEqual(viewerInstance, editorInstance, "Viewer is a separate app instance");
  await selectFixturePage(viewerPreview);
  const viewer = await one(canvas(viewerOwner), "Viewer canvas");
  const viewerCounts = await poll("imported child paint in Viewer", () => sample(viewer), painted);
  await sample(viewer, "viewer-imported.png");
  report.checks.push({ name: "viewer-import", owner: viewerPreview, session: viewerInstance, page: fixture.pageId, paint: viewerCounts });
  const errors = logs.filter(item => (item.type === "error" || item.type === "pageerror" ||
    /trapped|panicked|action failed|shell fault|unreachable/i.test(item.text)) &&
    !item.text.includes("contributions push refused empty pack"));
  assert.deepEqual(errors, [], "browser faults");
  report.complete = true;
} catch (error) {
  if (!cancelled) {
    report.failure = String(error?.stack ?? error);
    process.exitCode = 1;
    if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
  }
  console.error(report.failure);
} finally {
  clearTimeout(deadline);
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", terminate);
  await browser?.close().catch(() => {});
  save();
}
