import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["3d"], url: process.argv[2] ?? APPS["3d"].url };
const editTimeoutMs = Number(process.env.FEM_DEFORMATION_EDIT_TIMEOUT_MS ?? 35000);
assert.ok(Number.isInteger(editTimeoutMs) && editTimeoutMs > 0 && editTimeoutMs <= 180000);
const bootTimeoutMs = Number(process.env.FEM_REACT_BOOT_TIMEOUT_MS ?? 180000);
assert.ok(Number.isInteger(bootTimeoutMs) && bootTimeoutMs > 0 && bootTimeoutMs <= 180000);
const useWebGpu = process.env.FEM_BROWSER_WEBGPU === "1";
const out = fileURLToPath(new URL(`./🗑️generated/fem-deformation-geometry-${new URL(app.url).port}${useWebGpu ? "-webgpu" : ""}`, import.meta.url));
const browser = await chromium.launch(useWebGpu ? chromiumWebGpu : {});
const ctx = new Ctx(app, browser, { out, shots: out });
const failedRequests = [];
const refusedResponses = [];
try {
  await ctx.init();
  ctx.page.on("requestfailed", request => failedRequests.push({ url: request.url(), error: request.failure()?.errorText }));
  ctx.page.on("response", response => {
    if (response.status() >= 400) refusedResponses.push({ url: response.url(), status: response.status() });
  });
  await ctx.boot(bootTimeoutMs);
  await ctx.panel("Results", true);
  const sceneNodes = async () => {
    const surfaces = await ctx.page.locator(".semio-world-3d-host[data-instances-json]").evaluateAll(elements => elements.map(element => ({
      id: element.dataset.surfaceId,
      nodes: JSON.parse(element.dataset.instancesJson).filter(instance => instance.interactionGranularityId === "node" && Array.isArray(instance.position)),
    })));
    const pane = kind => surfaces.find(surface => surface.id?.includes(kind));
    const model = pane("model");
    const results = pane("results");
    assert.ok(model?.nodes.length && results?.nodes.length, JSON.stringify(surfaces.map(surface => ({ id: surface.id, nodeCount: surface.nodes.length }))));
    return {
      model: new Map(model.nodes.map(node => [node.id, node])),
      results: new Map(results.nodes.map(node => [node.id, node])),
    };
  };
  const initial = await sceneNodes();
  const displacement = (position, base) => position.map((coordinate, axis) => coordinate - base[axis]);
  const magnitude = vector => Math.hypot(...vector);
  const candidates = Array.from(initial.results.values()).filter(node => initial.model.has(node.id)).map(node => {
    const model = initial.model.get(node.id).position;
    const shift = displacement(node.position, model);
    return { id: node.id, label: node.label, model, shift, distance: magnitude(shift) };
  }).sort((left, right) => right.distance - left.distance);
  const candidate = candidates[0];
  assert.ok(candidate?.distance > 1e-8, "at least one structural node has nonzero displayed deformation");
  const field = ctx.page.getByRole("spinbutton", { name: "Deformation Scale", exact: true }).first();
  const initialScale = Number(await field.inputValue());
  assert.ok(initialScale > 0, "positive initial display scale");
  const targetScale = initialScale === 500 ? 600 : 500;
  const expectedShift = candidate.shift.map(component => component * targetScale / initialScale);
  const tolerance = Math.max(1e-8, magnitude(expectedShift) * 1e-5);
  await field.fill(String(targetScale));
  await field.press("Enter");
  const measure = async () => {
    const scenes = await sceneNodes();
    const model = scenes.model.get(candidate.id)?.position;
    const updated = scenes.results.get(candidate.id)?.position;
    if (!model || !updated) return undefined;
    const shift = displacement(updated, model);
    return { model, shift, error: magnitude(displacement(shift, expectedShift)) };
  };
  const matchedAt = await ctx.until(async () => (await measure())?.error <= tolerance, editTimeoutMs, 300);
  const result = await measure();
  console.log(JSON.stringify({ node: candidate.label, initialScale, targetScale, initialShift: candidate.shift, expectedShift, result, matchedAt, caption: await ctx.caption() }, null, 2));
  assert.deepEqual(result?.model, candidate.model, "a display edit preserves the Model pane geometry");
  assert.ok(matchedAt >= 0, "the Results displacement vector scales with the displayed factor");
  assert.ok(await ctx.solved(30000) >= 0, "the same static result settles automatically");
} catch (error) {
  await mkdir(out, { recursive: true });
  const evidence = { origin: app.url, failure: String(error), browser: ctx.consoleSince(0),
    logs: ctx.logs.slice(-24), failedRequests: failedRequests.slice(-40), refusedResponses: refusedResponses.slice(-40), page: await ctx.text().then(text => text.slice(0, 1000)).catch(() => "") };
  await writeFile(out + "/startup-failure.json", JSON.stringify(evidence, null, 2));
  throw error;
} finally {
  await browser.close();
}
