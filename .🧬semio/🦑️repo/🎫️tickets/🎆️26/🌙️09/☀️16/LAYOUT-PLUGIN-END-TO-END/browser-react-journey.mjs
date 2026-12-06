/** ⚛️ Exercises the declared React Layout host through its public controls. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { validateMedia, compareEditedGeometry, validateCanvasCapture } from "./media-oracles.mjs";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const contract = JSON.parse(readFileSync(join(ticket, "browser-journey.json"), "utf8"));
const children = ["report.json", "console.txt", "failure.png", "boot-canvas.png", "baseline.svg", "baseline.png", "edited.svg", "edited.png", "edited.pdf", "edited.semio-archive", "downloads", join("downloads", "a".repeat(36))];
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react", children);
mkdirSync(outDir, { recursive: true });
const report = { url: process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout&example=demo", renderer: "react", steps: [], complete: false };
const logs = [];
const start = Date.now();
let browser, page, cancelled;
const save = () => { writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2)); writeFileSync(join(outDir, "console.txt"), logs.map(x => JSON.stringify(x)).join("\n")); };
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; report.complete = false; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const timeout = setTimeout(() => cancel("deadline", 124), 600000);
const stop = signal => cancel(signal, signal === "SIGINT" ? 130 : 143);
const interrupt = () => stop("SIGINT"), terminate = () => stop("SIGTERM");
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const id = value => `[id=${JSON.stringify(value)}]`;
const segment = raw => raw.split(/[-_ .]+/).filter(Boolean).map((part, i) => i ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("");
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true });
  page = await context.newPage();
  if (process.env.SEMIO_LAYOUT_BRIDGE_DIAGNOSTIC === "1") {
    const { installBridgeDiagnostic } = await import("./react-bridge-diagnostic.mjs");
    await installBridgeDiagnostic(page, report);
  }
  page.on("console", message => logs.push({ type: message.type(), text: message.text() }));
  page.on("pageerror", error => logs.push({ type: "pageerror", text: String(error) }));
  page.setDefaultTimeout(15000);
  const artifact = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  const inspector = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.inspection"]:visible');
  const snapshot = () => page.evaluate(() => {
    const panel = document.querySelector('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]');
    const rows = [...(panel?.querySelectorAll('[role="treeitem"][id]') ?? [])];
    const tabs = [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')].filter(e => e.getClientRects().length);
    const active = tabs.filter(e => e.getAttribute("data-active") === "true" && /blueprint/i.test(e.dataset.windowId));
    return { ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), panels: panel ? 1 : 0, frameIds: rows.map(e => e.id).filter(x => x.startsWith("frame-")).sort(), pageIds: rows.map(e => e.id).filter(x => x.startsWith("layout-document.page.")).sort(), owner: active.length === 1 ? active[0].dataset.windowId : null, windows: [...new Set(tabs.map(e => e.dataset.windowId))].sort() };
  });
  const poll = async (label, predicate, ms = 45000) => { const until = Date.now() + ms; let last; while (Date.now() < until) { last = await snapshot(); if (last.error) throw Error(`shell error: ${last.error}`); if (await predicate(last)) return last; await page.waitForTimeout(200); } throw Error(`${label}: ${JSON.stringify(last)}`); };
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible" }); assert.equal(await locator.count(), 1, `${label} must have one visible control`); assert.ok(await locator.isEnabled(), `${label} enabled`); return locator; };
  const click = async (locator, label) => (await one(locator, label)).click();
  const record = async (name, detail) => { const faults = logs.filter(x => (x.type === "error" || x.type === "pageerror" || /trapped|panicked|action failed|shell fault|unreachable|import.*(?:failed|unreadable|cancelled)/i.test(x.text)) && !x.text.includes("contributions push refused empty pack")); assert.deepEqual(faults, [], `${name} console faults`); report.steps.push({ name, detail, state: await snapshot(), ms: Date.now() - start }); save(); console.log(`[DEBUG] ${name} ${JSON.stringify(detail)}`); };
  const panel = async (name, locator) => { if (!await locator().count()) await click(page.locator(`[data-tab-id=${JSON.stringify(name)}]:visible`), name); await one(locator(), name + " panel"); };
  const openArtifact = () => panel("framework.panel.artifact", artifact);
  const closeArtifact = async () => { if (await artifact().count()) { await click(page.locator('[data-tab-id="framework.panel.artifact"]:visible'), "Artifact tab"); await poll("Artifact closes", s => !s.panels); } };
  const pane = owner => page.locator(`${id(`framework.window.${segment(owner)}.engagement`)} [data-slot="window-action-pane"]:visible`);
  const openActions = async owner => { if (!await pane(owner).count()) await click(page.locator(`${id(`framework.window.${segment(owner)}.engagement.toggle`)}:visible`), "Actions toggle"); await one(pane(owner), "Actions pane"); };
  const commandLabels = { addFrame: "Add Frame", exportSvg: "Export Svg", exportPng: "Export Png", exportPdf: "Export Pdf", exportArtifactDocument: "Export Document", importArtifactDocument: "Import Document" };
  const commandKey = action => `app.layout.s.layout.layout@1/*#editor.${action}`;
  const selectCommand = async action => {
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const input = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
    await (await one(input, "command search")).fill(commandLabels[action]);
    const item = page.locator(`[role="dialog"] [data-command-item-id=${JSON.stringify(`command.${commandKey(action)}`)}]:visible`);
    await click(item, `${action} command`);
  };
  const stageCommand = async (action, args) => {
    await selectCommand(action);
    const key = commandKey(action);
    for (const [name, value] of Object.entries(args)) {
      const field = page.locator(`${id(`command.${key}.arg.${name}`)}:visible`);
      if (name === "kind") {
        const trigger = field.locator('[role="combobox"]:visible'); await click(trigger, "kind selector");
        const controls = await trigger.getAttribute("aria-controls"); assert.ok(controls, "kind listbox identity");
        const option = page.locator(`${id(controls)} [role="option"][data-value=${JSON.stringify(value)}]:visible`);
        await click(option, "kind option"); await click(trigger, "verify kind");
        assert.equal(await (await one(option, "selected kind")).getAttribute("aria-selected"), "true"); await trigger.press("Escape");
      } else { const input = field.locator('input:not([type="hidden"]):visible, textarea:visible'); await (await one(input, name)).fill(String(value)); await input.press("Tab"); }
    }
    return one(page.locator(`${id(`command-${key}-execute`)}:visible`), `${action} execute`);
  };
  const stage = async (owner, action, args = {}) => {
    await openActions(owner);
    const scope = pane(owner), row = scope.locator(`${id(`action.${action}`)}:visible`);
    let execute = scope.locator(`[id$=".action.${action}.execute"]:visible`);
    if (!await execute.count()) { await click(row, action); if (!Object.keys(args).length && !await execute.count()) return null; }
    await one(execute, action + " execute");
    for (const [name, value] of Object.entries(args)) {
      const field = scope.locator(`${id(`action.${action}.arg.${name}`)}:visible`);
      if (name === "kind") {
        const trigger = field.locator('[role="combobox"]:visible');
        await click(trigger, "kind selector");
        const controls = await trigger.getAttribute("aria-controls"); assert.ok(controls, "kind listbox identity");
        const option = page.locator(`${id(controls)} [role="option"][data-value=${JSON.stringify(value)}]:visible`);
        await click(option, "kind option");
        await click(trigger, "verify kind");
        assert.equal(await (await one(option, "selected kind")).getAttribute("aria-selected"), "true");
        await trigger.press("Escape");
      } else { const input = field.locator('input:not([type="hidden"]):visible, textarea:visible'); await (await one(input, name)).fill(String(value)); await input.press("Tab"); }
    }
    return execute;
  };
  const run = async (owner, action, args = {}) => { const execute = await stage(owner, action, args); if (execute) { await execute.focus(); await execute.press("Enter"); } };
  const same = (a, b) => JSON.stringify(a.frameIds) === JSON.stringify(b.frameIds) && JSON.stringify(a.pageIds) === JSON.stringify(b.pageIds);
  const download = async (owner, action, filename) => { await closeArtifact(); const pending = page.waitForEvent("download", { timeout: 120000 }); await selectCommand(action); const d = await pending; assert.equal(await d.failure(), null); assert.ok(d.suggestedFilename().endsWith(filename.slice(filename.lastIndexOf(".")))); const path = join(outDir, filename); await d.saveAs(path); const bytes = readFileSync(path); assert.ok(bytes.length > 32); return { path, bytes }; };
  const selectPage = async () => { await openArtifact(); await click(artifact().locator(`${id("layout-document.page.page-1")}:visible`), "content page"); };
  const textInput = () => inspector().locator('textarea[id^="layout-play-inspector.global.story.story-1.content.span.0."]:visible');
  const openInspector = async () => { await panel("framework.panel.inspection", inspector); if (!await textInput().count()) await click(inspector().locator(`${id("layout-play-inspector.global.story.story-1.content")}:visible`), "story disclosure"); await one(textInput(), "story input"); };
  const marker = async (value, previous) => { await openInspector(); assert.equal(await textInput().inputValue(), previous); const old = await textInput().elementHandle(); assert.ok(old); try { await textInput().fill(value); await textInput().press("Tab"); const deadline = Date.now() + 45000; while (Date.now() < deadline) { if (await old.evaluate(e => !e.isConnected) && await textInput().count() === 1 && await textInput().inputValue() === value && !await textInput().evaluate(e => e === document.activeElement)) return; await page.waitForTimeout(200); } throw Error("Committed story projection did not replace the original input"); } finally { await old.dispose(); } };

  await page.goto(report.url, { waitUntil: "domcontentloaded" });
  const boot = await poll("Layout boot", s => s.ready === "layout" && s.owner, 180000); let owner = boot.owner;
  const canvas = page.locator(`[data-surface-id=${JSON.stringify(`window:${owner}`)}] canvas:not([aria-hidden="true"]):visible`); await one(canvas, "visible Blueprint canvas"); const capture = await canvas.screenshot(); writeFileSync(join(outDir, "boot-canvas.png"), capture); await record("boot", await validateCanvasCapture(capture));
  await openArtifact(); let baseline = await poll("demo rows", s => s.panels && s.pageIds.length === contract.demo.pageIds.length && s.frameIds.length >= 3); assert.deepEqual(baseline.pageIds, contract.demo.pageIds); for (const frame of contract.demo.requiredFrames) assert.ok(baseline.frameIds.includes(frame)); await record("demo", baseline);
  await selectPage(); const beforeSvg = await download(owner, "exportSvg", "baseline.svg"); const beforePng = await download(owner, "exportPng", "baseline.png"); await validateMedia("svg", beforeSvg.bytes, baseline.pageIds.length, contract.geometry); await validateMedia("png", beforePng.bytes, baseline.pageIds.length, contract.geometry); await record("baseline-media", { valid: true });
  const staged = await stageCommand("addFrame", contract.frame); await openArtifact(); baseline = await snapshot(); await staged.focus(); await staged.press("Enter"); const created = await poll("created frame", s => s.panels && s.frameIds.length === baseline.frameIds.length + 1 && JSON.stringify(s.pageIds) === JSON.stringify(baseline.pageIds)); const newFrames = created.frameIds.filter(x => !baseline.frameIds.includes(x)); assert.equal(newFrames.length, 1); assert.ok(baseline.frameIds.every(x => created.frameIds.includes(x)));
  await page.keyboard.press(process.platform === "darwin" ? "Meta+z" : "Control+z"); const undone = await poll("undo", s => s.panels && same(s, baseline)); await page.keyboard.press(process.platform === "darwin" ? "Meta+Shift+z" : "Control+Shift+z"); const redone = await poll("redo", s => s.panels && same(s, created)); await record("exact-create-undo-redo", { baseline, created, undone, redone, createdId: newFrames[0] });
  await marker(contract.marker, contract.demo.stockText); await record("story-marker", { marker: contract.marker }); await selectPage(); const svg = await download(owner, "exportSvg", "edited.svg"); const png = await download(owner, "exportPng", "edited.png"); await validateMedia("svg", svg.bytes, redone.pageIds.length, contract.geometry); await validateMedia("png", png.bytes, redone.pageIds.length, contract.geometry); await compareEditedGeometry(beforeSvg.bytes, beforePng.bytes, svg.bytes, png.bytes, contract.geometry); const pdf = await download(owner, "exportPdf", "edited.pdf"); const pdfCheck = await validateMedia("pdf", pdf.bytes, redone.pageIds.length, { ...contract.geometry, text: contract.marker }); assert.ok(!pdfCheck.text.includes(contract.demo.stockText)); await record("edited-media", { pdf: pdfCheck, geometry: true });
  await openArtifact(); const saved = await snapshot(); const archive = await download(owner, "exportArtifactDocument", "edited.semio-archive"); await openArtifact(); assert.ok(same(await snapshot(), saved)); await record("archive-export", { bytes: archive.bytes.length, owner, saved });
  await closeArtifact(); await run(owner, "addPage"); await openArtifact(); const changed = await poll("original-only page", s => s.pageIds.length === saved.pageIds.length + 1); const extra = changed.pageIds.filter(x => !saved.pageIds.includes(x)); assert.equal(extra.length, 1); assert.ok(saved.pageIds.every(x => changed.pageIds.includes(x))); await marker(contract.originalOnlyMarker, contract.marker); await record("diverge-original", { page: extra[0], marker: contract.originalOnlyMarker });
  const before = new Set((await snapshot()).windows); await closeArtifact(); const pending = page.waitForEvent("filechooser", { timeout: 30000 }); await selectCommand("importArtifactDocument"); const chooser = await pending; assert.equal(chooser.isMultiple(), false); await chooser.setFiles(archive.path); const imported = await poll("new owner", s => s.windows.some(x => !before.has(x) && /blueprint/i.test(x)), 120000); const owners = imported.windows.filter(x => !before.has(x) && /blueprint/i.test(x)); assert.equal(owners.length, 1); owner = owners[0]; assert.notEqual(owner, saved.owner); await click(page.locator(`[data-slot="mode-dock-tab"][data-window-id=${JSON.stringify(owner)}]:visible`), "imported owner"); await openArtifact(); const restored = await poll("restored document", s => s.owner === owner && s.panels && same(s, saved), 120000); assert.ok(!restored.pageIds.includes(extra[0])); await openInspector(); assert.equal(await textInput().inputValue(), contract.marker); assert.notEqual(await textInput().inputValue(), contract.originalOnlyMarker); await record("archive-restore", { owner, restored, excludesOriginalOnlyPage: true, excludesOriginalOnlyMarker: true });
  report.complete = true; save();
} catch (error) { if (!cancelled) { report.failure = String(error?.stack ?? error); process.exitCode = 1; } save(); if (page && !cancelled) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); console.error(report.failure); }
finally { clearTimeout(timeout); process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); await browser?.close().catch(() => {}); save(); }
