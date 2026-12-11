/** 🖍️ Witnesses signed Drawing pointer mailbox delivery on a document socket. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { documentSocket, persistedDocumentBatch } from "./signed-drawing-socket.mjs";
import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { signedSessionFromEnvironment, signedSpacePath, stageSignedDocument } from "./browser-signed-stage.mjs";
import { requireDisposableDocument } from "./signed-drawing-disposable.mjs";
import { gestureCornerWitness } from "./browser-drawing-gesture.mjs";
import { createRequire } from "node:module";
import { acceptedAction } from "./signed-drawing-mailbox.mjs";

const ticket = dirname(fileURLToPath(import.meta.url)), root = resolve(ticket, "../../../../../../..");
const target = process.env.SEMIO_PROBE_URL, spaceId = process.env.SEMIO_SIGNED_SPACE_ID, documentId = process.env.SEMIO_SIGNED_DOCUMENT_ID;
requireDisposableDocument(process.env);
assert.equal(process.env.SEMIO_SIGNED_POINTER_ACCEPTANCE, "1", "signed pointer acceptance requires explicit opt-in");
assert.ok(target && spaceId && documentId && process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF && process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF_SHA256, "the owned exact-publication signed gate is required");
assert.equal(new URL(target).pathname, signedSpacePath(spaceId));
const session = signedSessionFromEnvironment(process.env);
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "signed-drawing-pointer", ["report.json", "failure.png"]);
mkdirSync(outDir, { recursive: true });
const requests = [], replies = [], faults = [], outbound = [], inbound = [], report = { complete: false, coverage: "pointer-mailbox-held-paint-post-release-document-batch", steps: [] };
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
let browser, page;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true });
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US", ...(process.env.SEMIO_PROBE_STORAGE_STATE ? { storageState: process.env.SEMIO_PROBE_STORAGE_STATE } : {}) });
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
  page.on("pageerror", error => faults.push(String(error)));
  page.on("console", message => { if (message.type() === "error") faults.push(message.text()); });
  await stageSignedDocument(page, target, session, spaceId, documentId);
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" && [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-active="true"][data-window-id]')].some(e => /blueprint/i.test(e.dataset.windowId)), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const tab = page.locator('[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]:visible');
  assert.equal(await tab.count(), 1);
  const windowId = await tab.getAttribute("data-window-id");
  const canvas = page.locator('[data-surface-id=' + JSON.stringify("window:" + windowId) + '] canvas:not([aria-hidden="true"]):visible');
  assert.equal(await canvas.count(), 1, "one visible Blueprint canvas");
  const socket = documentSocket(outbound, inbound, documentId);
  assert.ok(socket, "the same tab socket received a Welcome for the exact document");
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
  const pan = await action("pan-ready", "setActiveUtility", "utilityId", "pan", () => page.keyboard.press("h"));
  const resumed = await action("pan-released", "setActiveUtility", "utilityId", null, () => page.keyboard.press("h"));
  for (const request of [pan, resumed]) for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "clientInstanceId"]) assert.equal(request[field], tool[field], "the same signed actor owns all activations: " + field);
  const option = page.locator("[id=" + JSON.stringify(windowId + "/page") + "][role=combobox]:visible");
  const unfold = page.locator("[id=" + JSON.stringify("framework.window." + windowId.split(/[-_ .]+/).filter(Boolean).map((part, i) => i ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("") + ".measures.unfold") + "]:visible");
  if (!await option.count()) await unfold.click();
  const pageId = await option.getAttribute("data-published-value");
  assert.ok(pageId, "the Blueprint publishes its active page");
  const inspector = page.locator("[data-slot=panel][data-panel-visible=true][data-active-tab-id=\"framework.panel.inspection\"]:visible");
  if (!await inspector.count()) await page.locator("[data-tab-id=\"framework.panel.inspection\"]:visible").click();
  const clear = inspector.getByRole("button", { name: "Clear Page Drawing", exact: true });
  await clear.waitFor({ state: "visible", timeout: 45000 });
  assert.equal(await clear.count(), 1, "the actual selected page contains a Drawing");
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
  const batchStart = outbound.length;
  await action("pointer-up", "canvasPointerUp", null, null, () => page.mouse.up());
  const ackDeadline = Date.now() + 45000;
  let persisted;
  while (Date.now() < ackDeadline && !persisted) {
    persisted = persistedDocumentBatch(outbound.slice(batchStart), inbound, socket, documentId);
    if (!persisted) await page.waitForTimeout(100);
  }
  assert.ok(persisted, "a document batch sent after release was accepted and persisted on the witnessed socket");
  report.steps.push({ name: "post-release-persisted-batch", ...persisted }); save();
  for (const step of report.steps.filter(step => step.name.startsWith("pointer-"))) {
    for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "clientInstanceId"]) assert.equal(step[field], tool[field], "the same signed actor owns the pointer: " + field);
    step.pageId = pageId;
  }
  assert.deepEqual(faults, []);
  report.complete = true; save();
} catch (error) {
  report.failure = error instanceof Error ? error.message : String(error); save();
  if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
  process.exitCode = 1;
} finally { await browser?.close().catch(() => {}); }
