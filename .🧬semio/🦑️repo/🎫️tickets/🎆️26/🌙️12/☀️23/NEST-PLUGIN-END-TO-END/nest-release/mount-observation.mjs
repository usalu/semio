import { inspectImmediatePartShrink, ImmediatePartShrinkInconclusive } from "./immediate-part-shrink.mjs";
import { inspectHover3d, Hover3dInconclusive } from "./hover-3d-observation.mjs";
import { inspectStationaryHover3d } from "./stationary-hover-3d.mjs";
import { inspectPlanarCanvas, PlanarCanvasInconclusive } from "./planar-canvas-observation.mjs";
import { inspectLinkedMesh } from "./linked-mesh-observation.mjs";
import { inspectColdRestore } from "./cold-restore-observation.mjs";
import { inspectLiveStockCount, LiveStockCountInconclusive } from "./live-stock-count.mjs";
import { inspectSpatialCanvas, SpatialCanvasInconclusive } from "./spatial-canvas-observation.mjs";
import { inspectFillTool } from "./fill-tool-observation.mjs";
import { inspectGerman } from "./german-observation.mjs";
import { startInteractionTiming, stopInteractionTiming } from "./interaction-timing.mjs";
import { inspectSubsetSum, SubsetSumInconclusive } from "./subset-sum-observation.mjs";
import { inspectCurvePointer, CurvePointerInconclusive } from "./curve-pointer-observation.mjs";
import { inspectLive2d, Live2dInconclusive } from "./live-2d-observation.mjs";
import { inspectLivePin, LivePinInconclusive } from "./live-pin-observation.mjs";
import { inspectResidentStock, ResidentStockInconclusive } from "./resident-stock-observation.mjs";
import { inspectResidentEdits } from "./resident-edits-observation.mjs";
import { inspectCurve, inspectCurveReady } from "./curve-observation.mjs";
import { inspectCurveStructure, CurveStructureInconclusive } from "./curve-structure-observation.mjs";
import { inspectTarget2d, Target2dInconclusive } from "./target-2d-live.mjs";
import { inspectLiveContourTarget, ContourTargetInconclusive } from "./live-contour-target.mjs";
import { inspectTarget3d, Target3dInconclusive } from "./target-3d-live.mjs";
import { inspectSpatialWaiting, SpatialWaitingInconclusive } from "./spatial-waiting-live.mjs";
import { inspectCurveFillLive, CurveFillLiveInconclusive } from "./curve-fill-live-observation.mjs";
import { inspectCurveLivePin, CurveLivePinInconclusive } from "./curve-live-pin-observation.mjs";
import { inspectStationaryCurveHover } from "./curve-stationary-hover.mjs";
import assert from "node:assert/strict";
import { mkdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { isAbsolute, join, relative, resolve } from "node:path";

async function observeControls(page) {
  return page.locator("canvas:visible, input:visible, select:visible, button:visible, tr:visible, [role='menuitem']:visible, [role='row']:visible, [data-slot='tree-item-row']:visible, [data-ui-node-key^='nest-nest2d-inspector.']:visible, [data-ui-node-key^='nest-nest3d-inspector.']:visible, [data-ui-node-key$='.status']:visible, [data-ui-node-key$='.progress']:visible, [data-slot='mode-dock-tab']:visible")
    .evaluateAll(nodes => nodes.map(node => ({
      tag: node.localName,
      key: node.getAttribute("data-ui-node-key"),
      slot: node.getAttribute("data-slot"),
      role: node.getAttribute("role"),
      window: node.getAttribute("data-window-id"),
      active: node.getAttribute("data-active"),
      value: node instanceof HTMLInputElement && node.type === "number" ? node.value : undefined,
      label: node.getAttribute("aria-label") ?? node.getAttribute("title") ?? node.textContent?.trim().slice(0, 180),
      text: node.textContent?.trim().slice(0, 180),
      disabled: node.matches(":disabled, [aria-disabled='true']"),
    })));
}

async function exerciseQuantity(page, dimension, label, showsUsedFraction) {
  const row = page.getByRole("row").filter({ has: page.getByText(label, { exact: true }) });
  await row.getByText(label, { exact: true }).click();
  const quantity = page.locator('[data-ui-node-key="nest-nest' + dimension + '-inspector.quantity.control"]');
  if (!await quantity.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await quantity.waitFor({ state: "visible" });
  const original = Number(await quantity.inputValue());
  assert.ok(Number.isSafeInteger(original) && original > 0, "Inventory example must start with a positive count");
  const shown = (count) => row.getByRole("cell", { name: showsUsedFraction ? new RegExp("^\\d+/" + count + "$") : String(count), exact: true });
  await shown(original).waitFor({ state: "visible" });
  await quantity.fill(String(original + 1));
  await quantity.press("Enter");
  await shown(original + 1).waitFor({ state: "visible" });
  await quantity.fill(String(original));
  await quantity.press("Tab");
  await shown(original).waitFor({ state: "visible" });
}

async function exerciseWidth(page, dimension, label) {
  const width = page.locator('[data-ui-node-key="nest-nest' + dimension + '-inspector.width.control"]');
  const row = page.getByRole("row").filter({ has: page.getByText(label, { exact: true }) });
  const original = Number(await width.inputValue());
  assert.ok(Number.isSafeInteger(original) && original > 0, "Inventory example must start with an integer width");
  const shown = (size) => row.getByRole("cell", { name: new RegExp("^" + size + "\\s*×") });
  await shown(original).waitFor({ state: "visible" });
  await width.fill(String(original + 10));
  assert.ok(await shown(original).isVisible(), "A draft width must keep the authored dimensions visible");
  await width.press("Enter");
  await shown(original + 10).waitFor({ state: "visible" });
  await width.fill(String(original));
  await width.press("Tab");
  await shown(original).waitFor({ state: "visible" });
}

export async function startNest(page, expected = /^(Running|Complete, ready to finalize|Finalizing|Finalized)\b/, beforeStart) {
  const start = page.getByRole("button", { name: "Start", exact: true });
  if (!await start.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  if (beforeStart) await beforeStart();
  await start.click();
  const status = page.locator("[data-ui-node-key^='framework.toolRun.'][data-ui-node-key$='.status']")
    .filter({ hasText: expected }).first();
  await status.waitFor({ state: "visible" });
  const key = await status.getAttribute("data-ui-node-key");
  assert.match(key ?? "", /^framework\.toolRun\.\d+\.status$/);
  return key.slice(0, -".status".length);
}

async function exercisePin(page, dimension, copy) {
  const tree = page.getByRole("button", { name: "Artifact", exact: true });
  if (!await copy.isVisible()) await tree.click();
  await copy.locator('[data-slot="tree-label"]').first().click();
  const prefix = "nest-nest" + dimension + "-inspector.";
  const field = (key) => page.locator('[data-ui-node-key="' + prefix + key + '"]').first();
  const state = field("state");
  if (!await state.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  const activate = async (command, key) => {
    const row = field(command);
    if (await row.isVisible()) {
      await row.getByText(command === "pin" ? "Pin" : "Unpin", { exact: true }).click();
    } else {
      await page.getByRole("tab", { name: "Layout", exact: true }).focus();
      await page.keyboard.press(key);
    }
  };
  const planar = dimension === "2d";
  const original = planar ? "Waiting" : "pinned [P]";
  const changed = planar ? "Reserved [P]" : "free";
  await state.filter({ hasText: original }).waitFor({ state: "visible" });
  await (planar ? activate("pin", "p") : activate("unpin", "u"));
  await state.filter({ hasText: changed }).waitFor({ state: "visible" });
  await (planar ? activate("unpin", "u") : activate("pin", "p"));
  await state.filter({ hasText: original }).waitFor({ state: "visible" });
}

async function exerciseResidentPin(page, copy) {
  const prefix = await startNest(page, /^Running\b/);
  const run = name => page.locator('[data-ui-node-key="' + prefix + "." + name + '"]');
  await run("toolRunPause").click();
  await run("status").filter({ hasText: /^Paused\b/ }).waitFor({ state: "visible" });
  await exercisePin(page, "3d", copy);
  if (!await run("status").isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  await run("status").waitFor({ state: "visible" });
  const resume = run("toolRunResume");
  if (await resume.isVisible()) await resume.click();
  await run("status").filter({ hasText: /^(Running|Complete, ready to finalize|Finalizing|Finalized)\b/ })
    .waitFor({ state: "visible" });
}

export async function inspectMountedNest(site, output, {
  domEvidence = false, startupTimeout = 90000, actionTimeout = 30000, diagnostic, previewVariant, previewCheck,
} = {}) {
  if (previewVariant !== undefined) assert.ok(["2d", "3d"].includes(previewVariant), "An explicit browser preview variant is required");
  const root = realpathSync(site);
  const { chromium } = createRequire(resolve("package.json"))("playwright");
  mkdirSync(output, { recursive: true });
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      if (request.method !== "GET" && request.method !== "HEAD") {
        return new Response(null, { status: 405 });
      }
      try {
        const path = decodeURIComponent(new URL(request.url).pathname);
        const requested = join(root, path);
        const resolved = realpathSync(statSync(requested).isDirectory() ? join(requested, "index.html") : requested);
        const within = relative(root, resolved);
        if (isAbsolute(within) || within.split(/[\\/]/)[0] === "..") {
          return new Response(null, { status: 404 });
        }
        const file = Bun.file(resolved);
        return request.method === "HEAD"
          ? new Response(null, { headers: { "content-type": file.type, "content-length": String(file.size) } })
          : new Response(file);
      } catch {
        return new Response(null, { status: 404 });
      }
    },
  });

  let browser;
  const routeFailures = [];

  try {
    browser = await chromium.launch({
      ...(process.env.NEST_BROWSER_CHANNEL ? { channel: process.env.NEST_BROWSER_CHANNEL } : {}),
      headless: true,
    });
    if (!diagnostic && !previewVariant) {
      const landing = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      try {
        const response = await landing.goto(server.url.href);
        assert.ok(response?.ok(), "Nest landing page did not return HTTP success");
        await landing.getByRole("heading", { name: "Nest", exact: true }).waitFor({ state: "visible" });
        for (const mode of ["2d", "3d"]) {
          const preview = landing.locator(`main a[href="/${mode}/"] img`);
          await preview.waitFor({ state: "visible" });
          assert.ok(await preview.evaluate((image) => image.complete && image.naturalWidth > 0),
            `Nest ${mode} landing preview did not decode`);
        }
        await landing.screenshot({ path: join(output, "nest-landing.png") });
        await landing.setViewportSize({ width: 375, height: 760 });
        assert.ok(await landing.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
          "Nest landing page must fit a narrow viewport");
      } finally {
        await landing.close();
      }
    }
    const curveDiagnostic = diagnostic === "curve" || diagnostic === "curve-ready" || diagnostic === "curve-structure-live" || diagnostic === "curve-pin-live" || diagnostic === "curve-fill-live" || diagnostic?.startsWith("curve-pointer")
      || diagnostic === "curve-move-live" || diagnostic === "curve-order-live" || diagnostic === "curve-hover-stationary" || diagnostic === "curve-remove-live";
    const spatialWaitingDiagnostic = diagnostic === "waiting-3d-live" || diagnostic === "waiting-3d-drag-live";
    for (const [dimension, inventory, example, target, part] of [
      ["2d", "stock", "Cabinet Panels", "HDF board 8 mm", "Back panel"],
      ["3d", "containers", "Mixed Carton Pallet", "Euro pallet 1200 x 800", "Glassware carton"],
    ]) {
      if (previewVariant && previewVariant !== dimension) continue;
      if ((curveDiagnostic || diagnostic === "live-contour-target" || diagnostic === "target-2d-live" || diagnostic === "live-2d" || (diagnostic === "canvas-2d" || diagnostic === "canvas-2d-live" || diagnostic === "hover-2d")) && dimension !== "2d") continue;
      if ((diagnostic === "immediate-part-shrink" || diagnostic === "resident-edits" || diagnostic === "subset-sum" || diagnostic === "linked-mesh" || diagnostic?.startsWith("fill-tool") || diagnostic?.startsWith("canvas-3d") || diagnostic?.startsWith("hover-3d") || spatialWaitingDiagnostic || diagnostic === "target-3d-live" || diagnostic === "cold-restore") && dimension !== "3d") continue;
      if (diagnostic?.startsWith("live-pin-") && dimension !== "3d") continue;
      const viewport = diagnostic === "canvas-3d-compact" ? { width: 1280, height: 720 } : { width: 1440, height: 900 };
      const context = await browser.newContext({ locale: diagnostic === "german" ? "de-DE" : "en-US", viewport });
      const page = await context.newPage();
      page.setDefaultTimeout(actionTimeout);
      const wasm = new Set();
      const failures = [];
      const observed = {};
      let timingActive = false;
      const finishTiming = async (outcome = "completed") => { if (timingActive) { observed.interactionTiming = { ...await stopInteractionTiming(page), startBoundary: "before example selection", endBoundary: outcome === "completed" ? "after requested interactions" : "interaction interrupted", outcome }; timingActive = false; } };
      const origin = server.url.origin;
      const nestModule = new URL("/🔌️plugin-modules/🪺️nest/", origin).pathname;
      const modulePaths = previewVariant ? [nestModule] : [nestModule, "/" + dimension + nestModule];
      page.on("pageerror", (error) => failures.push(error.message));
      page.on("requestfailed", (request) => {
        if (new URL(request.url()).origin === origin) failures.push(request.url() + " " + request.failure()?.errorText);
      });
      page.on("response", (response) => {
        const address = new URL(response.url());
        if (address.origin !== origin) return;
        if (response.status() >= 400) failures.push(response.status() + " " + address.pathname);
        if (modulePaths.some((path) => address.pathname.startsWith(path)) && address.pathname.endsWith(".wasm.gz.bin") && response.ok()) wasm.add(address.pathname);
      });
      try {
        const response = await page.goto(new URL(previewVariant ? "/" : dimension + "/", server.url).href, { waitUntil: "domcontentloaded" });
        assert.ok(response?.ok(), "Nest route did not return HTTP success");
        if (!previewVariant) assert.match(await page.title(), new RegExp("Nest " + dimension, "i"));
        const tab = (name) => page.locator('[data-slot="mode-dock-tab"][data-window-id="nest' + dimension + "-" + name + '"]').first();
        await tab("layout").waitFor({ state: "visible", timeout: startupTimeout });
        const cancelOpening = page.getByRole("button", { name: diagnostic === "german" ? "Öffnen abbrechen" : "Cancel opening", exact: true });
        const awaitReady = () => cancelOpening.waitFor({ state: "hidden", timeout: startupTimeout });
        await awaitReady();
        if (domEvidence) observed.initialMount = await page.evaluate(() => {
          const resources = performance.getEntriesByType("resource").filter((entry) => entry.responseEnd >= entry.startTime && new URL(entry.name).origin === location.origin);
          return {
            usableSampleMs: Math.round(performance.now()),
            requestCount: resources.length,
            transferredResourceBytes: resources.reduce((sum, entry) => sum + entry.transferSize, 0),
            largestResources: resources.sort((a, b) => b.encodedBodySize - a.encodedBodySize).slice(0, 5).map((entry) => ({
              path: new URL(entry.name).pathname,
              encodedBodyBytes: entry.encodedBodySize,
              durationMs: Math.round(entry.duration),
            })),
          };
        });
        if (domEvidence) { await startInteractionTiming(page); timingActive = true; }
        if (diagnostic === "german") {
          observed.german = await inspectGerman(page, dimension, { startupTimeout, awaitReady });
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, `nest-${dimension}-german.png`) });
          console.log(`Mounted German Nest ${dimension} example and solver labels.`);
          continue;
        }
        await page.getByRole("combobox", { name: "Example", exact: true }).click();
        const exampleStarted = domEvidence ? await page.evaluate(() => performance.now()) : undefined;
        await page.getByRole("option", { name: curveDiagnostic ? "Curved Rails" : diagnostic === "linked-mesh" ? "Linked Mesh" : diagnostic === "live-contour-target" ? "Leather Hide" : example, exact: true }).click();
        if (diagnostic === "live-contour-target") {
          await awaitReady();
          observed.contourTarget = await inspectLiveContourTarget(page, { startNest, startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 2D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-contour-target.png") });
          continue;
        }
        if (curveDiagnostic) {
          await awaitReady();
          if (diagnostic === "curve") observed.curve = await inspectCurve(page, { startupTimeout, awaitReady });
          else if (diagnostic === "curve-ready") observed.curve = await inspectCurveReady(page, { startupTimeout, startNest });
          else if (diagnostic === "curve-structure-live") observed.curve = await inspectCurveStructure(page, { startupTimeout, startNest });
          else if (diagnostic === "curve-fill-live") observed.curve = await inspectCurveFillLive(page, { startupTimeout, startNest });
          else if (diagnostic === "curve-pin-live") observed.curve = await inspectCurveLivePin(page, { startupTimeout, startNest });
          else if (diagnostic === "curve-hover-stationary") observed.curve = await inspectStationaryCurveHover(page, { startupTimeout, awaitReady });
          else observed.curve = await inspectCurvePointer(page, {
              startupTimeout, awaitReady, startNest: diagnostic.endsWith("-live") ? startNest : undefined,
              moveWhole: diagnostic === "curve-move-live", changeOrder: diagnostic === "curve-order-live", removeGroup: diagnostic === "curve-remove-live",
            });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 2d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-curve.png") });
          console.log(`Mounted Curved Rails and completed ${diagnostic}.`);
          continue;
        }
        if (diagnostic === "linked-mesh") {
          await awaitReady();
          observed.linkedMesh = await inspectLinkedMesh(page, { awaitReady, startNest, startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-linked-mesh.png") });
          console.log("Mounted the linked mesh target, saved a scale edit, restored the archive and started Nest.");
          continue;
        }
        await page.getByText(part, { exact: true }).waitFor({ state: "visible", timeout: startupTimeout });
        await awaitReady();
        if (exampleStarted !== undefined) observed.exampleOpenMs = Math.round(await page.evaluate(() => performance.now()) - exampleStarted);
        if (previewCheck && previewVariant) {
          observed.preview = await previewCheck(page);
          observed.errors = failures;
          await finishTiming();
          await page.screenshot({ path: join(output, `nest-${dimension}-preview.png`) });
          continue;
        }
        if (diagnostic === "cold-restore") {
          await finishTiming();
          observed.coldRestore = await inspectColdRestore(page, { awaitReady, startupTimeout });
          assert.deepEqual(observed.coldRestore.consoleErrors, [], "Cold restore reported browser console errors");
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-cold-restore.png") });
          console.log("Mounted Nest 3D and restored its exact volume target after a cold reload.");
          continue;
        }
        if (diagnostic === "canvas-2d" || diagnostic === "canvas-2d-live" || diagnostic === "hover-2d") {
          observed.canvas2d = await inspectPlanarCanvas(page, { startupTimeout, live: diagnostic === "canvas-2d-live", observeHover: diagnostic === "hover-2d" });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 2D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-canvas.png") });
          console.log(diagnostic === "hover-2d" ? "Mounted Nest 2D and observed reversible hover paint." : "Mounted Nest 2D, selected and dragged an authored placement.");
          continue;
        }
        if (diagnostic === "hover-3d-stationary") {
          await awaitReady();
          observed.stationaryHover3d = await inspectStationaryHover3d(page, { startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-stationary-hover.png") });
          continue;
        }
        if (diagnostic === "target-2d-live") {
          observed.planarTarget = await inspectTarget2d(page, { startNest, startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 2D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-target-live.png") });
          continue;
        }
        if (diagnostic === "target-3d-live") {
          observed.spatialTarget = await inspectTarget3d(page, { startNest, startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-target-live.png") });
          continue;
        }
        if (spatialWaitingDiagnostic) {
          observed.spatialWaiting = await inspectSpatialWaiting(page, { startNest, startupTimeout, drag: diagnostic === "waiting-3d-drag-live" });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-waiting-live.png") });
          continue;
        }
        if (diagnostic === "hover-3d") {
          observed.hover3d = await inspectHover3d(page, { startNest, startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-hover.png") });
          console.log(`Mounted live 3D hover: ${observed.hover3d.outcome}.`);
          continue;
        }
        if (diagnostic?.startsWith("canvas-3d")) {
          observed.canvas3d = await inspectSpatialCanvas(page, { startNest, startupTimeout, compactReplay: diagnostic === "canvas-3d-compact" });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 3D did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-canvas.png") });
          console.log("Mounted Nest 3D, selected a pinned carton and dragged its gumball during the same solve.");
          continue;
        }
        if (diagnostic === "live-stock-kind") {
          observed.liveStockKind = await inspectResidentStock(page, { startupTimeout, dimension, kind: "stock" });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, `nest-${dimension}-live-stock-kind.png`) });
          continue;
        }
        if (diagnostic === "immediate-part-shrink") {
          observed.immediatePartShrink = await inspectImmediatePartShrink(page, { startNest, startupTimeout });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest 3d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-immediate-part-shrink.png") });
          continue;
        }
        if (diagnostic === "live-stock-count") {
          observed.liveStockCount = await inspectLiveStockCount(page, dimension, { startupTimeout });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, `nest-${dimension}-live-stock-count.png`) });
          continue;
        }
        if (diagnostic === "live-2d") {
          observed.live2d = await inspectLive2d(page, { startupTimeout });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest 2d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-live-2d.png") });
          console.log("Mounted Nest 2d pin, unpin and stock edit on one running solver.");
          continue;
        }
        if (diagnostic?.startsWith("live-pin-")) {
          observed.livePin = await inspectLivePin(page, { configured: diagnostic === "live-pin-configured", startupTimeout });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest 3d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-live-pin.png") });
          console.log(`Mounted live pin assertion passed: ${diagnostic}.`);
          continue;
        }
        if (diagnostic === "subset-sum") {
          observed.subsetSum = await inspectSubsetSum(page, { startNest, startupTimeout, liveTarget: true });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest 3d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-3d-subset-sum.png") });
          console.log("Mounted Nest 3d SubsetSum objective and resident report.");
          continue;
        }
        if (diagnostic === "resident-edits" || diagnostic === "resident-stock") {
          if (diagnostic === "resident-edits") observed.residentEdits = await inspectResidentEdits(page, { startNest });
          else observed.residentStock = await inspectResidentStock(page, { startupTimeout, dimension });
          await finishTiming();
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest 3d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, `nest-3d-${diagnostic}.png`) });
          console.log(`Mounted Nest 3d and completed ${diagnostic} on one running resident.`);
          continue;
        }
        if (domEvidence) observed.initial = await observeControls(page);
        for (const window of [inventory, "parts", "layout"]) {
          await tab(window).getByRole("tab").click();
          await page.locator('[data-slot="mode-dock-tab"][data-window-id="nest' + dimension + "-" + window + '"][data-active="true"]').first()
            .waitFor({ state: "visible" });
          if (domEvidence) observed[window] = await observeControls(page);
          if (!diagnostic && window === inventory) {
            await exerciseQuantity(page, dimension, target, true);
            await exerciseWidth(page, dimension, target);
          }
          if (!diagnostic && window === "parts") await exerciseQuantity(page, dimension, part, false);
        }
        const canvas = page.locator("canvas:visible").first();
        await canvas.waitFor({ state: "visible" });
        assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
        if (diagnostic === "fill-tool" || diagnostic === "fill-tool-run") {
          observed.fillTool = await inspectFillTool(page, { execute: diagnostic === "fill-tool-run", awaitReady, startupTimeout, beforeReload: finishTiming });
        }
        if (diagnostic === "tools") {
          assert.ok(domEvidence, "Tool menu exploration requires DOM evidence");
          await page.getByRole("button", { name: "Tool", exact: true }).click();
          observed.tools = await observeControls(page);
        }
        if (diagnostic === "artifact") {
          if (dimension === "3d") await exercisePin(page, dimension, page.getByRole("treeitem", { name: "carton-large#0", exact: true }));
          observed.artifact = await observeControls(page);
        }
        if (diagnostic === "resident" && dimension === "3d") {
          await exerciseResidentPin(page, page.getByRole("treeitem", { name: "carton-large#0", exact: true }));
          observed.resident = await observeControls(page);
        }
        if (!diagnostic) {
          const copy = dimension === "2d" ? "copy:back#0" : "copy:carton-large#0";
          await exercisePin(page, dimension, page.locator('[data-ui-node-key="' + copy + '"]:visible').first());
          if (domEvidence) observed.copy = await observeControls(page);
        }
        if (!diagnostic || diagnostic === "solver") {
          await startNest(page);
          if (domEvidence) observed.solver = await observeControls(page);
        }
        await finishTiming();
        assert.deepEqual(failures, [], "Mounted Nest route reported errors");
        await page.screenshot({ path: join(output, "nest-" + dimension + "-mounted.png") });
        console.log("Mounted Nest " + dimension + (diagnostic ? " and collected " + diagnostic + " controls." : ", committed quantities, exercised pinning, and started the solver."));
      } catch (error) {
        observed.failure = { name: error?.name, message: error?.message, stack: error?.stack };
        if (error instanceof ImmediatePartShrinkInconclusive) {
          observed.immediatePartShrink = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE immediate-part-shrink: ${error.message}`);
        }
        if (error instanceof LiveStockCountInconclusive) {
          observed.liveStockCount = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE live-stock-count: ${error.message}`);
        }
        if (error instanceof PlanarCanvasInconclusive) {
          observed.canvas2d = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE canvas-2d: ${error.message}`);
        }
        if (error instanceof Hover3dInconclusive) {
          observed.hover3d = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE hover-3d: ${error.message}`);
        }
        if (error instanceof SubsetSumInconclusive) {
          observed.subsetSum = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE subset-sum: ${error.message}`);
        }
        if (error instanceof Target2dInconclusive) {
          observed.planarTarget = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof ContourTargetInconclusive) {
          observed.contourTarget = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof Target3dInconclusive) {
          observed.spatialTarget = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof SpatialWaitingInconclusive) {
          observed.spatialWaiting = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof SpatialCanvasInconclusive) {
          observed.canvas3d = { ...error.evidence, reason: error.message, outcome: "inconclusive" };
          console.warn(`INCONCLUSIVE canvas-3d: ${error.message}`);
        }
        if (timingActive) await finishTiming("interrupted").catch(failure => { observed.interactionTimingError = String(failure); });
        if (error instanceof CurvePointerInconclusive || error instanceof CurveStructureInconclusive || error instanceof CurveLivePinInconclusive || error instanceof CurveFillLiveInconclusive) {
          observed.curve = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof ResidentStockInconclusive) {
          observed[diagnostic === "live-stock-kind" ? "liveStockKind" : "residentStock"] = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof Live2dInconclusive) {
          observed.live2d = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof LivePinInconclusive) {
          observed.livePin = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (domEvidence) {
          observed.failed = await observeControls(page).catch(() => []);
          observed.errors = failures;
          await page.screenshot({ path: join(output, "nest-" + dimension + "-failed.png"), timeout: 3000 }).catch(() => {});
        }
        routeFailures.push(new Error("Nest " + dimension + " browser check failed", { cause: error }));
      } finally {
        if (timingActive) await finishTiming("interrupted").catch(error => { observed.interactionTimingError = String(error); });
        if (domEvidence) writeFileSync(join(output, "nest-" + dimension + "-controls.json"), JSON.stringify(observed, null, 2) + "\n");
        await context.close();
      }
    }
    if (routeFailures.length) throw new AggregateError(routeFailures, "Nest browser verification failed");
  } finally {
    await browser?.close();
    server.stop(true);
  }
}
