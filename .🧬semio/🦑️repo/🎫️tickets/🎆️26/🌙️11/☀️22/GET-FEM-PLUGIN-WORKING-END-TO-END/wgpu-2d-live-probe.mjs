import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { chromiumWebGpu } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/browser-webgpu-launch.mjs";

const model = "fem2d-model";
const results = "fem2d-results";
const url = "http://127.0.0.1:6197/?plugin=fem2d";
const observation = { errors: [] };
const browser = await chromium.launch(chromiumWebGpu);
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  page.on("pageerror", error => observation.errors.push(error.message));
  page.context().on("console", message => {
    if (message.type() === "error") observation.errors.push(message.text());
  });
  await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 60_000 });
  const ready = page.locator("[data-semio-os-ready],[data-semio-os-error]").first();
  await ready.waitFor({ state: "attached", timeout: 150_000 });
  observation.beacon = await ready.evaluate(node => ({ ...node.dataset }));
  assert.equal(observation.beacon.semioOsReady, "fem2d");
  const read = () => page.evaluate(async ({ model, results }) => {
    const source = window.semioWgpuIntrospection;
    const timeout = new Promise((_, reject) => setTimeout(() => reject(Error("Renderer introspection timeout")), 5_000));
    const dumps = [source.dumpFrameStats(), source.dumpChrome(), source.dumpStructure(model), source.dumpStructure(results)];
    const parsed = (await Promise.race([Promise.all(dumps), timeout])).map(value => value ? JSON.parse(value) : null);
    const [frame, chrome, modelStructure, resultsStructure] = parsed;
    return { frame, chrome, model: modelStructure, results: resultsStructure };
  }, { model, results });
  const hasScene = structure => structure?.nodes.some(node => node.kind === "componentScene" && node.visible);
  const started = Date.now();
  do {
    observation.state = await read().catch(() => null);
    const current = observation.state;
    if (current?.chrome?.armed && current.frame?.drawCalls > 0 && hasScene(current.model) && hasScene(current.results)) break;
    await page.waitForTimeout(500);
  } while (Date.now() - started < 90_000);
  const { frame, chrome, model: structure, results: result } = observation.state ?? {};
  assert.ok(chrome?.armed && frame?.drawCalls > 0 && hasScene(structure) && hasScene(result), "Both 2D windows must publish visible scenes");
  observation.caption = result.nodes.filter(node => node.visible && node.kind === "text").map(node => node.text);
  assert.ok(observation.caption.some(text => typeof text === "string" && text.length > 0), "Results caption missing");
  const hit = chrome.hits.find(item => item.windowId === model && item.kind === "ComponentScene");
  const scene = structure.nodes.find(node => node.kind === "componentScene" && node.visible);
  const canvas = await page.locator("#semio-wgpu-canvas").boundingBox();
  assert.ok(canvas, "Renderer canvas is missing");
  const [left, top, width, height] = hit?.rect ?? scene.rect;
  const x = hit ? left : canvas.x + left;
  const y = hit ? top : canvas.y + top;
  observation.inputTarget = hit ? "chrome hit" : "visible Model scene";
  const clip = { x: Math.floor(x + width * 0.15), y: Math.floor(y + height * 0.15), width: Math.floor(width * 0.7), height: Math.floor(height * 0.7) };
  const fingerprint = async () => createHash("sha256").update(await page.screenshot({ clip, timeout: 5_000 })).digest("hex");
  await page.mouse.move(x + width / 2, y + height / 2);
  await page.waitForTimeout(250);
  const before = await fingerprint();
  const stable = await fingerprint();
  assert.equal(before, stable, "Model is changing before input");
  await page.mouse.wheel(0, -360);
  let after = before;
  for (let attempt = 0; attempt < 15 && after === before; attempt++) {
    await page.waitForTimeout(250);
    after = await fingerprint();
  }
  observation.wheel = { before, after };
  assert.notEqual(after, before, "Model wheel input must change the rendered scene");
  assert.deepEqual(observation.errors, []);
} catch (error) {
  observation.failure = String(error);
  process.exitCode = 1;
} finally {
  await writeFile(new URL("./🗑️generated/wgpu-2d-live-probe.json", import.meta.url), JSON.stringify(observation, null, 2));
  await browser.close();
}
console.log(JSON.stringify({ beacon: observation.beacon, caption: observation.caption, wheel: observation.wheel, errors: observation.errors, failure: observation.failure }));
