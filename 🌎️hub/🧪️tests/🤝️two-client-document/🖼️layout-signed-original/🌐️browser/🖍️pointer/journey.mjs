/** 🖍️ Witnesses signed Drawing pointer mailbox delivery on a document socket. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { documentSocket, persistedDocumentBatch, documentSocketIdentity } from "./socket.mjs";
import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeAppCommand } from "../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { stageSignedDocument } from "../session.mjs";
import { drawingSvgGeometry } from "./geometry.mjs";
import { awaitLayoutDownload } from "../download.mjs";
import { createBlueprintPage, publishedPageIds, selectBlueprintPage } from "../page.mjs";
import { gestureCornerWitness } from "./gesture.mjs";
import { createRequire } from "node:module";
import { acceptedAction } from "./mailbox.mjs";
import { safeSignedJourneyFailureV1, closeSignedJourneyBrowserV1 } from "../diagnostics.mjs";

import { launchBrowserV1 } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

/** 🖍️ Runs the signed pointer witness within the caller's owned disposable document scope. */
export async function runSignedLayoutPointerJourneyV1({ appOrigin, session, spaceId, documentId, disposableDocumentId, outDir, signal, storageState }) {
  if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  const app = new URL(appOrigin);
  assert.ok(app.origin === appOrigin && (app.protocol === "http:" || app.protocol === "https:") && !app.username && !app.password);
  assert.ok(typeof spaceId === "string" && spaceId.length > 0 && typeof documentId === "string" && documentId.length > 0 && documentId === disposableDocumentId, "the exact disposable document is required");
  assert.ok(typeof outDir === "string" && isAbsolute(outDir));
  const target = appOrigin;
  mkdirSync(outDir, { recursive: true });
const requests = [], replies = [], outbound = [], inbound = [], report = { complete: false, coverage: "pointer-mailbox-held-paint-post-release-document-batch-svg", steps: [] };
let faultCount = 0;
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
let browser, page, closing;
const close = () => { if (browser && !closing) { try { closing = Promise.resolve(browser.close()); } catch (error) { closing = Promise.reject(error); } void closing.catch(() => {}); } };
try {
  browser = await launchBrowserV1();
  signal?.addEventListener("abort", close, { once: true });
  if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true, ...(storageState ? { storageState } : {}) });
  page = await context.newPage();
  await page.exposeFunction("__semioDrawingWire", (direction, bytes) => {
    try {
      const value = direction === "request" ? decodeBackboneWorkerRequest(Uint8Array.from(bytes)) : decodeBackboneWorkerResponse(Uint8Array.from(bytes));
      if (value.kind === (direction === "request" ? "browser-actor-action" : "browser-actor-action-result")) (direction === "request" ? requests : replies).push(value);
    } catch {}
  });
  await page.addInitScript(() => {
    const post = Worker.prototype.postMessage, seen = new WeakSet();
    const capture = (direction, message) => { const wire = message?.wire; if (wire instanceof Uint8Array && wire.byteLength <= 262144) void globalThis.__semioDrawingWire(direction, Array.from(wire)).catch(() => {}); };
    Worker.prototype.postMessage = function(...args) {
      if (!seen.has(this)) { seen.add(this); this.addEventListener("message", event => capture("reply", event.data)); }
      capture("request", args[0]); return post.apply(this, args);
    };
  });
  page.on("websocket", socket => {
    socket.on("framesent", event => { if (typeof event.payload !== "string") try { outbound.push({ socket, frame: decodeClientFrame(new Uint8Array(event.payload)).frame }); } catch {} });
    socket.on("framereceived", event => { if (typeof event.payload !== "string") try { inbound.push({ socket, frame: decodeServerFrame(new Uint8Array(event.payload)).frame }); } catch {} });
  });
  page.on("pageerror", () => { faultCount++; });
  page.on("console", message => { if (message.type() === "error") faultCount++; });
  await stageSignedDocument(page, target, session, spaceId, documentId);
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const tab = page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible');
  assert.equal(await tab.count(), 1);
  const windowId = await tab.getAttribute("data-window-id");
  const canvas = page.locator('[data-surface-id=' + JSON.stringify("window:" + windowId) + '] canvas:not([aria-hidden="true"]):visible');
  assert.equal(await canvas.count(), 1, "one visible Blueprint canvas");
  let socket, socketIdentity;
  const socketDeadline = Date.now() + 45000;
  while (Date.now() < socketDeadline && !socketIdentity) {
    socket = documentSocket(outbound, inbound, documentId);
    if (socket) socketIdentity = documentSocketIdentity(socket, inbound, session.origin, spaceId, documentId);
    if (!socketIdentity) await page.waitForTimeout(100);
  }
  assert.ok(socketIdentity, "the same tab socket has the exact Hub route, document Welcome and Session actor");
  report.steps.push({ name: "document-socket", ...socketIdentity }); save();
  const scope = { spaceId, documentId };
  const action = async (label, actionId, field, value, activate) => {
    const start = requests.length;
    await activate();
    const deadline = Date.now() + 45000;
    while (Date.now() < deadline) {
      for (const request of requests.slice(start)) {
        if (request.payload?.kind !== "app-command") continue;
        let invocation, view;
        try { const command = decodeAppCommand(Uint8Array.from(request.payload.bytes)); if (!command.Command) continue; invocation = decodePackValue(Uint8Array.from(command.Command.command)); view = decodePackValue(Uint8Array.from(command.Command.view_state)); } catch { continue; }
        if (invocation?.address?.pluginId !== "layout" || invocation.address.actionId !== actionId || invocation.address.windowInstanceId !== windowId || view?.windowId !== windowId || (field && invocation.arguments?.[field] !== value)) continue;
        if (replies.some(reply => acceptedAction(request, reply, scope))) {
          report.steps.push({ name: label, windowId, verifiedSurfaceId: request.verifiedSurfaceId, activationGeneration: request.activationGeneration, instanceId: request.instanceId, appChannelVersion: request.appChannelVersion, clientInstanceId: request.clientInstanceId, actionSequence: request.actionSequence }); save(); return request;
        }
      }
      await page.waitForTimeout(100);
    }
    throw new Error(label + ": no matching signed actor guest-applied mailbox reply");
  };
  const button = page.getByRole("button", { name: "Page Rectangle", exact: true });
  await button.waitFor({ state: "visible", timeout: 45000 });
  assert.equal(await button.count(), 1);
  const tool = await action("rectangle-ready", "setActiveTool", "toolId", "shapeRect", () => button.click());
  assert.equal(socketIdentity.surface, tool.verifiedSurfaceId, "the socket surface matches the verified mailbox surface");
  const pan = await action("pan-ready", "setActiveUtility", "utilityId", "pan", () => page.keyboard.press("h"));
  const resumed = await action("pan-released", "setActiveUtility", "utilityId", null, () => page.keyboard.press("h"));
  for (const request of [pan, resumed]) for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "clientInstanceId"]) assert.equal(request[field], tool[field], "the same signed actor owns all activations: " + field);
  const artifact = page.locator("[data-slot=panel][data-panel-visible=true][data-active-tab-id=\"framework.panel.artifact\"]:visible");
  const artifactTab = page.locator("[data-tab-id=\"framework.panel.artifact\"]:visible");
  if (!await artifact.count()) await artifactTab.click();
  const readPages = () => publishedPageIds(artifact);
  const pageId = await createBlueprintPage(page, windowId, await readPages(), readPages);
  await artifactTab.click();
  await selectBlueprintPage(page, windowId, pageId);
  const inspector = page.locator("[data-slot=panel][data-panel-visible=true][data-active-tab-id=\"framework.panel.inspection\"]:visible");
  if (!await inspector.count()) await page.locator("[data-tab-id=\"framework.panel.inspection\"]:visible").click();
  const create = inspector.getByRole("button", { name: "Create Page Drawing", exact: true });
  await create.waitFor({ state: "visible", timeout: 45000 });
  assert.equal(await create.count(), 1);
  await create.click();
  const clear = inspector.getByRole("button", { name: "Clear Page Drawing", exact: true });
  await clear.waitFor({ state: "visible", timeout: 90000 });
  assert.equal(await clear.count(), 1, "the newly selected page contains a Drawing");
  report.steps.push({ name: "created-page-drawing", pageId }); save();
  const svg = async () => {
    const download = await awaitLayoutDownload(page, "exportSvg", async () => {
      await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      const input = page.locator("[role=dialog] [data-slot=command-input]:visible");
      await input.fill("Export SVG");
      const key = "command.app.layout.s.layout.layout@1/*#editor.exportSvg";
      await page.locator("[role=dialog] [data-command-item-id=" + JSON.stringify(key) + "]:visible").click();
    });
    assert.equal(await download.failure(), null);
    const stream = await download.createReadStream();
    const chunks = [];
    for await (const chunk of stream) chunks.push(chunk);
    return page.evaluate(drawingSvgGeometry, Buffer.concat(chunks).toString("utf8"));
  };
  const baselineGeometry = await svg();
  const restoredTool = await action("rectangle-after-export", "setActiveTool", "toolId", "shapeRect", () => button.click());
  for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "clientInstanceId"]) assert.equal(restoredTool[field], tool[field], "the same signed actor owns pointer readiness: " + field);
  const bounds = await canvas.boundingBox();
  assert.ok(bounds && bounds.width >= 160 && bounds.height >= 160);
  const start = [bounds.x + bounds.width * .43, bounds.y + bounds.height * .42];
  const end = [bounds.x + bounds.width * .57, bounds.y + bounds.height * .57];
  await page.mouse.move(...start);
  const sharp = createRequire(import.meta.url)("sharp");
  const decode = bytes => sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const initial = await decode(await canvas.screenshot());
  const corners = { width: bounds.width, height: bounds.height, start: [start[0]-bounds.x, start[1]-bounds.y], end: [end[0]-bounds.x, end[1]-bounds.y] };
  await action("pointer-down", "canvasPointerDown", null, null, () => page.mouse.down());
  await action("pointer-move", "canvasPointerMove", null, null, () => page.mouse.move(...end));
  const paintDeadline = Date.now() + 45000;
  let witness;
  while (Date.now() < paintDeadline) {
    witness = gestureCornerWitness(initial, await decode(await canvas.screenshot()), corners);
    if (witness.start >= 4 && witness.end >= 4) break;
    await page.waitForTimeout(200);
  }
  assert.ok(witness?.start >= 4 && witness.end >= 4, "held Drawing draft paints both pointer corners");
  report.steps.push({ name: "held-draft", pageId, witness }); save();
  const batchStart = outbound.length, ackStart = inbound.length;
  await action("pointer-up", "canvasPointerUp", null, null, () => page.mouse.up());
  const ackDeadline = Date.now() + 45000;
  let persisted;
  while (Date.now() < ackDeadline && !persisted) {
    persisted = persistedDocumentBatch(outbound.slice(batchStart), inbound.slice(ackStart), socket, documentId, socketIdentity.actor);
    if (!persisted) await page.waitForTimeout(100);
  }
  assert.ok(persisted, "a document batch sent after release was accepted and persisted on the witnessed socket");
  report.steps.push({ name: "post-release-persisted-batch", ...persisted }); save();
  const committedGeometry = await svg();
  const additions = committedGeometry.slice();
  for (const mark of baselineGeometry) {
    const index = additions.indexOf(mark);
    assert.notEqual(index, -1, "baseline SVG geometry remains present");
    additions.splice(index, 1);
  }
  assert.equal(additions.length, 1, "one release adds one exported shape");
  report.steps.push({ name: "svg-one-addition", pageId, before: baselineGeometry.length, after: committedGeometry.length }); save();
  for (const step of report.steps.filter(step => step.name.startsWith("pointer-"))) {
    for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "clientInstanceId"]) assert.equal(step[field], tool[field], "the same signed actor owns the pointer: " + field);
    step.pageId = pageId;
  }
  assert.equal(faultCount, 0, "signed browser reported page errors");
  report.complete = true; save();
} catch (error) {
  const failure = safeSignedJourneyFailureV1(error, signal?.aborted === true);
  report.failure = failure.message;
  save();
  throw failure;
} finally { signal?.removeEventListener("abort", close); close(); await closeSignedJourneyBrowserV1(closing); }
  if (signal?.aborted) throw safeSignedJourneyFailureV1(signal.reason, true);
  return report;
}
