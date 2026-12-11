/** 🖍️ Proves signed Drawing tool and Pan activation through the actor mailbox. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { signedSessionFromEnvironment, signedSpacePath, stageSignedDocument } from "./browser-signed-stage.mjs";
import { acceptedAction } from "./signed-drawing-mailbox.mjs";

const ticket = dirname(fileURLToPath(import.meta.url)), root = resolve(ticket, "../../../../../../..");
const target = process.env.SEMIO_PROBE_URL, spaceId = process.env.SEMIO_SIGNED_SPACE_ID, documentId = process.env.SEMIO_SIGNED_DOCUMENT_ID;
assert.ok(target && spaceId && documentId && process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF && process.env.SEMIO_JOURNEY_EXPECTED_MODULE_PROOF_SHA256, "the owned exact-publication signed gate is required");
assert.equal(new URL(target).pathname, signedSpacePath(spaceId));
const session = signedSessionFromEnvironment(process.env);
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "signed-drawing", ["report.json", "failure.png"]);
mkdirSync(outDir, { recursive: true });
const requests = [], replies = [], faults = [], report = { complete: false, steps: [] };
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
        if (invocation?.address?.pluginId !== "layout" || invocation.address.actionId !== actionId || invocation.address.windowInstanceId !== windowId || view?.windowId !== windowId || invocation.arguments?.[field] !== value) continue;
        if (replies.some(reply => acceptedAction(request, reply, scope))) {
          report.steps.push({ name: label, windowId, verifiedSurfaceId: request.verifiedSurfaceId, activationGeneration: request.activationGeneration, instanceId: request.instanceId, actionSequence: request.actionSequence }); save(); return request;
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
  assert.deepEqual(faults, []);
  report.complete = true; save();
} catch (error) {
  report.failure = error instanceof Error ? error.message : String(error); save();
  if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
  process.exitCode = 1;
} finally { await browser?.close().catch(() => {}); }
