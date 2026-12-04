import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { saveFrameWorkerFaults, watchFrameWorkerFaults } from "./fem-wgpu-worker-faults.mjs";

const distance = (a, b) => Math.hypot(...a.map((v, i) => v - b[i]));
const shift = (point, base) => point.map((v, i) => v - base[i]);
const scaleCheck = (model, before, after, from, to) => {
  const initial = shift(before, model);
  const expected = initial.map(v => v * to / from);
  return { initial, expected, actual: shift(after, model), error: distance(shift(after, model), expected), tolerance: Math.max(1e-8, Math.hypot(...expected) * 1e-5) };
};
function changedPixels(before, after) {
  assert.equal(after.length, before.length);
  let count = 0;
  for (let offset = 0; offset < before.length; offset += 4) {
    if (before.readUInt32LE(offset) !== after.readUInt32LE(offset)) count++;
  }
  return count;
}
if (process.argv.includes("--self-check")) {
  const result = scaleCheck([1, 2, 3], [1.01, 1.98, 3.03], [1.02, 1.96, 3.06], 300, 600);
  assert.ok(result.error < result.tolerance);
  assert.ok(scaleCheck([1, 2, 3], [1.01, 1.98, 3.03], [1.01, 1.98, 3.03], 300, 600).error > result.tolerance);
  const pixels = Buffer.from([8, 6, 4, 255, 0, 0, 0, 255]);
  assert.equal(changedPixels(pixels, Buffer.from(pixels)), 0);
  assert.equal(changedPixels(pixels, Buffer.from([8, 6, 4, 255, 0, 1, 0, 255])), 1);
  assert.deepEqual(scenePixelClip([0, 0, 720, 840], [[0, 44, 300, 796]]), { x: 316, y: 16, width: 388, height: 808 });
  console.log("geometry and pixel comparator positive and negative checks passed");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6125/?plugin=fem3d");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const variant = origin.searchParams.get("plugin") ?? "fem3d";
assert.ok(variant === "fem2d" || variant === "fem3d");
const world = variant === "fem3d";
const compareCanvas = !world && process.env.FEM_WGPU_COMPARE_2D_PIXELS === "1";
const keyboardControl = process.env.FEM_WGPU_KEYBOARD_CONTROL === "1";
const frameTimeout = Number(process.env.FEM_WGPU_FRAME_TIMEOUT_MS ?? 120000);
assert.ok(Number.isInteger(frameTimeout) && frameTimeout > 0 && frameTimeout <= 450000);
const expectedWasmBytes = Number(process.env.FEM_WGPU_EXPECTED_WASM_BYTES ?? 0);
assert.ok(Number.isSafeInteger(expectedWasmBytes) && expectedWasmBytes >= 0);
const expectedWasmSha256 = process.env.FEM_WGPU_EXPECTED_WASM_SHA256;
if (expectedWasmSha256) assert.match(expectedWasmSha256, /^[a-f0-9]{64}$/u);
const expectedGuestSha256 = process.env.FEM_WGPU_EXPECTED_GUEST_SHA256;
if (expectedGuestSha256) assert.match(expectedGuestSha256, /^[a-f0-9]{64}$/u);
const expectedGuestCoreSha256 = process.env.FEM_WGPU_EXPECTED_GUEST_CORE_SHA256;
if (expectedGuestCoreSha256) assert.match(expectedGuestCoreSha256, /^[a-f0-9]{64}$/u);
const guestRoot = "/🔌️plugin-modules/🏗️fem/";
const guestCore = new URL(guestRoot + "semio_hub_fem_component.core.wasm", origin);
const scaleControl = `${variant}-play-results.deformation-scale.control`;
const requirePresentation = process.env.FEM_WGPU_SEMANTIC_ONLY !== "1";
assert.ok(!keyboardControl || expectedGuestSha256 === undefined, "a keyboard control cannot substitute for an issued-guest replay");
const isSolved = node => (!requirePresentation || node.visible === true)
  && (world ? /^Case: dead$/u : /^Converged\s*·.*Residual/u).test(node.text ?? "");
const routes = JSON.parse(await readFile(new URL("./fem-browser-renderer-routes.json", import.meta.url), "utf8"));
const run = process.env.FEM_WGPU_RUN ?? "fem-wgpu-interaction";
assert.match(run, /^[a-z0-9-]+$/u);
const out = new URL(`./🗑️generated/${run}/`, import.meta.url);
await mkdir(out, { recursive: true });
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const started = performance.now();
const evidence = { url: origin.href, requirePresentation, stage: "boot", milestonesMs: {}, introspection: {}, errors: [], failedRequests: [], responses: [], traces: [], observations: {} };
const resultPath = new URL("evidence.json", out);
async function stage(name) {
  evidence.stage = name;
  evidence.milestonesMs[name] = Math.round(performance.now() - started);
  await writeFile(resultPath, JSON.stringify(evidence, null, 2));
}
page.on("pageerror", error => evidence.errors.push(error.message));
page.on("console", message => { if (message.type() === "error") evidence.errors.push(message.text()); });
page.context().on("console", message => {
  const trace = message.text();
  if (trace.startsWith("[TEST] deformation guest ")) {
    const rows = evidence.observations.guestEdits ??= [];
    if (rows.length < 24) {
      rows.push(JSON.parse(trace.slice("[TEST] deformation guest ".length)));
      console.log(trace);
    }
  }
  if (trace.startsWith("[TEST] original frame receipt ")) {
    evidence.observations.originalReceipt = JSON.parse(trace.slice("[TEST] original frame receipt ".length));
  }
  if (!/renderer frame (?:transaction|preparation)|world3d ingest|present stalled/u.test(trace)) return;
  if (evidence.traces.length === 512) evidence.traces.shift();
  evidence.traces.push(trace.slice(0, 2000));
});
page.context().on("requestfailed", request => evidence.failedRequests.push({ url: request.url(), error: request.failure()?.errorText }));
page.context().on("response", response => {
  if (response.status() >= 400 || /wgpu|fem[23]d|plugin-modules\/🏗️fem\//u.test(decodeURI(response.url()))) {
    evidence.responses.push({ url: response.url(), status: response.status(), contentLength: Number(response.headers()["content-length"]) || undefined });
  }
});
async function dump(name, id) {
  const start = performance.now();
  const key = `${evidence.stage}/${name}`;
  try {
    return await page.evaluate(async ({ name, id }) => {
      const raw = await window.semioWgpuIntrospection?.[name]?.(id);
      return raw ? JSON.parse(raw) : null;
    }, { name, id });
  } finally {
    const elapsed = Math.round(performance.now() - start);
    const timing = evidence.introspection[key] ??= { calls: 0, totalMs: 0, longestMs: 0 };
    timing.calls++;
    timing.totalMs += elapsed;
    timing.longestMs = Math.max(timing.longestMs, elapsed);
  }
}
async function until(read, predicate, label, timeout = 90000) {
  const end = Date.now() + timeout;
  let value;
  while (Date.now() < end) {
    const fatal = evidence.errors.find(error => /worker-(?:boot|frame|runtime)-failed/u.test(error));
    if (fatal) throw new Error(fatal);
    value = await read();
    if (predicate(value)) return value;
    await page.waitForTimeout(300);
  }
  throw new Error(`${label}: ${JSON.stringify(value)?.slice(0, 4000)}`);
}
const rectPoint = rect => [rect[0] + rect[2] / 2, rect[1] + rect[3] / 2];
async function clickHit(predicate, label) {
  let prior = "", stable = 0;
  const chrome = await until(() => dump("dumpChrome"), row => {
    const hit = row?.hits?.find(predicate); const signature = hit ? JSON.stringify([hit.controlId, hit.rect]) : "";
    stable = signature && signature === prior ? stable + 1 : 0; prior = signature; return stable >= 2;
  }, `stable ${label}`, frameTimeout);
  const hit = chrome.hits.find(predicate); const point = rectPoint(hit.rect);
  const top = [...chrome.hits].reverse().find(item => { const [x,y,w,h] = item.rect; return point[0] >= x && point[0] < x+w && point[1] >= y && point[1] < y+h; });
  assert.equal(top?.controlId, hit.controlId, `${label} is unobstructed`);
  await page.mouse.click(...point); return hit;
}
async function structures() {
  const chrome = await dump("dumpChrome");
  const ids = [...new Set((chrome?.surfaces ?? []).map(row => row.id).filter(Boolean))];
  const values = await Promise.all(ids.map(async id => ({ id, data: await dump("dumpStructure", id) })));
  return values.flatMap(({ id, data }) => (data?.nodes ?? []).map(node => ({ ...node, windowId: id })));
}
const nodeFor = (nodes, id) => nodes.find(node => node.visible && node.path.includes(`#${id}`) && node.rect?.[2] > 0 && node.rect?.[3] > 0);
const surfaces = mesh => ({ model: mesh?.surfaces?.find(s => /model/iu.test(`${s.surfaceId} ${s.paneId ?? ""}`)), results: mesh?.surfaces?.find(s => /results/iu.test(`${s.surfaceId} ${s.paneId ?? ""}`)) });
function pairs(mesh) {
  const { model, results } = surfaces(mesh); if (!model || !results) return [];
  const bases = new Map(model.instances.filter(x => Array.isArray(x.position)).map(x => [x.id, x.position]));
  return results.instances.filter(x => bases.has(x.id) && Array.isArray(x.position)).map(x => ({ id: x.id, model: bases.get(x.id), results: x.position, distance: distance(x.position, bases.get(x.id)) })).sort((a,b) => b.distance-a.distance);
}
function scenePixelClip(scene, panels) {
  function subtract([left, top, width, height], [x, y, w, h]) {
    const right = left + width, bottom = top + height;
    const a = Math.max(left, x), b = Math.max(top, y);
    const c = Math.min(right, x + w), d = Math.min(bottom, y + h);
    if (a >= c || b >= d) return [[left, top, width, height]];
    return [[left, top, a - left, height], [c, top, right - c, height],
      [a, top, c - a, b - top], [a, d, c - a, bottom - d]].filter(rect => rect[2] > 0 && rect[3] > 0);
  }
  const candidates = panels.reduce((regions, panel) => regions.flatMap(region => subtract(region, panel)), [scene]);
  const largest = candidates.sort((a, b) => b[2] * b[3] - a[2] * a[3])[0];
  assert.ok(largest, "the scene has an uncovered area");
  const [left, top, width, height] = largest;
  const x = Math.ceil(left + 16), y = Math.ceil(top + 16);
  const clip = { x, y, width: Math.floor(left + width - 16) - x, height: Math.floor(top + height - 16) - y };
  assert.ok(clip.width > 0 && clip.height > 0, "the scene has an uncovered pixel aperture");
  return clip;
}
function canvasClips(chrome) {
  const panelIds = new Set(chrome.surfaces.filter(surface => surface.level === "panel").map(surface => surface.id));
  const overlays = chrome.hits.filter(hit => hit.kind === "ScrollRegion" && panelIds.has(hit.windowId)).map(hit => hit.rect);
  return ["model", "results"].map(pane => {
    const hit = chrome.hits.find(item => item.kind === "ComponentScene" && item.windowId === `fem2d-${pane}`);
    assert.ok(hit, `the ${pane} scene has an accepted hit rectangle`);
    return scenePixelClip(hit.rect, overlays);
  });
}
async function stableCanvasPixels(clips, label) {
  await page.mouse.move(1, 1);
  let previous;
  const screenshots = await until(
    async () => {
      const current = [];
      for (const clip of clips) {
        const png = await page.screenshot({ clip, timeout: 8000 });
        current.push({ png, pixels: PNG.sync.read(png).data });
      }
      return current;
    },
    images => {
      const stable = previous && images.every((image, index) => image.pixels.equals(previous[index].pixels));
      previous = images;
      return stable;
    },
    `stable ${label} 2D scene pixels`, frameTimeout,
  );
  await Promise.all(screenshots.map(({ png }, index) => writeFile(new URL(`${label}-${index === 0 ? "model" : "results"}.png`, out), png)));
  return screenshots.map(({ pixels }) => pixels);
}
async function servedWasmSha256(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(90000) });
  assert.equal(response.status, 200);
  const digest = createHash("sha256");
  for await (const bytes of response.body) digest.update(bytes);
  return digest.digest("hex");
}

try {
  await stage("artifact-transfer");
  if (expectedGuestSha256) {
    const receiptUrl = new URL(guestRoot + "🧾️receipt.json", origin);
    const response = await fetch(receiptUrl, { signal: AbortSignal.timeout(30000) });
    assert.equal(response.status, 200);
    const receipt = await response.json();
    assert.equal(receipt.schema, "semio.plugin.component-receipt/v1");
    assert.equal(receipt.pluginId, "fem");
    assert.equal(receipt.wasmSha256, expectedGuestSha256);
    evidence.observations.guestReceipt = receipt;
  }
  if (expectedGuestCoreSha256) {
    evidence.observations.guestCoreSha256 = await servedWasmSha256(guestCore);
    assert.equal(evidence.observations.guestCoreSha256, expectedGuestCoreSha256);
  }
  if (expectedWasmSha256) {
    evidence.observations.rendererWasmSha256 = await servedWasmSha256(new URL(routes.rendererWasm, origin));
    assert.equal(evidence.observations.rendererWasmSha256, expectedWasmSha256);
  }
  await stage("artifacts-verified");
  await watchFrameWorkerFaults(page, true);
  const receiptTrace = process.env.FEM_WGPU_RECEIPT_TRACE === "1";
  const editTrace = process.env.FEM_WGPU_EDIT_GUEST_TRACE === "1";
  if (receiptTrace || editTrace) {
    await page.route(url => decodeURI(url.pathname) === "/🎞️frame-worker.js/🟨️.js", async route => {
      const response = await route.fetch();
      let source = await response.text();
      if (receiptTrace) {
        const anchor = "this.#receiptFailure = original;";
        assert.equal(source.split(anchor).length, 2, "one browser frame receipt refusal site");
        const diagnostic = `console.log("[TEST] original frame receipt " + JSON.stringify({
          operation: String(turn.input.operation), generation: String(turn.input.generation), epoch: String(turn.input.epoch),
          issued: turn.input.grant, spent: receipt.spent, fuel: turn.fuel, workUnitsSpent: receipt.workUnitsSpent,
          state: this.#outputAcknowledgement ? "acknowledgement" : "turn", error: String(original),
        }));`;
        source = source.replace(anchor, diagnostic + anchor);
      }
      if (editTrace) {
        const start = "const runQueuedTurnSerialized = async (instanceId, actorId, events) => {";
        const end = "const runQueuedTurn = async (instanceId";
        const index = source.indexOf(start), boundary = source.indexOf(end, index);
        assert.ok(index >= 0 && boundary > index, "one serialized guest event route");
        const eventTrace = `
          const deformation = events.some(bytes => new TextDecoder().decode(bytes).includes("deformationScale"));
          const scaleEvent = globalThis.semioTestCaptureGuestCommands || deformation;
          const scaleTrace = (phase, details) => {
            if (scaleEvent) console.log("[TEST] deformation guest " + JSON.stringify({ phase, actorId, instanceId, ...details }));
          };
          scaleTrace("received", { events: events.length, deformation });
        `;
        let handler = source.slice(index, boundary).replace(start, start + eventTrace);
        const summary = 'drive.report("command");';
        const fault = "turnOutcomes.push({ instanceId, error });";
        assert.equal(handler.split(summary).length, 2, "one command result boundary");
        assert.equal(handler.split(fault).length, 2, "one command refusal boundary");
        handler = handler.replace(summary, summary + `
          scaleTrace("returned", { revision: route.bodyRevision,
            turns: results.slice(-12).map(row => [row.status, row.commandIngress?.tag, row.deferredEvents]),
            replies: outFrames.map(bytes => new TextDecoder().decode(bytes).replace(/[^ -~]+/g, " ").slice(0, 360)),
          });
        `).replace(fault, 'scaleTrace("refused", { error: String(error) });' + fault);
        source = source.slice(0, index) + handler + source.slice(boundary);
        const invoke = "  const frames = await client.command(encodePackValue(invocation), viewState, dispatch);";
        const returned = "  pendingTurnEffects.delete(instanceId);\n  return result;";
        const from = source.indexOf("async function performInvocation("), to = source.indexOf("function wgpuEphemeralSnapshot", from);
        assert.ok(from >= 0 && to > from, "one shell command bridge");
        let invocationBridge = source.slice(from, to);
        assert.equal(invocationBridge.split(invoke).length, 2, "one shell-to-guest command invocation");
        assert.equal(invocationBridge.split(returned).length, 2, "one guest-to-shell command result");
        invocationBridge = invocationBridge.replace(invoke, `
          const report = (phase, details) => {
            if (globalThis.semioTestCaptureGuestCommands) console.log("[TEST] deformation guest " + JSON.stringify({ phase, instanceId, ...details }));
          };
          const commandId = invocation?.address?.commandId ?? invocation?.address?.command_id ?? null;
          report("invoked", { commandId });
          let frames;
          try { frames = await client.command(encodePackValue(invocation), viewState, dispatch); }
          catch (error) { report("invocation-refused", { commandId, error: String(error) }); throw error; }
        `).replace(returned, `
          report("invocation-returned", { commandId, frames: frames.length, mutations: result.mutations?.length,
            effects: result.requestedEffects?.length, returnedKeys: Object.keys(result) });
          ${returned}
        `);
        source = source.slice(0, from) + invocationBridge + source.slice(to);
      }
      await route.fulfill({ response, body: source });
    });
  }
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 30000 });
  await stage("shell-loaded");
  const ready = page.locator(`html[data-semio-os-ready="${variant}"]`);
  const failed = page.locator(`html[data-semio-os-error="${variant}"]`);
  await until(() => ready.or(failed).count(), count => count > 0, "FEM WGPU startup", 240000);
  assert.equal(await failed.count(), 0, "FEM WGPU reached the browser-ready state");
  await page.locator("canvas#semio-wgpu-canvas").waitFor({ state: "visible", timeout: 30000 });
  await stage("first-frame");
  const readMesh = () => world ? dump("dumpMeshStats") : null;
  const first = await until(async () => ({
    frame: await dump("dumpFrameStats"), chrome: await dump("dumpChrome"), mesh: await readMesh(),
  }), x => {
    if (!world) return x.frame?.drawCalls > 0
      && x.chrome?.generation > 0 && x.chrome.hits.some(hit => hit.kind === "ComponentScene" && hit.windowId?.startsWith("fem2d-"));
    return (!requirePresentation || x.frame?.sceneDraws > 0 && x.frame.sceneInstances > 0
      && x.chrome?.generation > 0 && x.chrome.hits.some(hit => hit.kind === "World3d" && hit.windowId))
      && surfaces(x.mesh).model?.instances?.length > 0 && surfaces(x.mesh).model?.meshes?.length > 0;
  }, "FEM model and requested presentation evidence", frameTimeout);
  evidence.observations.first = first;
  await page.screenshot({ path: fileURLToPath(new URL("first-frame.png", out)), timeout: 8000 }).catch(() => undefined);
  await stage("solve");
  const solved = await until(async () => ({ mesh: await readMesh(), nodes: await structures() }),
    x => (!world || pairs(x.mesh)[0]?.distance > 1e-8) && x.nodes.some(isSolved), "settled FEM result and caption", frameTimeout);
  const initial = world ? pairs(solved.mesh)[0] : undefined;
  evidence.observations.solved = { initial, caption: solved.nodes.filter(isSolved) };
  await stage("open-results-panel");
  let nodes = await structures();
  if (!nodeFor(nodes, scaleControl)) {
    evidence.observations.panelHit = await clickHit(hit => hit.controlId?.includes(`${variant}.panel.results`), "Results panel");
    await stage("results-panel-clicked");
    nodes = await until(structures, value => !!nodeFor(value, scaleControl), "deformation scale input", frameTimeout);
  }
  const field = nodeFor(nodes, scaleControl);
  const from = Number(field.text); assert.ok(Number.isFinite(from) && from > 0, `invalid initial scale ${field.text}`);
  const to = from === 500 ? 600 : 500;
  await stage("edit-scale");
  const prior = await dump("dumpChrome"); const lastSeq = Math.max(0, ...(prior?.actions ?? []).map(x => x.seq));
  const clips = compareCanvas ? canvasClips(prior) : undefined;
  const before = clips ? await stableCanvasPixels(clips, "before-scale") : undefined;
  evidence.observations.fieldHit = await clickHit(hit => hit.kind === "Input" && hit.controlId?.includes(scaleControl), "deformation scale input");
  await stage("scale-input-clicked");
  if (editTrace) {
    const frameWorker = page.workers().find(worker => decodeURI(worker.url()).includes("frame-worker.js"));
    assert.ok(frameWorker, "the current renderer owns the physical edit");
    await frameWorker.evaluate(() => { globalThis.semioTestCaptureGuestCommands = true; });
  }
  await page.keyboard.press(process.platform === "darwin" ? "Meta+A" : "Control+A");
  await page.keyboard.type(String(to));
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  await stage("scale-edit-dispatched");
  const isScaleSubmission = a => a.seq > lastSeq && a.action === "setAnalysisSettings" && a.args?.includes("deformationScale");
  let observedSubmissions = 0;
  const changed = await until(async () => {
    const chrome = await dump("dumpChrome");
    const submission = chrome?.actions?.find(isScaleSubmission);
    if (submission && !evidence.observations.scaleSubmission) {
      evidence.observations.scaleSubmission = submission;
      await stage("scale-action-observed");
      if (expectedGuestCoreSha256 || expectedGuestSha256) assert.equal(submission.controllerId, `s.fem.${variant}@1/*#editor`, "Results edit must target the mounted editor controller");
    }
    return { nodes: await structures(), mesh: await readMesh(), chrome };
  }, x => {
    const value = Number(nodeFor(x.nodes, scaleControl)?.text);
    const action = x.chrome?.actions?.find(isScaleSubmission);
    if (keyboardControl) {
      if (action) observedSubmissions++;
      return observedSubmissions >= 3;
    }
    if (value !== to || !action || !x.nodes.some(isSolved)) return false;
    if (!world) return x.chrome.generation > prior.generation;
    const candidate = pairs(x.mesh).find(p => p.id === initial.id);
    if (!candidate || distance(candidate.model, initial.model) >= 1e-9) return false;
    const check = scaleCheck(candidate.model, initial.results, candidate.results, from, to);
    return check.error <= check.tolerance;
  }, "physical edit, action dispatch and accepted display", frameTimeout);
  const final = initial && pairs(changed.mesh).find(p => p.id === initial.id);
  evidence.observations.edit = { field: field.path, from, to, generation: changed.chrome.generation, actions: changed.chrome.actions.filter(a => a.seq > lastSeq) };
  if (expectedGuestCoreSha256 || expectedGuestSha256 || keyboardControl) {
    const actions = evidence.observations.edit.actions.filter(isScaleSubmission);
    assert.equal(actions.length, 1, "Enter followed by Tab submitted the scale once");
    assert.equal(JSON.parse(actions[0].args).value, to);
  }
  if (final) Object.assign(evidence.observations.edit, { node: initial.id, model: final.model, ...scaleCheck(final.model, initial.results, final.results, from, to) });
  if (clips && before) {
    assert.deepEqual(canvasClips(changed.chrome), clips, "the Model and Results drawing clips stayed fixed");
    const after = await stableCanvasPixels(clips, "after-scale");
    const [model, results] = before.map((pixels, index) => changedPixels(pixels, after[index]));
    evidence.observations.canvasPixelChanges = { clips, model, results };
    assert.equal(model, 0, "the undeformed Model pixels stayed unchanged");
    assert.ok(results > 0, "the Results drawing changed after the deformation scale edit");
  }
  assert.ok(evidence.responses.some(response => response.status === 200 && new URL(response.url).pathname === routes.rendererWasm
    && (!expectedWasmBytes || response.contentLength === expectedWasmBytes)), "the local Rust renderer was fetched");
  if (expectedGuestCoreSha256) {
    assert.ok(evidence.responses.some(response => response.status === 200 && new URL(response.url).pathname === guestCore.pathname),
      "the browser fetched the matched FEM core");
  }
  assert.deepEqual(evidence.failedRequests.filter(request => request.error !== "net::ERR_ABORTED" || new URL(request.url).pathname !== routes.rendererWasm), [], "no required request failed during the interaction");
  assert.deepEqual(evidence.errors, [], "no browser errors during the interaction");
  await stage(keyboardControl ? "keyboard-control-passed" : "passed");
  console.log(JSON.stringify(evidence.observations.edit));
} catch (error) { evidence.failure = String(error); console.error(evidence.failure); process.exitCode = 1; }
finally {
  evidence.observations.workerFaults = await saveFrameWorkerFaults(page, out, "renderer");
  evidence.observations.finalFrame = await dump("dumpFrameStats").catch(() => null);
  evidence.observations.finalChrome = await dump("dumpChrome").catch(() => null);
  evidence.observations.finalMesh = await dump("dumpMeshStats").catch(() => null);
  evidence.observations.finalNodes = await structures().catch(() => []);
  await writeFile(resultPath, JSON.stringify(evidence, null, 2));
  await page.screenshot({ path: fileURLToPath(new URL("frame.png", out)), timeout: 8000 }).catch(() => {});
  await browser.close();
}
