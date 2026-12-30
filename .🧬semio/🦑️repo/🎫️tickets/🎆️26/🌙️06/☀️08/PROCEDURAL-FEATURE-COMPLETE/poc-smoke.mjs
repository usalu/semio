import assert from "node:assert/strict";
import { readFile, realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, firefox, webkit, expect } from "@playwright/test";
import { editorTransferTrace, publishBrowserProof } from "./browser-proof.mjs";
import { parseNativeOriginArgsV1 } from "./native-origin-routing.mjs";
import { openNativeOriginV1 } from "./poc-native-origin-server.mjs";
import { openParentControlledPageV1 } from "./poc-native-root-controller.mjs";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";
import { validEditorFocus } from "./poc-focus.mjs";
import { boundedTrace, retentionConsoleRelevant } from "./poc-retention-diagnostics.mjs";
import { createPhaseTimingsV1 } from "./poc-phase-timing.mjs";
import { createSmokePageV1, directColdScopeV1, observeNoControllerV1 } from "./poc-direct-cold.mjs";
import { launchNativeBrowserV1, nativeBrowserSuffixV1, inspectNativeCapabilitiesV1 } from "./poc-native-browser.mjs";
import { installFrameTransformWitness, sampleWitnessedRectangleEdges, createWitnessCapture } from "./poc-frame-transform.mjs";
import { probeInkBoundsV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/🔬️canvas/🟦️.ts";
import { verifyDemoSvgV1 } from "./verify-demo-svg.mjs";
import drawingFixture from "../../../../../../../✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };

export async function smoke(directory, { initialExample = false, svg = false, drag = false, retention = false, baselineSvg = false, baselineSvgMenu = false, editorFocus = false, retentionDiagnostics = false, directCold = false, browser: browserEngine = "chromium", pagesRoot = null, mount = "/" } = {}) {
  assert(directory, "Pass the assembled Procedural trial directory.");
  assert(!directCold || pagesRoot === null, "A no-controller check cannot inherit a parent worker.");
  const root = await realpath(directory);
  const parent = pagesRoot === null ? null : await realpath(pagesRoot);
  const engineSuffix = nativeBrowserSuffixV1(browserEngine) + (parent ? "-mounted" : "");
  const browserInfo = { engine: browserEngine, version: null, capabilities: null };
  const diagnosticBuild = retentionDiagnostics || directCold ? JSON.parse(await readFile(resolve(root, "🔣️site.json"), "utf8")).build : undefined;
  const transfer = editorTransferTrace(root);
  const origin = await openNativeOriginV1({ root, pagesRoot: parent, mount }, transfer);
  const { url } = origin;
  let browser, browserOwner, page;
  const errors = [], parentErrors = [];
  const retentionTrace = retentionDiagnostics ? boundedTrace(1000, 2000) : undefined;
  const retentionSnapshots = [];
  const traceStart = performance.now();
  const phaseTimings = createPhaseTimingsV1(() => performance.now(), traceStart);
  const cold = directCold ? { ...directColdScopeV1(), build: diagnosticBuild, observations: [] } : undefined;
  const observeCold = async (stage) => { if (cold) await observeNoControllerV1(page, stage, cold.observations, Math.round(performance.now() - traceStart)); };
  let action = "launch browser";
  const stamp = () => `${Math.round(performance.now() - traceStart)} ms [${action}]`;
  const mark = (next) => {
    action = next;
    console.log(stamp());
  };
  const recordError = (error) => {
    const lane = parent && !new URL(page.url()).pathname.startsWith(mount) ? parentErrors : errors;
    lane.push(`${stamp()} ${error}`);
  };
  const surfaces = ["window:generation2d-preview", "generation2d.play.preview", "generation2d.view.preview"];
  try {
    browserOwner = await launchNativeBrowserV1(browserEngine, { engines: { chromium, firefox, webkit }, generated: resolve(import.meta.dirname, "🗑️generated") });
    browser = browserOwner.browser;
    browserInfo.version = browser.version();
    page = await createSmokePageV1(browser, directCold);
    if (retentionDiagnostics) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    await page.addInitScript({ content: `(${installFrameTransformWitness.toString()})()` });
    page.on("pageerror", (error) => recordError(`pageerror: ${error.message}`));
    page.on("console", (message) => { const text = message.text(); if (message.type() === "error") recordError(`console: ${text}`); if (retentionTrace && retentionConsoleRelevant(text)) retentionTrace.add({ ms: Math.round(performance.now() - traceStart), action, level: message.type(), text }); });
    page.on("requestfailed", (request) => recordError(`request failed: ${request.url()} ${request.failure()?.errorText}`));
    page.on("response", (response) => { if (response.status() >= 400) recordError(`HTTP ${response.status()} ${response.url()}`); });
    const started = performance.now();
    mark("open start page");
    if (parent) {
      const parentListing = JSON.parse(await readFile(resolve(parent, "🔣️site.json"), "utf8"));
      const mountProof = await openParentControlledPageV1(page, { url, mount, stageFile: origin.stageFile });
      const evidence = await publishBrowserProof(root, { [`2d-parent-worker${engineSuffix}.json`]: JSON.stringify({ ...mountProof, parentBuild: parentListing.build, parentErrors: parentErrors.slice(0, 30) }) + "\n" });
      console.log("The parent-controlled candidate used its exact document, JavaScript and CSS.", evidence);
    } else {
      const startResponse = await page.goto(url.href).catch(error => { throw new Error(`${browserEngine} could not open the native 2D start page`, { cause: error }); });
      assert.equal(startResponse?.status(), 200, `${browserEngine} native 2D start page must load`);
    }
    await observeCold("start-page-navigation");
    browserInfo.capabilities = await inspectNativeCapabilitiesV1(page);
    console.log("Native browser startup:", JSON.stringify(browserInfo));
    const opening = performance.now();
    mark("open 2D editor");
    const openEditor = page.getByRole("link", { name: "Open Procedural 2D" });
    if (editorFocus) {
      await openEditor.focus();
      await openEditor.press("Enter", { timeout: 60_000 });
      const target = page.getByRole("main", { name: "Procedural 2D", exact: true });
      await expect(target).toBeFocused({ timeout: 60_000 });
      const profile = await target.evaluate(element => {
        const css = getComputedStyle(element), bounds = element.getBoundingClientRect();
        return { style: css.outlineStyle, width: parseFloat(css.outlineWidth), offset: parseFloat(css.outlineOffset), color: css.outlineColor, rect: { left: bounds.left, top: bounds.top, right: bounds.right, bottom: bounds.bottom }, viewport: { width: innerWidth, height: innerHeight } };
      });
      assert(validEditorFocus(profile), "Focused editor must have a 2px inset outline within the viewport: " + JSON.stringify(profile));
      await publishBrowserProof(root, { [`native-editor-focus${directCold ? "-direct-cold" : ""}${engineSuffix}.json`]: JSON.stringify(profile) + "\n", [`native-editor-focus${directCold ? "-direct-cold" : ""}${engineSuffix}.png`]: await page.screenshot() });
    } else await openEditor.click({ timeout: 60_000 });
    const picker = page.locator('[id="playground.navbar.fixture"]');
    await picker.waitFor({ timeout: 60_000 }).catch(error => { throw new Error(`${browserEngine} could not open the native 2D editor`, { cause: error }); });
    assert(new URL(page.url()).pathname.startsWith(mount), "The editor must stay inside its deployment mount.");
    await observeCold("editor-chrome");
    const pickerState = () => picker.evaluate((node) => ({ label: node.textContent?.trim(), sequence: node.getAttribute("data-commit-sequence") }));
    const chrome = { elapsedMs: Math.round(performance.now() - opening), ...transfer.summary() };
    const beforeSequence = Number((await pickerState()).sequence ?? 0);
    const choices = initialExample ? ((await pickerState()).label === "Demo" ? [] : [["Demo", /^Demo$/i]]) : [["No Example", /^No Example$/i], ["Demo", /^Demo$/i]];
    for (const [label, name] of choices) {
      mark(`select ${label}`);
      console.log(stamp(), "before selection", await pickerState());
      await picker.click({ timeout: 60_000 });
      await page.getByRole("option", { name }).click();
      console.log(stamp(), "after selection", await pickerState());
    }
    if (choices.length) {
      mark("wait for committed Demo selection");
      await expect.poll(async () => {
        assert.deepEqual(errors, [], "Browser runtime and network errors during example selection");
        const state = await pickerState(), sequence = Number(state.sequence);
        return state.label === "Demo" && Number.isSafeInteger(sequence) && sequence > beforeSequence;
      }, { timeout: 60_000, message: "The active Demo must carry a new acknowledged commit sequence" }).toBe(true);
    }
    const committedSelection = await pickerState();
    mark("wait for Demo geometry");
    const width = page.getByRole("slider", { name: "Width", exact: true }).first();
    await width.waitFor({ timeout: 60_000 });
    const value = () => width.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
    const baselineWidth = drawingFixture.steps.find(({ action }) => action === "initial").width;
    const editedWidth = baselineWidth + 4;
    await expect.poll(value).toBe(String(baselineWidth));
    const pairAt = (id, expected, stale) => page.evaluate(`((sample, selector) => { const canvas = Array.from(document.querySelectorAll(selector)).find((candidate) => candidate.clientWidth > 0 && candidate.clientHeight > 0); return { expected: sample(selector,${expected},${drawingFixture.height}), stale: sample(selector,${stale},${drawingFixture.height}), frame: canvas ? window.__semioFrameTransformV1?.get(canvas) ?? null : null, canvas: canvas ? { width: canvas.width, height: canvas.height } : null }; })(${sampleWitnessedRectangleEdges.toString()},${JSON.stringify(`[data-surface-id="${id}"] canvas`)})`);
    const checkRuntime = () => assert.deepEqual(errors, [], "Browser runtime and network errors");
    let surface, lastStatus = 0;
    const logStatus = async () => {
      if (Date.now() - lastStatus < 10_000) return;
      lastStatus = Date.now();
      const status = await page.locator("body").innerText();
      const summary = status.split("\n").filter((line) => /opening example|computing|waiting|evaluated|error/i.test(line)).join(" | ").slice(0, 1000);
      if (retentionTrace) retentionTrace.add({ ms: Math.round(performance.now() - traceStart), action, level: "status", text: summary });
      console.log("Evaluation status:", summary);
    };
    mark("find actual preview frame transform");
    const frame = (id) => page.evaluate((selector) => {
      const canvas = Array.from(document.querySelectorAll(selector)).find((candidate) => candidate.clientWidth > 0 && candidate.clientHeight > 0);
      return canvas ? window.__semioFrameTransformV1?.get(canvas) ?? null : null;
    }, `[data-surface-id="${id}"] canvas`);
    await expect.poll(async () => {
      checkRuntime();
      for (const id of surfaces) if (await frame(id)) { surface = id; return true; }
      return false;
    }, { timeout: 120_000, message: "The drawing canvas must publish the witnessed reset/translate/scale frame sequence" }).toBe(true);
    const waitForOutline = async (expected, stale, timeout, message) => {
      let zoomAttempts = 0;
      const capture = createWitnessCapture();
      await expect.poll(async () => {
        checkRuntime();
        await logStatus();
        const pair = await pairAt(surface, expected, stale);
        const next = capture.offer(pair, zoomAttempts);
        if (next === "accept") return true;
        if (next === "refuse") throw Error("Both exact outlines remain offscreen after eight witnessed zoom attempts");
        if (next === "zoom") {
          zoomAttempts++;
          const canvas = page.locator(`[data-surface-id="${surface}"] canvas`).first();
          const box = await canvas.boundingBox();
          assert(box, "The witnessed drawing canvas must be visible");
          const before = pair.frame.matrix[0];
          await page.mouse.move(box.x + box.width/2, box.y + box.height/2);
          await page.mouse.wheel(0, 120);
          await expect.poll(async () => (await frame(surface))?.matrix[0] ?? before, { timeout: 10_000, message: "The real canvas wheel must zoom out" }).toBeLessThan(before);
        }
        return false;
      }, { timeout, message }).toBe(true);
      return capture.take();
    };
    const exportSvg = async (prefix, expectedWidth, phase, viaMenu = false) => {
      const svgStart = performance.now();
      const stages = [];
      const svgMark = (stage) => {
        stages.push({ stage, elapsedMs: Math.round(performance.now() - svgStart) });
        mark(`SVG: ${stage}`);
      };
      try {
        svgMark("open Export Drawing");
        let drawing;
        if (viaMenu) {
          await page.getByRole("menuitem", { name: "File", exact: true }).click({ timeout: 60_000 });
          svgMark("select File > Export Drawing");
          const pendingDownload = page.waitForEvent("download", { timeout: 120_000 }).then(download => ({ download }), error => ({ error }));
          const form = page.getByRole("combobox", { name: /^Format$/i }).waitFor({ timeout: 60_000 }).then(() => ({ form: true }), error => ({ error }));
          await page.getByRole("menuitem", { name: /^Export Drawing…?$/i }).click({ timeout: 60_000 });
          const outcome = await Promise.race([pendingDownload, form]);
          if (outcome.download) drawing = outcome.download;
          else {
            if (outcome.error) throw outcome.error;
            svgMark("select SVG Drawing");
            await page.getByRole("combobox", { name: /^Format$/i }).click({ timeout: 60_000 });
            await page.getByRole("option", { name: /^SVG Drawing$/i }).click({ timeout: 60_000 });
            svgMark("execute and await download");
            await page.getByRole("button", { name: /^Execute$/i }).press("Enter", { timeout: 60_000 });
            const result = await pendingDownload;
            if (result.error) throw result.error;
            drawing = result.download;
          }
        } else {
          svgMark("invoke default SVG shortcut and await download");
          [drawing] = await Promise.all([page.waitForEvent("download", { timeout: 60_000 }), page.locator('[id="framework.panel.history"]').press("ControlOrMeta+Shift+E", { timeout: 60_000 })]);
        }
        assert.equal(await drawing.failure(), null, "The browser download must complete successfully.");
        const downloadPath = await drawing.path();
        assert(downloadPath, "The browser must provide the downloaded file.");
        const content = await readFile(downloadPath);
        svgMark("verify downloaded SVG");
        await verifyDemoSvgV1({ filename: drawing.suggestedFilename(), content }, AbortSignal.timeout(1000), expectedWidth);
        checkRuntime();
        svgMark("verified");
        const svgEvidence = await publishBrowserProof(root, {
          [`${prefix}-svg-drawing.svg`]: content,
          [`${prefix}-svg-timing.json`]: JSON.stringify({ stages, filename: drawing.suggestedFilename(), width: expectedWidth, scope: `2D ${phase} Demo SVG download` }, null, 2) + "\n",
          [`${prefix}-svg-responses.json`]: JSON.stringify(transfer.files(), null, 2) + "\n",
        });
        console.log(`Verified the app's downloaded SVG for the ${phase} 2D Demo.`, svgEvidence);
      } catch (error) {
        const visible = await page.locator("body").innerText({ timeout: 5_000 }).then((text) => text.slice(0, 4000), (reason) => String(reason).slice(0, 500));
        const failure = { scope: `2D ${phase} Demo SVG download`, stages, elapsedMs: Math.round(performance.now() - svgStart), error: String(error).slice(0, 2000), visible, errors: errors.slice(-20).map((entry) => entry.slice(0, 500)) };
        console.error("SVG export failure:", JSON.stringify(failure));
        await publishBrowserProof(root, { [`${prefix}-svg-failure.json`]: JSON.stringify(failure, null, 2) + "\n" }).catch((reason) => console.error("Could not publish SVG failure evidence:", String(reason)));
        throw error;
      }
    };
    mark("wait for baseline geometry");
    const baselinePair = await waitForOutline(baselineWidth, editedWidth, initialExample ? 90_000 : 240_000, "A preview must paint all four baseline 30 × 10 edges");
    const baselineMs = Math.round(performance.now() - opening);
    await observeCold("baseline-paint");
    const baseline = await page.screenshot();
    const baselineFrame = baselinePair.frame;
    console.log("Baseline painted on " + surface);
    if (baselineSvg || baselineSvgMenu) {
      const prefix = (initialExample ? "2d-initial" : "2d") + (baselineSvgMenu ? "-baseline-menu-execute" : "-baseline-only") + (directCold ? "-direct-cold" : "") + engineSuffix;
      await publishBrowserProof(root, { [`${prefix}-baseline.png`]: baseline, [`${prefix}-timing.json`]: JSON.stringify({ baselineMs, baselinePair, chrome, selection: committedSelection, browser: browserInfo, ...transfer.summary(), scope: "2D baseline Demo before edits", ...(cold ? { directCold: cold } : {}) }, null, 2) + "\n" });
      await exportSvg(prefix, baselineWidth, "baseline", baselineSvgMenu);
      return;
    }
    if (drag) {
      mark("drag Width to edited value");
      const target = await width.evaluate((thumb, desired) => {
        const root = thumb.closest('[data-slot="slider"]'), track = root?.querySelector('[data-slot="slider-track"]');
        if (!root || !track || thumb.getAttribute("aria-orientation") === "vertical" || getComputedStyle(root).direction !== "ltr") throw Error("Expected the horizontal left-to-right graph slider track");
        const rect = track.getBoundingClientRect(), knob = thumb.getBoundingClientRect();
        const min = Number(thumb.getAttribute("aria-valuemin")), max = Number(thumb.getAttribute("aria-valuemax"));
        if (!(rect.width > 0 && knob.width > 0 && Number.isFinite(min) && Number.isFinite(max) && desired > min && desired < max)) throw Error("Expected measurable slider bounds containing the edited value");
        return { x: knob.left + knob.width / 2, y: knob.top + knob.height / 2, targetX: rect.left + rect.width * (desired - min) / (max - min) };
      }, editedWidth);
      phaseTimings.mark("interactionStart");
      await page.mouse.move(target.x, target.y);
      await page.mouse.down();
      try { await page.mouse.move(target.targetX, target.y, { steps: 8 }); } finally { await page.mouse.up(); phaseTimings.mark("lastInputDelivered"); }
      await expect.poll(value, { timeout: 60_000, message: "The released slider must settle at the target value" }).toBe(String(editedWidth));
      phaseTimings.mark("targetObserved");
    } else {
      phaseTimings.mark("interactionStart");
      for (let step = baselineWidth + 1; step <= editedWidth; step++) {
        mark(`set Width to ${step}`);
        await width.press("ArrowRight");
        if (step === editedWidth) phaseTimings.mark("lastInputDelivered");
        await expect.poll(value).toBe(String(step));
      }
      phaseTimings.mark("targetObserved");
    }
    mark("wait for edited geometry");
    const editedPair = await waitForOutline(editedWidth, baselineWidth, 120_000, "The preview must paint all four edited 34 × 10 edges");
    phaseTimings.mark("editedPaint");
    await observeCold("edited-paint");
    await expect.poll(value).toBe(String(editedWidth));
    checkRuntime();
    const timing = JSON.stringify({
      baselineMs, elapsedMs: Math.round(performance.now() - started), ...transfer.summary(), chrome, selection: committedSelection,
      baselineFrame, baselinePair, editedFrame: editedPair.frame, editedPair, browser: browserInfo, phaseTimings: phaseTimings.snapshot(), ...(cold ? { directCold: cold } : {}),
    });
    const prefix = (initialExample ? "2d-initial" : "2d") + (drag ? "-drag" : "") + (retentionDiagnostics ? "-retention-trace" : "") + (directCold ? "-direct-cold" : "") + engineSuffix;
    const evidence = await publishBrowserProof(root, {
      [`${prefix}-baseline.png`]: baseline, [`${prefix}-edited.png`]: await page.screenshot(), [`${prefix}-timing.json`]: timing + "\n",
      [`${prefix}-responses.json`]: JSON.stringify(transfer.files(), null, 2) + "\n",
    });
    console.log("2D Demo width changed from 30 to 34. Both outlines painted, and the previous right edge disappeared.");
    console.log(evidence, timing);
    if (svg) await exportSvg(prefix, editedWidth, "edited", true);
    const captureRetention = async (phase) => {
      if (!retentionTrace) return;
      const observed = await page.evaluate(() => ({
        url: location.href,
        title: document.title,
        status: document.body.innerText.split("\n").filter(line => /computing|waiting|evaluated|error|saved/i.test(line)).slice(0, 40),
        graph: Array.from(document.querySelectorAll("[data-host-snapshot-json]")).slice(0, 4).map(node => node.getAttribute("data-host-snapshot-json")?.slice(0, 20000)),
        attributes: Array.from(document.querySelectorAll("[data-surface-id], [data-semio-browser-documents], [data-document-id], [data-document-revision], [data-run-id], [data-latch-id]" )).slice(0, 64).map(node => Object.fromEntries(Array.from(node.attributes).filter(attribute => /^(data-(surface-id|semio-browser-documents|document-id|document-revision|run-id|latch-id))$/.test(attribute.name)).map(attribute => [attribute.name, attribute.value.slice(0, 300)]))),
        crossingCensus: globalThis.__semioCrossingCensus ? Object.fromEntries(Object.entries(globalThis.__semioCrossingCensus).slice(0, 128)) : null,
        typedAckCensus: globalThis.__semioTypedOpAckCensus ? Object.fromEntries(Object.entries(globalThis.__semioTypedOpAckCensus).slice(0, 128)) : null,
      })).catch(error => ({ unavailable: String(error).slice(0, 300) }));
      retentionSnapshots.push({ phase, ms: Math.round(performance.now() - traceStart), observed });
    };
    if (retention) {
      mark("verify edited graph before reload");
      const graph = width.locator("xpath=ancestor::*[@data-host-snapshot-json][1]");
      await expect(graph).toHaveCount(1, { timeout: 60_000 });
      const graphValue = () => graph.evaluate((element) => {
        const snapshot = JSON.parse(element.getAttribute("data-host-snapshot-json"));
        return { widgets: snapshot.widgets.map(({ id, kind, value }) => ({ id, kind, value })), synapses: snapshot.synapses };
      });
      await expect.poll(async () => (await graphValue()).widgets.find((widget) => widget.id === "slider")?.value, { timeout: 60_000 }).toBe(editedWidth);
      const expectedGraph = await graphValue();
      assert(expectedGraph.synapses.some((wire) => wire.from === "slider" && wire.to === "rect" && wire.toPort === "width"), "Demo width wire must be present");
      const saved = page.locator('[data-semio-browser-documents="saved"]');
      mark("wait for browser-local save");
      await expect(saved).toBeVisible({ timeout: 120_000 });
      checkRuntime();
      const route = page.url();
      assert(!new URL(route).searchParams.has("example"), "Example query locks startup recall");
      const savedScreenshot = await page.screenshot();
      await captureRetention("before-reload");
      mark("reload same editor route");
      phaseTimings.mark("reloadStart");
      const reloaded = await page.reload({ waitUntil: "load", timeout: 120_000 });
      phaseTimings.mark("reloadNavigation");
      assert.equal(reloaded.status(), 200);
      assert.equal(page.url(), route, "Reload must retain the exact editor route");
      if (parent) await page.waitForFunction((scope) => {
        const controller = navigator.serviceWorker.controller?.scriptURL;
        return controller && new URL(controller).pathname === scope + "sw.js";
      }, mount, { timeout: 30_000 });
      await observeCold("reload-navigation");
      await captureRetention("after-reload-load");
      await expect(graph).toHaveCount(1, { timeout: 120_000 });
      await expect.poll(graphValue, { timeout: 120_000, message: "Reload must restore the edited graph and its wires" }).toEqual(expectedGraph);
      phaseTimings.mark("graphRestored");
      await expect.poll(value, { timeout: 120_000 }).toBe(String(editedWidth));
      phaseTimings.mark("reloadedSliderObserved");
      await captureRetention("restored-graph");
      const retentionPair = await waitForOutline(editedWidth, baselineWidth, 120_000, "Reload must repaint the edited outline");
      phaseTimings.mark("reloadPaint");
      await observeCold("reload-paint");
      await expect(saved).toBeVisible({ timeout: 120_000 });
      checkRuntime();
      await captureRetention("repainted");
      const retentionEvidence = await publishBrowserProof(root, {
        ...retentionTrace ? { [`${prefix}-retention-diagnostics.json`]: JSON.stringify({ build: diagnosticBuild, snapshots: retentionSnapshots, console: retentionTrace.snapshot(), phaseTimings: phaseTimings.snapshot() }, null, 2) + "\n" } : {},
        [`${prefix}-retention-saved.png`]: savedScreenshot,
        [`${prefix}-retention-reloaded.png`]: await page.screenshot(),
        [`${prefix}-retention.json`]: JSON.stringify({ route, width: editedWidth, graph: expectedGraph, surface, retentionPair, scope: "same-tab browser-local reload", browser: browserInfo, phaseTimings: phaseTimings.snapshot(), ...(cold ? { directCold: cold } : {}) }, null, 2) + "\n",
      });
      console.log("Verified the edited Demo graph and painted width after same-tab reload.", retentionEvidence);
    }
  } catch (error) {
    if (cold) {
      const prefix = (initialExample ? "2d-initial" : "2d") + (drag ? "-drag" : "") + "-direct-cold" + engineSuffix;
      await publishBrowserProof(root, { [`${prefix}-failure.json`]: JSON.stringify({ action, error: String(error).slice(0, 2000), browser: browserInfo, directCold: cold, phaseTimings: phaseTimings.snapshot() }, null, 2) + "\n" }).catch(() => undefined);
    }
    if (retention) {
      const prefix = (initialExample ? "2d-initial" : "2d") + (drag ? "-drag" : "") + (retentionDiagnostics ? "-retention-trace" : "") + (directCold ? "-direct-cold" : "") + engineSuffix;
      await publishBrowserProof(root, { [`${prefix}-retention-failure.json`]: JSON.stringify({ action, error: String(error).slice(0, 2000), phaseTimings: phaseTimings.snapshot() }, null, 2) + "\n" }).catch(() => undefined);
    }
    if (retentionTrace && page) {
      const last = await page.evaluate(() => ({ url: location.href, status: document.body?.innerText.slice(0, 8000) ?? "", graphs: Array.from(document.querySelectorAll("[data-host-snapshot-json]")).slice(0, 4).map(node => node.getAttribute("data-host-snapshot-json")?.slice(0, 20000)), crossingCensus: globalThis.__semioCrossingCensus ? Object.fromEntries(Object.entries(globalThis.__semioCrossingCensus).slice(0, 128)) : null, typedAckCensus: globalThis.__semioTypedOpAckCensus ? Object.fromEntries(Object.entries(globalThis.__semioTypedOpAckCensus).slice(0, 128)) : null })).catch(reason => ({ unavailable: String(reason).slice(0, 300) }));
      await publishBrowserProof(root, { [`2d-retention-diagnostics${directCold ? "-direct-cold" : ""}${engineSuffix}-failure.json`]: JSON.stringify({ build: diagnosticBuild, action, snapshots: retentionSnapshots, last, console: retentionTrace.snapshot(), phaseTimings: phaseTimings.snapshot(), ...(cold ? { directCold: cold } : {}) }, null, 2) + "\n" }).catch(() => undefined);
    }
    console.error("Browser runtime and network errors:", JSON.stringify(errors));
    console.error("Completed loopback responses:", JSON.stringify(transfer.summary()));
    if (page) {
      const canvasPage = { probe: (expression) => page.evaluate(expression) };
      const probes = {};
      for (const id of surfaces) {
        probes[id] = {};
        for (const width of [30, 34]) {
          probes[id][width] = await page.evaluate(`(${sampleWitnessedRectangleEdges.toString()})(${JSON.stringify(`[data-surface-id="${id}"] canvas`)},${width},${drawingFixture.height})`).catch((error) => String(error));
        }
      }
      const dom = await page.evaluate(() => ({
        status: document.body.innerText.slice(0, 8000),
        frameWitnesses: Array.from(document.querySelectorAll("[data-drawing-surface][data-surface-id]")).map((surface) => { const canvas = surface.querySelector("canvas"); return { id: surface.getAttribute("data-surface-id"), witness: canvas && window.__semioFrameTransformV1?.get(canvas) || null }; }),
        fixture: document.getElementById("playground.navbar.fixture")?.getAttribute("data-commit-sequence"),
        surfaces: Array.from(document.querySelectorAll("[data-surface-id]")).map((node) => ({
          id: node.getAttribute("data-surface-id"),
          visible: !!node.getClientRects().length,
          graph: node.getAttribute("data-host-snapshot-json")?.slice(0, 4000),
          html: node.getAttribute("data-surface-id")?.includes("preview") ? node.outerHTML.slice(0, 4000) : undefined,
          canvases: Array.from(node.querySelectorAll("canvas")).map((canvas) => ({
            width: canvas.width, height: canvas.height, clientWidth: canvas.clientWidth, clientHeight: canvas.clientHeight,
          })),
        })),
      })).catch((error) => String(error));
      const inkBounds = {};
      for (const id of surfaces) {
        inkBounds[id] = await probeInkBoundsV1(canvasPage, id).catch((reason) => String(reason));
      }
      console.error("Preview diagnostics (null edge contrasts refuse an absent, invalid, or offscreen frame witness):", JSON.stringify({ probes, dom, inkBounds }));
      const failureName = `2d${initialExample ? "-initial" : ""}${baselineSvgMenu ? "-baseline-menu-execute" : baselineSvg ? "-baseline-only" : ""}${drag ? "-drag" : ""}${retentionDiagnostics ? "-retention-trace" : ""}${directCold ? "-direct-cold" : ""}${engineSuffix}-failure.png`;
      const diagnostic = await page.screenshot({ timeout: 5_000 })
        .then((screenshot) => publishBrowserProof(root, { [failureName]: screenshot }))
        .catch((reason) => String(reason).slice(0, 500));
      console.error("Failure screenshot:", diagnostic);
    }
    throw error;
  } finally {
    try { await browserOwner?.dispose(); }
    finally { await origin.close(); }
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const { pagesRoot, mount, flags } = parseNativeOriginArgsV1(process.argv.slice(2));
  const { directory, ...options } = parseSmokeArgs(flags);
  await smoke(directory, { ...options, pagesRoot, mount });
}
