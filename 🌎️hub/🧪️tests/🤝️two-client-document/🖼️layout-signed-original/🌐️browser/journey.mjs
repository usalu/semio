/** 🖼️ Exercises an exact signed Layout actor through picked original, paint, SVG and Package. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { launchBrowserV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { awaitLayoutDownload } from "./download.mjs";
import { pickedOriginalCanvasPaint, validateMedia, validateOriginalRaster } from "./media.mjs";
import { waitForProjection } from "./projection.mjs";
import { validatePickedImagePackage } from "./package.mjs";
import { createBlueprintPage, publishedPageIds, selectBlueprintPage } from "./page.mjs";
import { exactOriginalPages, socketFrames, packageOriginalRead } from "./socket.mjs";
import { stageSignedDocument } from "./session.mjs";
import { safeSignedJourneyFailureV1, closeSignedJourneyBrowserV1 } from "./diagnostics.mjs";

/** 🎭️ Runs the signed file-picker, paint, SVG and Package journey in one owned browser. */
export async function runSignedLayoutOriginalJourneyV1({ appOrigin, session, spaceId, documentId, outDir, fixture, storageState, signal }) {
  const origin = new URL(appOrigin);
  assert.equal(origin.origin, appOrigin, "the canonical Layout browser origin is required");
  assert.ok(spaceId && documentId, "signed space and document identity are required");
  if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  assert.ok(typeof outDir === "string" && outDir.length > 0, "caller-owned output directory is required");
  mkdirSync(outDir, { recursive: true });
  assert.ok(fixture && typeof fixture.base64 === "string", "authored image fixture is required");
  const original = Buffer.from(fixture.base64, "base64");
  const workerRequests = [], workerReplies = [], outbound = [], inbound = [];
  let faultCount = 0, wireSequence = 0;
  const report = { complete: false, steps: [] };
  const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  const record = (name, detail) => { report.steps.push({ name, detail }); save(); };
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible", timeout: 30000 }); assert.equal(await locator.count(), 1, label); assert.ok(await locator.isEnabled(), label); return locator; };
  const hex = data => Buffer.from(data).toString("hex");
  let browser, page, closing, primaryFailure = false, stage = "startup";
  const closeBrowser = () => {
    if (browser && !closing) {
      try { closing = Promise.resolve(browser.close()); } catch (error) { closing = Promise.reject(error); }
      void closing.catch(() => {});
    }
  };
  try {
    browser = await launchBrowserV1({ downloadsPath: join(outDir, "downloads") });
    signal?.addEventListener("abort", closeBrowser, { once: true });
    if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
    const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true, ...(storageState ? { storageState } : {}) });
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
      socket.on("framesent", event => { if (typeof event.payload === "string") return; try { const value = decodeClientFrame(new Uint8Array(event.payload)); if (typeof value.frame !== "string") outbound.push({ socket, sequence: wireSequence++, frame: value.frame }); } catch {} });
      socket.on("framereceived", event => { if (typeof event.payload === "string") return; try { const value = decodeServerFrame(new Uint8Array(event.payload)); if (typeof value.frame !== "string") inbound.push({ socket, sequence: wireSequence++, frame: value.frame }); } catch {} });
    });
    page.on("pageerror", () => { faultCount++; });
    page.on("console", message => { if (message.type() === "error") faultCount++; });
    await stageSignedDocument(page, appOrigin, session, spaceId, documentId);
    await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
    assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
    const blueprint = async () => {
      const ownerTab = await one(page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible'), "signed Blueprint owner");
      const windowId = await ownerTab.getAttribute("data-window-id");
      const canvas = await one(page.locator('[data-surface-id=' + JSON.stringify("window:" + windowId) + '] canvas:not([aria-hidden="true"]):visible'), "signed Blueprint canvas");
      return { windowId, canvas };
    };
    const { windowId, canvas } = await blueprint();
    const panel = async () => { const tab = page.locator('[data-tab-id="framework.panel.artifact"]:visible'); const area = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible'); if (!await area.count()) await (await one(tab, "Artifact tab")).click(); return one(area, "Artifact panel"); };
    const frames = async () => (await panel()).locator('[role="treeitem"][id]').evaluateAll(rows => rows.map(row => row.id.split("/").at(-1)).filter(id => id.startsWith("frame-")));
    const readPages = async () => publishedPageIds(await panel());
    const existing = await waitForProjection("initial Blueprint page", readPages, value => value.length > 0, { pause: ms => page.waitForTimeout(ms), timeout: 30000, interval: 200 });
    const issuePage = existing[0];
    const otherPage = await createBlueprintPage(page, windowId, existing, readPages);
    await selectBlueprintPage(page, windowId, issuePage);
    const before = await frames();
    const beforePixels = await canvas.screenshot();
    writeFileSync(join(outDir, "baseline.png"), beforePixels);
    const command = async (action, label) => {
      await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      await (await one(page.locator('[role="dialog"] [data-slot="command-input"]:visible'), "command search")).fill(label);
      const id = "command.app.layout.s.layout.layout@1/*#editor." + action;
      await (await one(page.locator('[role="dialog"] [data-command-item-id=' + JSON.stringify(id) + ']:visible'), label)).click();
      const execute = page.locator('[id=' + JSON.stringify("command-app.layout.s.layout.layout@1/*#editor." + action + "-execute") + ']:visible');
      if (await execute.count()) await (await one(execute, label + " execute")).press("Enter");
    };
    stage = "picker";
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), command("pickImage", "Import Image")]);
    assert.equal(chooser.isMultiple(), false);
    await selectBlueprintPage(page, windowId, otherPage);
    const otherPageBefore = await canvas.screenshot();
    writeFileSync(join(outDir, "other-before.png"), otherPageBefore);
    await chooser.setFiles({ name: fixture.name, mimeType: fixture.mime, buffer: original });
    const placed = await waitForProjection("one picked frame", async () => (await frames()).filter(id => !before.includes(id)), value => value.length === 1, { pause: ms => page.waitForTimeout(ms), timeout: 120000, interval: 400 });
    const frameId = placed[0];
    const otherPageAfter = await canvas.screenshot();
    writeFileSync(join(outDir, "other-after.png"), otherPageAfter);
    const wrongPagePaint = await pickedOriginalCanvasPaint(otherPageBefore, otherPageAfter, original);
    assert.equal(wrongPagePaint.painted, false, "the page selected while the chooser was open has no picked image");
    await selectBlueprintPage(page, windowId, issuePage);
    const { png, paint } = await waitForProjection("picked source colors", async () => {
      const png = await canvas.screenshot();
      return { png, paint: await pickedOriginalCanvasPaint(beforePixels, png, original) };
    }, value => value.paint.painted, { pause: ms => page.waitForTimeout(ms), timeout: 120000, interval: 500 });
    writeFileSync(join(outDir, "canvas.png"), png);
    writeFileSync(join(outDir, "issuing.png"), png);
    record("signed-original-painted", { frameId, issuePage, otherPage, paint, windowId });
    stage = "svg";
    const svgDownload = await awaitLayoutDownload(page, "exportSvg", () => command("exportSvg", "Export Svg"));
    assert.equal(await svgDownload.failure(), null); assert.ok(svgDownload.suggestedFilename().endsWith(".svg"));
    const svgPath = join(outDir, "original.svg"); await svgDownload.saveAs(svgPath);
    const svgBytes = readFileSync(svgPath);
    const svg = await validateMedia("svg", svgBytes, 1, { original: { bytes: original, mime: fixture.mime } });
    record("signed-original-svg", { frameId, ...svg, sha256: createHash("sha256").update(svgBytes).digest("hex") });
    for (const [format, action, label] of [["png", "exportPng", "Export Png"], ["pdf", "exportPdf", "Export Pdf"]]) {
      stage = format;
      const exported = await awaitLayoutDownload(page, action, () => command(action, label));
      assert.equal(await exported.failure(), null); assert.ok(exported.suggestedFilename().endsWith("." + format));
      const exportedPath = join(outDir, "original." + format); await exported.saveAs(exportedPath);
      const bytes = readFileSync(exportedPath);
      const verified = await validateOriginalRaster(format, bytes, svgBytes, { bytes: original, mime: fixture.mime }, existing.length + 1);
      record("signed-original-" + format, { frameId, ...verified, sha256: createHash("sha256").update(bytes).digest("hex") });
    }
    stage = "package";
    const packageWireStart = { outbound: outbound.length, inbound: inbound.length };
    const download = await awaitLayoutDownload(page, "exportPackage", () => command("exportPackage", "Export Package"));
    assert.equal(await download.failure(), null); assert.ok(download.suggestedFilename().endsWith(".zip"));
    const path = join(outDir, "package.zip"); await download.saveAs(path);
    const verified = validatePickedImagePackage(readFileSync(path), { frameId, pageId: issuePage, pixels: original, width: fixture.width, height: fixture.height, address: fixture.address });
    await page.waitForTimeout(1000);
    stage = "package-custody";
    const opens = workerRequests.filter(value => value.kind === "signed-original-media-open" && value.spaceId === spaceId && value.documentId === documentId);
    assert.equal(opens.length, 1, "one signed document actor accepted the original loan");
    const open = opens[0]; assert.equal(open.issued.loan.instanceId, 0); assert.equal(open.issued.loan.documentId, documentId);
    const crossings = workerRequests.filter(value => value.kind === "signed-original-media-cross" && value.clientInstanceId === open.clientInstanceId && JSON.stringify(value.issued) === JSON.stringify(open.issued));
    assert.equal(crossings[0]?.frame.kind, "begin", "the signed loan began before crossing any bytes");
    assert.equal(crossings.at(-1)?.frame.kind, "complete", "the signed loan completed after crossing its bytes");
    const workerPageBytes = 4_096;
    const workerPages = crossings.slice(1, -1).map(({ frame }, pageIndex) => {
      assert.equal(frame.kind, "page");
      assert.equal(frame.index, pageIndex, "the signed loan crosses pages in index order");
      const offset = pageIndex * workerPageBytes;
      assert.equal(frame.bytes.length, Math.min(workerPageBytes, original.length - offset), "worker page has its exact issued extent");
      return { request_id: open.requestId, offset, bytes: frame.bytes };
    });
    exactOriginalPages(workerPages, open.requestId, original, { maximumPageBytes: workerPageBytes });
    for (const crossing of crossings) assert.ok(workerReplies.some(reply => reply.requestId === crossing.requestId && reply.status === "accepted" && reply.spaceId === spaceId && reply.documentId === documentId && reply.clientInstanceId === open.clientInstanceId), "each signed crossing received its exact acknowledgement");
    const uploads = outbound.flatMap(({socket, frame}) => frame.OriginalUploadOpen && frame.OriginalUploadOpen.frontier.document_id === documentId && frame.OriginalUploadOpen.length === original.length ? [{socket, value: frame.OriginalUploadOpen}] : []);
    const committed = uploads.find(({socket, value}) => socketFrames(inbound, socket, "OriginalUploadCommitted").some(reply => reply.request_id === value.request_id && hex(reply.hash) === fixture.address.slice(7)));
    assert.ok(committed, "Hub persisted the picked original under the exact document frontier");
    const { ranges: uploadPages } = exactOriginalPages(socketFrames(outbound, committed.socket, "OriginalUploadPage"), committed.value.request_id, original);
    const read = await waitForProjection("verified original and terminal close", () => packageOriginalRead(outbound, inbound, packageWireStart, { linkId: verified.linkId, documentId, original, address: fixture.address }), Boolean, { pause: ms => page.waitForTimeout(ms), timeout: 30000, interval: 100 });
    assert.equal(faultCount, 0, "signed browser reported page errors");
    record("signed-original-package", { ...verified, sha256: createHash("sha256").update(original).digest("hex"), sourceAddress: fixture.address, loanRequestId: String(open.requestId), uploadRequestId: String(committed.value.request_id), readRequestId: String(read.requestId), crossings: crossings.length, uploadPages: uploadPages.length, readPages: read.pages, readPasses: read.passes, readClosed: true });
    if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
    stage = "reopen";
    await context.close();
    const reopenedContext = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
    page = await reopenedContext.newPage();
    page.on("pageerror", () => { faultCount++; });
    await stageSignedDocument(page, appOrigin, session, spaceId, documentId);
    await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 180000 });
    const reopened = await blueprint();
    await waitForProjection("both persisted page identities", readPages, ids => ids.includes(issuePage) && ids.includes(otherPage), { pause: ms => page.waitForTimeout(ms), timeout: 90000, interval: 300 });
    await selectBlueprintPage(page, reopened.windowId, issuePage);
    await waitForProjection("persisted picked frame identity", frames, ids => ids.includes(frameId), { pause: ms => page.waitForTimeout(ms), timeout: 90000, interval: 300 });
    const reopenedPaint = await waitForProjection("persisted picked source colors", async () => {
      const png = await reopened.canvas.screenshot();
      return { png, paint: await pickedOriginalCanvasPaint(beforePixels, png, original) };
    }, value => value.paint.painted, { pause: ms => page.waitForTimeout(ms), timeout: 120000, interval: 500 });
    assert.equal(faultCount, 0, "reopened signed browser reported page errors");
    assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
    writeFileSync(join(outDir, "canvas.png"), reopenedPaint.png);
    record("signed-original-reopened", { frameId, issuePage, otherPage, paint: reopenedPaint.paint, sha256: createHash("sha256").update(reopenedPaint.png).digest("hex") });
    if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  } catch (error) {
    primaryFailure = true;
    const failure = safeSignedJourneyFailureV1(error, signal?.aborted === true, stage);
    report.failure = failure.message;
    try { save(); } catch {}
    throw failure;
  } finally {
    signal?.removeEventListener("abort", closeBrowser);
    closeBrowser();
    await closeSignedJourneyBrowserV1(closing, primaryFailure);
  }
  if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  report.canvasSamples = 1;
  report.complete = true;
  save();
  return report;
}

