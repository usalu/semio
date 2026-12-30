import { inspectGerman } from "./german-observation.mjs";
import { startInteractionTiming, stopInteractionTiming } from "./interaction-timing.mjs";
import { inspectSubsetSum } from "./subset-sum-observation.mjs";
import { inspectCurvePointer, CurvePointerInconclusive } from "./curve-pointer-observation.mjs";
import { inspectLivePin, LivePinInconclusive } from "./live-pin-observation.mjs";
import { inspectResidentStock, ResidentStockInconclusive } from "./resident-stock-observation.mjs";
import { inspectResidentEdits } from "./resident-edits-observation.mjs";
import { inspectCurve } from "./curve-observation.mjs";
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
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  if (beforeStart) await beforeStart();
  await page.locator('[data-ui-node-key="framework.toolRun.ready.toolRunStart"]').click();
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
  domEvidence = false, startupTimeout = 90000, actionTimeout = 30000, diagnostic,
} = {}) {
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
    for (const [dimension, inventory, example, target, part] of [
      ["2d", "stock", "Cabinet Panels", "HDF board 8 mm", "Back panel"],
      ["3d", "containers", "Mixed Carton Pallet", "Euro pallet 1200 x 800", "Glassware carton"],
    ]) {
      if ((diagnostic === "curve" || diagnostic === "curve-pointer") && dimension !== "2d") continue;
      if ((diagnostic === "resident-edits" || diagnostic === "resident-stock" || diagnostic === "subset-sum") && dimension !== "3d") continue;
      if (diagnostic?.startsWith("live-pin-") && dimension !== "3d") continue;
      const context = await browser.newContext({ locale: diagnostic === "german" ? "de-DE" : "en-US", viewport: { width: 1440, height: 900 } });
      const page = await context.newPage();
      page.setDefaultTimeout(actionTimeout);
      const wasm = new Set();
      const failures = [];
      const observed = {};
      let timingActive = false;
      const finishTiming = async (outcome = "completed") => { if (timingActive) { observed.interactionTiming = { ...await stopInteractionTiming(page), startBoundary: "before example selection", endBoundary: outcome === "completed" ? "after requested interactions" : "interaction interrupted", outcome }; timingActive = false; } };
      const origin = server.url.origin;
      const nestModule = new URL("/🔌️plugin-modules/🪺️nest/", origin).pathname;
      page.on("pageerror", (error) => failures.push(error.message));
      page.on("requestfailed", (request) => {
        if (new URL(request.url()).origin === origin) failures.push(request.url() + " " + request.failure()?.errorText);
      });
      page.on("response", (response) => {
        const address = new URL(response.url());
        if (address.origin !== origin) return;
        if (response.status() >= 400) failures.push(response.status() + " " + address.pathname);
        if (address.pathname.startsWith(nestModule) && address.pathname.endsWith(".wasm.gz.bin") && response.ok()) wasm.add(address.pathname);
      });
      try {
        const response = await page.goto(new URL(dimension + "/", server.url).href, { waitUntil: "domcontentloaded" });
        assert.ok(response?.ok(), "Nest route did not return HTTP success");
        assert.match(await page.title(), new RegExp("Nest " + dimension, "i"));
        const tab = (name) => page.locator('[data-slot="mode-dock-tab"][data-window-id="nest' + dimension + "-" + name + '"]').first();
        await tab("layout").waitFor({ state: "visible", timeout: startupTimeout });
        await page.getByRole("button", { name: diagnostic === "german" ? "Öffnen abbrechen" : "Cancel opening", exact: true }).waitFor({ state: "hidden", timeout: startupTimeout });
        if (domEvidence) observed.initialMount = await page.evaluate(() => {
          const resources = performance.getEntriesByType("resource").filter((entry) => new URL(entry.name).origin === location.origin);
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
          observed.german = await inspectGerman(page, dimension, { startupTimeout });
          await page.locator("canvas:visible").first().waitFor({ state: "visible" });
          assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, `nest-${dimension}-german.png`) });
          console.log(`Mounted German Nest ${dimension} example and solver labels.`);
          continue;
        }
        await page.getByRole("combobox", { name: "Example", exact: true }).click();
        await page.getByRole("option", { name: (diagnostic === "curve" || diagnostic === "curve-pointer") ? "Curved Rails" : example, exact: true }).click();
        if (diagnostic === "curve" || diagnostic === "curve-pointer") {
          observed.curve = diagnostic === "curve-pointer" ? await inspectCurvePointer(page, { startupTimeout }) : await inspectCurve(page, { startupTimeout });
          await finishTiming();
          assert.ok(wasm.size > 0, "Nest 2d did not load a published WebAssembly core");
          assert.deepEqual(failures, [], "Mounted Nest route reported errors");
          await page.screenshot({ path: join(output, "nest-2d-curve.png") });
          console.log(`Mounted Curved Rails and completed ${diagnostic}.`);
          continue;
        }
        await page.getByText(part, { exact: true }).waitFor({ state: "visible", timeout: startupTimeout });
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
          observed.subsetSum = await inspectSubsetSum(page, { startNest, startupTimeout });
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
          else observed.residentStock = await inspectResidentStock(page, { startupTimeout });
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
        if (timingActive) await finishTiming("interrupted").catch(failure => { observed.interactionTimingError = String(failure); });
        if (error instanceof CurvePointerInconclusive) {
          observed.curve = { ...error.evidence, outcome: "inconclusive", reason: error.message };
          console.warn(`INCONCLUSIVE ${diagnostic}: ${error.message}`);
        }
        if (error instanceof ResidentStockInconclusive) {
          observed.residentStock = { ...error.evidence, outcome: "inconclusive", reason: error.message };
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
