/** 🖼️ Verifies the named linked-asset example through the React UI and actual SVG download. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { linkedProxyColors } from "./browser-physical-interactions.mjs";
import { validateCanvasCapture } from "./media-oracles.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const contract = JSON.parse(readFileSync(join(ticket, "browser-journey.json"), "utf8"));
const linked = contract.physicalInteractions.linkedAsset;
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-linked", ["report.json", "failure.png", "linked.svg", "downloads", join("downloads", "a".repeat(36))]);
mkdirSync(outDir, { recursive: true });
const target = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
target.searchParams.set("plugin", "layout"); target.searchParams.set("example", linked.exampleId);
const report = { url: target.href, complete: false };
let browser, page;
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
let cancelled;
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; report.complete = false; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const deadline = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130), terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const id = value => `[id=${JSON.stringify(value)}]`;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
  const [{ chromium }, { JSDOM }] = await Promise.all([import("playwright"), import("jsdom")]);
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
  page = await (await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true })).newPage();
  const faults = []; page.on("pageerror", error => faults.push(String(error))); page.on("console", message => { if (message.type() === "error" && !message.text().includes("contributions push refused empty pack")) faults.push(message.text()); });
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible", timeout: 30000 }); assert.equal(await locator.count(), 1, label); assert.ok(await locator.isEnabled(), label); return locator; };
  await page.goto(report.url, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const ownerTab = page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible');
  const owner = await (await one(ownerTab, "active Blueprint owner")).getAttribute("data-window-id");
  const canvas = page.locator(`[data-surface-id=${JSON.stringify(`window:${owner}`)}] canvas:not([aria-hidden="true"]):visible`);
  const paint = await validateCanvasCapture(await (await one(canvas, "Blueprint canvas")).screenshot());
  const artifact = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  if (!await artifact.count()) await (await one(page.locator('[data-tab-id="framework.panel.artifact"]:visible'), "Artifact tab")).click();
  await one(artifact.locator(`${id(linked.pageRowKey)}:visible`), "linked page");
  await one(artifact.locator(`${id(linked.originalFrameId)}:visible`), "linked frame");
  await artifact.locator(`${id(linked.pageRowKey)}:visible`).click();
  await (await one(page.locator('[data-tab-id="framework.panel.artifact"]:visible'), "Artifact tab")).click();
  const pending = page.waitForEvent("download", { timeout: 120000 });
  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  const input = page.locator('[role="dialog"] [data-slot="command-input"]:visible'); await (await one(input, "command search")).fill("Export Svg");
  const command = page.locator('[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.exportSvg"]:visible');
  await (await one(command, "SVG command")).click();
  const result = await pending; assert.equal(await result.failure(), null); assert.ok(result.suggestedFilename().endsWith(".svg")); await result.saveAs(join(outDir, "linked.svg"));
  const dom = new JSDOM(readFileSync(join(outDir, "linked.svg"), "utf8"), { contentType: "image/svg+xml" });
  let refs; try { refs = [...dom.window.document.querySelectorAll("image")].map(node => node.getAttribute("href")); } finally { dom.window.close(); }
  assert.equal(refs.length, 1); assert.ok(refs[0]?.startsWith("data:image/png;base64,"));
  const colors = await linkedProxyColors(Buffer.from(refs[0].split(",")[1], "base64"));
  assert.deepEqual(faults, []); report.complete = true; report.owner = owner; report.frame = linked.originalFrameId; report.rasterCount = refs.length; report.colors = colors; report.paint = paint; save();
} catch (error) { if (!cancelled) { report.failure = String(error?.stack ?? error); process.exitCode = 1; } save(); if (page && !cancelled) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); }
finally { clearTimeout(deadline); process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); await browser?.close().catch(() => {}); save(); }
