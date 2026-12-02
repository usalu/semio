import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { saveFrameWorkerFaults, watchFrameWorkerFaults } from "./fem-wgpu-worker-faults.mjs";

const distance = (a, b) => Math.hypot(...a.map((v, i) => v - b[i]));
const shift = (point, base) => point.map((v, i) => v - base[i]);
const scaleCheck = (model, before, after, from, to) => {
  const initial = shift(before, model);
  const expected = initial.map(v => v * to / from);
  return { initial, expected, actual: shift(after, model), error: distance(shift(after, model), expected), tolerance: Math.max(1e-8, Math.hypot(...expected) * 1e-5) };
};
if (process.argv.includes("--self-check")) {
  const result = scaleCheck([1, 2, 3], [1.01, 1.98, 3.03], [1.02, 1.96, 3.06], 300, 600);
  assert.ok(result.error < result.tolerance);
  assert.ok(scaleCheck([1, 2, 3], [1.01, 1.98, 3.03], [1.01, 1.98, 3.03], 300, 600).error > result.tolerance);
  console.log("geometry comparator positive and negative checks passed");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6125/?plugin=fem3d");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const variant = origin.searchParams.get("plugin") ?? "fem3d";
assert.ok(variant === "fem2d" || variant === "fem3d");
const world = variant === "fem3d";
const frameTimeout = Number(process.env.FEM_WGPU_FRAME_TIMEOUT_MS ?? 120000);
assert.ok(Number.isInteger(frameTimeout) && frameTimeout > 0 && frameTimeout <= 450000);
const expectedWasmBytes = Number(process.env.FEM_WGPU_EXPECTED_WASM_BYTES ?? 0);
assert.ok(Number.isSafeInteger(expectedWasmBytes) && expectedWasmBytes >= 0);
const scaleControl = `${variant}-play-results.deformation-scale.control`;
const isSolved = node => (world ? /^Case: dead$/u : /^Converged\s*·.*Residual/u).test(node.text ?? "");
const routes = JSON.parse(await readFile(new URL("./fem-browser-renderer-routes.json", import.meta.url), "utf8"));
const requirePresentation = process.env.FEM_WGPU_SEMANTIC_ONLY !== "1";
const run = process.env.FEM_WGPU_RUN ?? "fem-wgpu-interaction";
assert.match(run, /^[a-z0-9-]+$/u);
const out = new URL(`./🗑️generated/${run}/`, import.meta.url);
await mkdir(out, { recursive: true });
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const started = performance.now();
const evidence = { url: origin.href, requirePresentation, stage: "boot", milestonesMs: {}, errors: [], failedRequests: [], responses: [], observations: {} };
const resultPath = new URL("evidence.json", out);
async function stage(name) {
  evidence.stage = name;
  evidence.milestonesMs[name] = Math.round(performance.now() - started);
  await writeFile(resultPath, JSON.stringify(evidence, null, 2));
}
page.on("pageerror", error => evidence.errors.push(error.message));
page.on("console", message => { if (message.type() === "error") evidence.errors.push(message.text()); });
page.context().on("requestfailed", request => evidence.failedRequests.push({ url: request.url(), error: request.failure()?.errorText }));
page.context().on("response", response => {
  if (response.status() >= 400 || /wgpu|fem[23]d/u.test(decodeURI(response.url()))) {
    evidence.responses.push({ url: response.url(), status: response.status(), contentLength: Number(response.headers()["content-length"]) || undefined });
  }
});
const dump = (name, id) => page.evaluate(async ({ name, id }) => {
  const raw = await window.semioWgpuIntrospection?.[name]?.(id);
  return raw ? JSON.parse(raw) : null;
}, { name, id });
async function until(read, predicate, label, timeout = 90000) {
  const end = Date.now() + timeout;
  let value;
  while (Date.now() < end) {
    const fatal = evidence.errors.find(error => /worker-(?:frame|runtime)-failed/u.test(error));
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
  }, `stable ${label}`, 30000);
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
try {
  await watchFrameWorkerFaults(page, true);
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 30000 });
  const ready = page.locator(`html[data-semio-os-ready="${variant}"]`);
  const failed = page.locator(`html[data-semio-os-error="${variant}"]`);
  await ready.or(failed).waitFor({ state: "attached", timeout: 240000 });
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
  evidence.observations.fieldHit = await clickHit(hit => hit.kind === "Input" && hit.controlId?.includes(scaleControl), "deformation scale input");
  await page.keyboard.press(process.platform === "darwin" ? "Meta+A" : "Control+A");
  await page.keyboard.type(String(to));
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  const changed = await until(async () => ({ nodes: await structures(), mesh: await readMesh(), chrome: await dump("dumpChrome") }), x => {
    const value = Number(nodeFor(x.nodes, scaleControl)?.text);
    const action = x.chrome?.actions?.find(a => a.seq > lastSeq && a.action === "setAnalysisSettings" && a.args?.includes("deformationScale"));
    if (value !== to || !action || !x.nodes.some(isSolved)) return false;
    if (!world) return x.chrome.generation > prior.generation;
    const candidate = pairs(x.mesh).find(p => p.id === initial.id);
    if (!candidate || distance(candidate.model, initial.model) >= 1e-9) return false;
    const check = scaleCheck(candidate.model, initial.results, candidate.results, from, to);
    return check.error <= check.tolerance;
  }, "physical edit, action dispatch and accepted display", frameTimeout);
  const final = initial && pairs(changed.mesh).find(p => p.id === initial.id);
  evidence.observations.edit = { field: field.path, from, to, generation: changed.chrome.generation, actions: changed.chrome.actions.filter(a => a.seq > lastSeq) };
  if (final) Object.assign(evidence.observations.edit, { node: initial.id, model: final.model, ...scaleCheck(final.model, initial.results, final.results, from, to) });
  assert.ok(evidence.responses.some(response => response.status === 200 && new URL(response.url).pathname === routes.rendererWasm
    && (!expectedWasmBytes || response.contentLength === expectedWasmBytes)), "the local Rust renderer was fetched");
  assert.deepEqual(evidence.failedRequests.filter(request => request.error !== "net::ERR_ABORTED" || new URL(request.url).pathname !== routes.rendererWasm), [], "no required request failed during the interaction");
  assert.deepEqual(evidence.errors, [], "no browser errors during the interaction");
  await stage("passed");
  console.log(JSON.stringify(evidence.observations.edit));
} catch (error) { evidence.failure = String(error); process.exitCode = 1; }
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
