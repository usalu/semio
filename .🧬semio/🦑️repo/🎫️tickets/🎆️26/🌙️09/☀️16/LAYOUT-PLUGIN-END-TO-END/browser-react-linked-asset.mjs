/** 🖼️ Verifies the named linked-asset example through the React UI and actual SVG download. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { linkedProxyColors } from "./browser-physical-interactions.mjs";
import { validateCanvasCapture } from "./media-oracles.mjs";
import { awaitLayoutDownload } from "./layout-download-wait.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const contract = JSON.parse(readFileSync(join(ticket, "browser-journey.json"), "utf8"));
const linked = contract.physicalInteractions.linkedAsset;
const placement = process.env.SEMIO_LAYOUT_LINKED_PLACEMENT === "1";
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-linked", ["report.json", "console.txt", "failure.png", "linked.svg", "downloads", join("downloads", "a".repeat(36))]);
mkdirSync(outDir, { recursive: true });
const target = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
target.searchParams.set("plugin", "layout"); target.searchParams.set("example", linked.exampleId);
const report = { url: target.href, steps: [], complete: false };
const logs = [];
const log = (type, text) => {
  if (logs.length === 200) logs.shift();
  logs.push({ type, text: text.slice(0, 2048) });
};
let browser, page;
const save = () => {
  writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  writeFileSync(join(outDir, "console.txt"), logs.map(entry => JSON.stringify(entry)).join("\n"));
};
const record = (name, detail) => { report.steps.push({ name, detail }); save(); };
let cancelled;
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; report.complete = false; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const deadline = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130), terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const authoredId = value => ":is([id=" + JSON.stringify(value) + "],[id$=" + JSON.stringify("/" + value) + "])";
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
  const [{ chromium }, { JSDOM }] = await Promise.all([import("playwright"), import("jsdom")]);
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
  page = await (await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true })).newPage();
  const faults = [];
  page.on("pageerror", error => { const text = String(error); faults.push(text); log("pageerror", text); });
  page.on("console", message => {
    const type = message.type(), text = message.text();
    log(type, text);
    if (type === "error" && !text.includes("contributions push refused empty pack")) faults.push(text);
  });
  await page.addInitScript(() => {
    const seen = new WeakMap();
    new MutationObserver(() => {
      for (const notice of document.querySelectorAll("[data-notice-code]")) {
        const code = notice.getAttribute("data-notice-code");
        const text = notice.textContent.trim();
        const value = code + ": " + text;
        if (seen.get(notice) === value) continue;
        seen.set(notice, value);
        console.info("[layout journey notice] " + value);
      }
    }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-notice-code"] });
  });
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible", timeout: 30000 }); assert.equal(await locator.count(), 1, label); assert.ok(await locator.isEnabled(), label); return locator; };
  await page.goto(report.url, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const ownerTab = page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible');
  const owner = await (await one(ownerTab, "active Blueprint owner")).getAttribute("data-window-id");
  const canvas = page.locator(`[data-surface-id=${JSON.stringify(`window:${owner}`)}] canvas:not([aria-hidden="true"]):visible`);
  const paint = await validateCanvasCapture(await (await one(canvas, "Blueprint canvas")).screenshot());
  const openPanel = async key => {
    const panel = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=' + JSON.stringify(key) + ']:visible');
    if (!await panel.count()) await (await one(page.locator('[data-tab-id=' + JSON.stringify(key) + ']:visible'), key + " tab")).click();
    return one(panel, key + " panel");
  };
  const frameIds = panel => panel.locator('[role="treeitem"][id]').evaluateAll(rows =>
    rows.map(row => row.id.split("/").at(-1)).filter(value => value.startsWith("frame-")).sort()
  );
  let artifact = await openPanel("framework.panel.artifact");
  await one(artifact.locator(authoredId(linked.originalFrameId) + ":visible"), "linked frame");
  const original = await frameIds(artifact);
  record("linked-frame-painted", { owner, paint, frames: original });
  if (placement) {
    const catalogue = await openPanel("framework.panel.catalogue");
    const row = await one(catalogue.locator(authoredId(linked.rowKey) + ":visible"), "linked asset catalogue row");
    const handle = await one(row.locator('[data-slot="drag-handle"][data-drag-role="transfer"]:visible'), "link transfer handle");
    const [from, to] = await Promise.all([handle.boundingBox(), canvas.boundingBox()]);
    assert.ok(from && to, "link and Blueprint have drag bounds");
    const start = { x: from.x + from.width / 2, y: from.y + from.height / 2 };
    const end = { x: to.x + to.width * 0.62, y: to.y + to.height * 0.6 };
    const hit = await page.evaluate(({ start, end }) => {
      const handle = document.elementFromPoint(start.x, start.y)?.closest('[data-slot="drag-handle"]');
      const surface = document.elementFromPoint(end.x, end.y)?.closest("[data-surface-id]");
      return { handleRole: handle?.getAttribute("data-drag-role"), surface: surface?.getAttribute("data-surface-id") };
    }, { start, end });
    record("linked-drag-targets", { start, end, hit });
    assert.equal(hit.handleRole, "transfer", "pointer starts on the catalogue transfer handle");
    assert.equal(hit.surface, `window:${owner}`, "pointer drops on the addressed Blueprint");
    await page.mouse.move(start.x, start.y);
    await page.mouse.down();
    try {
      await page.mouse.move(end.x, end.y, { steps: 12 });
    } finally { await page.mouse.up(); }
    artifact = await openPanel("framework.panel.artifact");
    await page.waitForFunction(baseCount => {
      const area = document.querySelector('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]');
      const frames = [...(area?.querySelectorAll('[role="treeitem"][id]') ?? [])].filter(row => row.id.split("/").at(-1).startsWith("frame-"));
      return frames.length === baseCount + 1;
    }, original.length, { timeout: 45000 });
    const after = await frameIds(artifact);
    assert.ok(original.every(frame => after.includes(frame)));
    const added = after.filter(frame => !original.includes(frame));
    assert.equal(added.length, 1, "one fresh frame");
    report.placedFrame = added[0];
    record("linked-frame-placed", { frame: added[0] });
  }
  await (await one(artifact.locator(authoredId(linked.pageRowKey) + ":visible"), "linked page")).click();
  await (await one(page.locator('[data-tab-id="framework.panel.artifact"]:visible'), "Artifact tab")).click();
  const result = await awaitLayoutDownload(page, "exportSvg", async () => {
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const input = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
    await (await one(input, "command search")).fill("Export Svg");
    const command = page.locator('[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.exportSvg"]:visible');
    await (await one(command, "SVG command")).click();
    const execute = page.locator('[id="command-app.layout.s.layout.layout@1/*#editor.exportSvg-execute"]:visible');
    if (await execute.count()) await (await one(execute, "SVG execute")).press("Enter");
    record("svg-command-submitted", { owner });
  });
  assert.equal(await result.failure(), null); assert.ok(result.suggestedFilename().endsWith(".svg")); await result.saveAs(join(outDir, "linked.svg"));
  const dom = new JSDOM(readFileSync(join(outDir, "linked.svg"), "utf8"), { contentType: "image/svg+xml" });
  let refs; try { refs = [...dom.window.document.querySelectorAll("image")].map(node => node.getAttribute("href")); } finally { dom.window.close(); }
  assert.equal(refs.length, placement ? 2 : 1);
  assert.ok(refs[0]?.startsWith("data:image/png;base64,"));
  assert.ok(refs.every(ref => ref === refs[0]), "frames share the original encoded proxy");
  const colors = await linkedProxyColors(Buffer.from(refs[0].split(",")[1], "base64"));
  assert.deepEqual(faults, []); report.complete = true; report.owner = owner; report.frame = linked.originalFrameId; report.rasterCount = refs.length; report.colors = colors; report.paint = paint; save();
} catch (error) { if (!cancelled) { report.failure = String(error?.stack ?? error); process.exitCode = 1; } save(); if (page && !cancelled) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); }
finally { clearTimeout(deadline); process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); await browser?.close().catch(() => {}); save(); }
