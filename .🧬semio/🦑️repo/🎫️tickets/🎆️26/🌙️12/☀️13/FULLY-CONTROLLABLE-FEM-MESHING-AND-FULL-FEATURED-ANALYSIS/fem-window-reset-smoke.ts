import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if (!address || !["2d", "3d"].includes(dimension)) throw Error("Pass the dimension and isolated candidate URL");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port) throw Error("Use a local developer origin");
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function componentDigest() {
  const response = await fetch(receiptUrl);
  const identity = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(identity.wasmSha256)) throw Error("The origin has no published component receipt");
  return identity.wasmSha256;
}
const wasmSha256 = await componentDigest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("The origin is serving an unexpected component");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { activateGuestTrace, writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const app = APPS[dimension];
const out = join(import.meta.dir, "🗑️generated", "window-reset-" + dimension + "-" + url.port + (process.argv.includes("--pan") ? "-pan" : ""));
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...app, url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const cameraEvidence: Record<string, unknown> = {};
function installViewMatrixTrace() {
  const values = new WeakMap(), names = new WeakMap();
  globalThis.__femReadViewMatrices = canvas => values.get(canvas);
  for (const prototype of [globalThis.WebGLRenderingContext?.prototype, globalThis.WebGL2RenderingContext?.prototype]) {
    if (!prototype) continue;
    const getLocation = prototype.getUniformLocation;
    prototype.getUniformLocation = function (program, name) {
      const location = getLocation.call(this, program, name);
      if (location && (name === "viewMatrix" || name === "projectionMatrix")) names.set(location, name);
      return location;
    };
    const update = prototype.uniformMatrix4fv;
    prototype.uniformMatrix4fv = function (location, transpose, data, ...rest) {
      const name = names.get(location);
      if (name && data?.length >= 16) {
        const sample = values.get(this.canvas) ?? {};
        sample[name] = Array.from(data.subarray ? data.subarray(0, 16) : data.slice(0, 16));
        values.set(this.canvas, sample);
      }
      return update.call(this, location, transpose, data, ...rest);
    };
  }
}
const canvas = () => ctx.modelPanel().locator("canvas").first();
async function publishedCamera() {
  if (dimension === "3d") return canvas().evaluate(element => {
    const world = element.closest("[data-camera-json]");
    const camera = world?.getAttribute("data-camera-json");
    return camera ? JSON.parse(camera) : null;
  });
  return canvas().evaluate((element, dimension) => {
    const key = Object.keys(element).find(name => name.startsWith("__reactFiber$"));
    if (!key) return null;
    const branch = element[key];
    let root = branch;
    while (root.return) root = root.return;
    const current = root.stateNode?.current === root ? branch : branch.alternate;
    for (let fiber = current; fiber; fiber = fiber.return) {
      const node = fiber.memoizedProps?.node;
      if (dimension === "3d" && node?.world3d) return { camera: JSON.parse(node.world3d.cameraJson ?? "{}"), surfaceId: node.surfaceId };
      if (dimension === "2d" && node?.canvas2d) { const { cameraX, cameraY, zoom } = node.canvas2d; return { cameraX, cameraY, zoom, surfaceId: node.surfaceId }; }
    }
    return null;
  }, dimension);
}
async function readPose() {
  if (dimension === "2d") return canvas().evaluate(element => element.toDataURL());
  const matrices = await canvas().evaluate(element => globalThis.__femReadViewMatrices?.(element) ?? null);
  if (!matrices?.viewMatrix || !matrices.projectionMatrix) throw Error("No rendered camera matrices");
  return JSON.stringify([matrices.viewMatrix, matrices.projectionMatrix].map(values => values.map(value => Math.round(value * 1e6))));
}
async function settlePose() {
  let previous = await readPose();
  for (let poll = 0; poll < 12; poll++) {
    await ctx.page.waitForTimeout(140);
    const current = await readPose();
    if (previous === current) return current;
    previous = current;
  }
  return previous;
}

try {
  await ctx.init();
  if (dimension === "3d") await ctx.page.addInitScript(installViewMatrixTrace);
  if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(ctx.page);
  await ctx.boot(90_000);
  await ctx.toSummary();
  const live = await ctx.refId("Load Cases", 1);
  await ctx.panel("Results", true);
  const dropdown = ctx.page.getByRole("combobox", { name: "Source", exact: true });
  const source = async () => (await dropdown.textContent({ timeout: 5000 }))?.trim();
  if (!await dropdown.count()) { await ctx.btn("Results").first().click(); }
  await dropdown.waitFor({ state: "visible", timeout: 15000 });
  const baseline = await source();
  const result = await ctx.runAction("setResultDisplay", { sourceId: live }, { win: "results", verify: { post: async () => (await source()) !== baseline }, timeout: 60000 });
  if (!result.pass) throw Error(result.observed);
  const beforeModelReset = await source();
  const count = JSON.stringify(await ctx.counts());
  await ctx.panel("Results", true);
  await ctx.page.mouse.move(1200, 900);
  const pose = await settlePose();
  const initialCamera = JSON.stringify(await publishedCamera());
  cameraEvidence.initial = initialCamera; cameraEvidence.initialPose = dimension === "3d" ? pose : undefined;
  if (initialCamera === "null") throw Error("No published model camera");
  const clip = app.modelClip;
  const x = Math.round(clip.x + clip.width * 0.75);
  const y = clip.y + 120;
  if (dimension === "3d" && !process.argv.includes("--pan")) {
    await ctx.page.mouse.click(x, y);
    const picked = await ctx.selectRow(app.rows.node, { group: "Nodes" });
    if (!picked.ok) throw Error(picked.why ?? "The frame target did not select");
    await ctx.inspTree().locator('[id*=".actions.focus"]').first().click();
    if (await ctx.until(async () => await readPose() !== pose, 15000, 120) < 0) throw Error("Focus did not reach the Model canvas");
    if (!await ctx.toSummary()) throw Error("Could not clear the frame target selection");
  } else {
    await ctx.drag(x, y, x + 60, y + 50, { n: 8, dt: 100, button: "middle" });
  }
  await ctx.page.mouse.move(1200, 900);
  const moved = await settlePose();
  if (moved === pose) throw Error("The Model camera did not move");
  if (await ctx.until(async () => JSON.stringify(await publishedCamera()) !== initialCamera, 12000, 120) < 0) throw Error("The Model gesture never published its new camera");
  cameraEvidence.moved = await publishedCamera(); cameraEvidence.movedPose = dimension === "3d" ? moved : undefined;
  const modelReset = await ctx.runAction("resetWindowSettings", {}, { win: "model" });
  if (!modelReset.pass) throw Error(modelReset.observed);
  await ctx.page.keyboard.press("Escape");
  await ctx.page.mouse.move(1200, 900);
  if (await ctx.until(async () => (await readPose()) === pose, 15_000, 120) < 0) { cameraEvidence.reset = await publishedCamera(); cameraEvidence.resetPose = dimension === "3d" ? await readPose() : undefined; throw Error("Model reset did not restore the initial pose"); }
  await ctx.panel("Results", true);
  if ((await source()) !== beforeModelReset) throw Error("Model reset changed Results");
  steps.push("Model camera restored, Results source retained");
  const reset = ctx.page.locator('[id*="fem' + dimension + '-play-results.reset"]');
  await reset.first().click();
  if (await ctx.until(async () => (await source()) === baseline, 15_000, 120) < 0) throw Error("Results source did not return to its initial setting");
  if ((await settlePose()) !== pose) throw Error("Results reset changed the Model camera");
  if (JSON.stringify(await ctx.counts()) !== count) throw Error("Window reset changed the document roster");
  steps.push("Results source restored, Model pose and document roster retained");
  if (await componentDigest() !== wasmSha256) throw Error("The component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" → "));
} catch (error) {
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, error: String(error), steps, cameraEvidence, camera: await publishedCamera().catch(() => null), logs: ctx.logs.filter(entry => /setCamera|camera|fault|error/i.test(entry.text)).slice(-40), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("window-reset-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
