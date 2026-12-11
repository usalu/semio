/** 🖼️ Exercises an exact signed Layout actor through picked original, paint and Package. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { awaitLayoutDownload } from "./layout-download-wait.mjs";
import { pickedOriginalCanvasPaint } from "./media-oracles.mjs";
import { waitForProjection } from "./browser-projection.mjs";
import { validatePickedImagePackage } from "./layout-package-oracle.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const target = process.env.SEMIO_PROBE_URL, storageState = process.env.SEMIO_PROBE_STORAGE_STATE;
const documentId = process.env.SEMIO_SIGNED_DOCUMENT_ID, spaceId = process.env.SEMIO_SIGNED_SPACE_ID;
assert.ok(target && storageState && documentId && spaceId, "signed document URL, storage state, space and document identity are required");
assert.ok(process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF && process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF_SHA256, "the owned exact-publication gate must launch this journey");
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "signed-original", ["report.json", "failure.png", "package.zip", "downloads", join("downloads", "a".repeat(36))]);
mkdirSync(outDir, { recursive: true });
const fixture = JSON.parse(readFileSync(join(ticket, "layout-picked-browser-fixture.json"), "utf8"));
const original = Buffer.from(fixture.base64, "base64");
const workerRequests = [], workerReplies = [], outbound = [], inbound = [], faults = [];
const report = { complete: false, steps: [] };
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
const record = (name, detail) => { report.steps.push({ name, detail }); save(); };
const one = async (locator, label) => { await locator.first().waitFor({ state: "visible", timeout: 30000 }); assert.equal(await locator.count(), 1, label); assert.ok(await locator.isEnabled(), label); return locator; };
const hex = data => Buffer.from(data).toString("hex");
let browser, page;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true, storageState });
  page = await context.newPage();
  await page.exposeFunction("__semioSignedOriginalWire", (direction, data) => {
    try {
      const value = direction === "request" ? decodeBackboneWorkerRequest(Uint8Array.from(data)) : decodeBackboneWorkerResponse(Uint8Array.from(data));
      if (value.kind?.startsWith("signed-original-media-")) (direction === "request" ? workerRequests : workerReplies).push(value);
    } catch {}
  });
  await page.addInitScript(() => {
    const originalPost = Worker.prototype.postMessage, seen = new WeakSet();
    const capture = (direction, message) => { const data = message?.wire; if (data instanceof Uint8Array && data.byteLength <= 262144) void globalThis.__semioSignedOriginalWire(direction, Array.from(data)).catch(() => {}); };
    Worker.prototype.postMessage = function(...args) {
      if (!seen.has(this)) { seen.add(this); this.addEventListener("message", event => capture("reply", event.data)); }
      capture("request", args[0]); return originalPost.apply(this, args);
    };
  });
  page.on("websocket", socket => {
    socket.on("framesent", event => { if (typeof event.payload === "string") return; try { const value = decodeClientFrame(new Uint8Array(event.payload)); if (typeof value.frame !== "string") outbound.push(value.frame); } catch {} });
    socket.on("framereceived", event => { if (typeof event.payload === "string") return; try { const value = decodeServerFrame(new Uint8Array(event.payload)); if (typeof value.frame !== "string") inbound.push(value.frame); } catch {} });
  });
  page.on("pageerror", error => faults.push(String(error)));
  page.on("console", message => { if (message.type() === "error") faults.push(message.text()); });
  await page.goto(target, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const ownerTab = await one(page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible'), "signed Blueprint owner");
  const windowId = await ownerTab.getAttribute("data-window-id");
  const canvas = await one(page.locator('[data-surface-id=' + JSON.stringify("window:" + windowId) + '] canvas:not([aria-hidden="true"]):visible'), "signed Blueprint canvas");
  const panel = async () => { const tab = page.locator('[data-tab-id="framework.panel.artifact"]:visible'); const area = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible'); if (!await area.count()) await (await one(tab, "Artifact tab")).click(); return one(area, "Artifact panel"); };
  const frames = async () => (await panel()).locator('[role="treeitem"][id]').evaluateAll(rows => rows.map(row => row.id.split("/").at(-1)).filter(id => id.startsWith("frame-")));
  const before = await frames(); const beforePixels = await canvas.screenshot();
  const command = async (action, label) => {
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    await (await one(page.locator('[role="dialog"] [data-slot="command-input"]:visible'), "command search")).fill(label);
    const id = "command.app.layout.s.layout.layout@1/*#editor." + action;
    await (await one(page.locator('[role="dialog"] [data-command-item-id=' + JSON.stringify(id) + ']:visible'), label)).click();
    const execute = page.locator('[id=' + JSON.stringify("command-app.layout.s.layout.layout@1/*#editor." + action + "-execute") + ']:visible');
    if (await execute.count()) await (await one(execute, label + " execute")).press("Enter");
  };
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), command("pickImage", "Import Image")]);
  assert.equal(chooser.isMultiple(), false);
  await chooser.setFiles({ name: fixture.name, mimeType: fixture.mime, buffer: original });
  const placed = await waitForProjection("one picked frame", async () => (await frames()).filter(id => !before.includes(id)), value => value.length === 1, { pause: ms => page.waitForTimeout(ms), timeout: 120000, interval: 400 });
  const frameId = placed[0];
  const paint = await waitForProjection("picked source colors", async () => pickedOriginalCanvasPaint(beforePixels, await canvas.screenshot(), original), value => value.painted, { pause: ms => page.waitForTimeout(ms), timeout: 120000, interval: 500 });
  record("signed-original-painted", { frameId, paint });
  const download = await awaitLayoutDownload(page, "exportPackage", () => command("exportPackage", "Export Package"));
  assert.equal(await download.failure(), null); assert.ok(download.suggestedFilename().endsWith(".zip"));
  const path = join(outDir, "package.zip"); await download.saveAs(path);
  const verified = validatePickedImagePackage(readFileSync(path), { frameId, pixels: original, width: fixture.width, height: fixture.height, address: fixture.address });
  await page.waitForTimeout(1000);
  const opens = workerRequests.filter(value => value.kind === "signed-original-media-open" && value.spaceId === spaceId && value.documentId === documentId);
  assert.equal(opens.length, 1, "one signed document actor accepted the original loan");
  const open = opens[0]; assert.equal(open.issued.loan.instanceId, 0); assert.equal(open.issued.loan.documentId, documentId);
  const crossings = workerRequests.filter(value => value.kind === "signed-original-media-cross" && value.clientInstanceId === open.clientInstanceId && JSON.stringify(value.issued) === JSON.stringify(open.issued));
  assert.deepEqual(crossings.map(value => value.frame.kind), ["begin", "page", "complete"], "the same signed loan sent the fixture in order");
  for (const crossing of crossings) assert.ok(workerReplies.some(reply => reply.requestId === crossing.requestId && reply.status === "accepted" && reply.spaceId === spaceId && reply.documentId === documentId && reply.clientInstanceId === open.clientInstanceId), "each signed crossing received its exact acknowledgement");
  const uploads = outbound.map(frame => frame.OriginalUploadOpen).filter(value => value && value.frontier.document_id === documentId && value.length === original.length);
  const committed = uploads.find(value => inbound.some(frame => frame.OriginalUploadCommitted?.request_id === value.request_id && hex(frame.OriginalUploadCommitted.hash) === fixture.address.slice(7)));
  assert.ok(committed, "Hub persisted the picked original under the exact document frontier");
  const uploadPages = outbound.map(frame => frame.OriginalUploadPage).filter(value => value?.request_id === committed.request_id).sort((a,b) => a.offset-b.offset);
  assert.deepEqual(Buffer.concat(uploadPages.map(value => Buffer.from(value.bytes))), original, "Hub received the exact picked bytes");
  const reads = outbound.map(frame => frame.OriginalOpen).filter(value => value && value.link_id === verified.linkId && value.frontier.document_id === documentId);
  const read = reads.find(value => inbound.some(frame => frame.OriginalOpened?.request_id === value.request_id && hex(frame.OriginalOpened.hash) === fixture.address.slice(7)));
  assert.ok(read, "Package opened the exact trusted link through Hub");
  assert.ok(outbound.some(frame => frame.OriginalRead?.request_id === read.request_id), "Package requested a source page");
  assert.ok(inbound.some(frame => frame.OriginalPage?.request_id === read.request_id && frame.OriginalPage.offset === 0 && Buffer.from(frame.OriginalPage.bytes).equals(original)), "Hub returned the exact original bytes");
  assert.deepEqual(faults, []);
  record("signed-original-package", { ...verified, sha256: createHash("sha256").update(original).digest("hex"), crossings: crossings.length, uploadPages: uploadPages.length });
  report.complete = true; save();
} catch (error) {
  report.failure = error instanceof Error ? error.message : String(error); save();
  if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
  process.exitCode = 1;
} finally { await browser?.close().catch(() => {}); }
