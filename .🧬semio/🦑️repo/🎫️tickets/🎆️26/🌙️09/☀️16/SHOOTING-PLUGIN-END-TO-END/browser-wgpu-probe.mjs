/** 📸️ Verifies Shooting through the browser WGPU canvas and its real accessibility input bridge. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { pixelSized } from "./drawing-features-checks.mjs";
import { installWgpuFrameFaultDiagnostic } from "./wgpu-frame-fault-diagnostic.mjs";

const pngOnly = process.env.SEMIO_WGPU_PROBE_PNG_ONLY === "1";
const roleOnly = process.env.SEMIO_WGPU_PROBE_ROLE_ONLY === "1";
const outputName = pngOnly ? "browser-wgpu-png-only" : roleOnly ? "browser-wgpu-role-only" : "browser-wgpu";
const output = join(import.meta.dir, "🗑️generated", outputName);
await mkdir(output, { recursive: true });
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const launch = {...browserLaunchOptionsV1(), channel: "chromium"};
const angle = process.env.SEMIO_WGPU_ANGLE ?? ({ darwin: "metal", win32: "d3d11" }[process.platform] ?? "vulkan");
const gpuArgs = angle === "swiftshader" ? launch.args : ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle="+angle];
const browser = await chromium.launch({
  ...launch,
  args: gpuArgs,
});
const page = await browser.newPage({ viewport: {width: 1600, height: 1000}, locale: "en-US", acceptDownloads: true });
await installWgpuFrameFaultDiagnostic(page, fault => console.log("Original WGPU frame fault", JSON.stringify(fault)));
const logs = [];
page.on("console", event => {
  const message = event.text();
  logs.push(`${event.type()} ${message}`);
  if (/^\[TRACE\] (?:component close|frame fault recorded|wgpu-shell render begin surface=shooting-view-scene)/u.test(message)) console.log(message);
});
page.on("pageerror", error => logs.push(`pageerror ${error.message}`));
const delivered = [];
page.on("download", item => {
  const name = item.suggestedFilename();
  delivered.push(name);
  console.log(`Browser offered ${name}`);
});
if (!pngOnly) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const mirror = page.locator("#semio-wgpu-accessibility");
const hasSurface = (surface, id) => surface.id?.includes(id) || surface.elementId?.includes(id);
const chrome = () => page.evaluate(async () => {
  const bridge = window.semioWgpuIntrospection;
  const empty = { hits: [], surfaces: [], actions: [] };
  if (!bridge) return empty;
  let timer;
  try {
    const state = await Promise.race([
      bridge.dumpChrome(),
      new Promise(resolve => { timer = setTimeout(() => resolve(null), 5_000); }),
    ]);
    return state === null ? empty : JSON.parse(state);
  } finally {
    clearTimeout(timer);
  }
});
const waitUntil = async (label, check, timeout = 120_000) => {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    const fault = await page.locator("html").getAttribute("data-semio-os-error");
    assert.equal(fault, null, label);
    const actorFault = logs.find(line => line.includes("actor-poll.terminal") || line.includes("does not own action registerBrushMesh"));
    assert.equal(actorFault, undefined, label);
    const result = await check();
    if (result) return result;
    await page.waitForTimeout(300);
  }
  throw new Error(`Timed out waiting for ${label}`);
};
const clickChrome = async (id) => {
  const hit = await waitUntil(id, async () => (await chrome()).hits.find(target => target.controlId === id));
  const [x, y, width, height] = hit.rect;
  await page.mouse.click(x + width / 2, y + height / 2);
};
const activate = async control => {
  await control.waitFor({state: "attached", timeout: 30_000});
  await control.dispatchEvent("click");
};
const named = (role, name) => mirror.getByRole(role, {name, exact: true, includeHidden: true}).first();
const select = async (label, option, value) => {
  const control = named("combobox", label);
  await activate(control);
  await control.and(mirror.locator('[aria-expanded="true"]')).waitFor({state: "attached", timeout: 90_000});
  const choice = named("option", option);
  const key = await choice.getAttribute("data-node-key", {timeout: 30_000});
  assert.ok(key, `${label} has an accessible ${option} action`);
  await activate(choice);
  let retryAfter = Date.now() + 15_000;
  await waitUntil(`${label} to commit as ${value}`, async () => {
    if ((await control.textContent({timeout:2000})).trim() === value) return true;
    if (Date.now() >= retryAfter && !logs.some(line => line.includes("dispatch_normalized_event Accessibility") && line.includes(key)) && await choice.count()) {
      await activate(choice);
      retryAfter = Date.now() + 20_000;
    }
    return false;
  }, 210_000);
  console.log(`Applied ${label}: ${value}`);
};
const openInspector = async () => {
  if (await named("combobox", "Projection").count()) return;
  const panel = mirror.locator('[data-node-key="framework.panel.inspection"]').first();
  if (await panel.count()) {
    await activate(panel);
  } else {
    await clickChrome("framework.panel.inspection");
  }
};
const invoke = async label => {
  const command = named("button", label);
  if (await command.count()) {
    await activate(command);
    return;
  }
  const input = mirror.locator('input[data-node-key="ui.search.input"]');
  if (!await input.count()) {
    const canvas = page.locator("canvas").first();
    await canvas.focus();
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    if (!await input.waitFor({state: "attached", timeout: 18_000}).then(() => true, () => false)) {
      await clickChrome("framework.category.command");
      await clickChrome("command.category.transfer");
      await activate(command);
      return;
    }
  }
  await input.fill(label, {force: true});
  await activate(named("option", label));
  await input.waitFor({state: "detached", timeout: 90_000});
};
const download = async (command, filename, localName = filename) => {
  const received = page.waitForEvent("download", {predicate: item => item.suggestedFilename() === filename, timeout: 180_000});
  const failure = mirror.locator('[data-node-key="shell.icon-export.progress"][aria-label^="Export failed"]');
  const error = page.locator("html[data-semio-os-error]");
  const resultOrFault = [received, error.waitFor({state: "attached", timeout: 180_000}).then(async () => {
    throw new Error(await error.getAttribute("data-semio-os-error") ?? `${command} lost its renderer`);
  })];
  if (command.startsWith("Export")) resultOrFault.push(failure.waitFor({state: "attached", timeout: 180_000}).then(async () => {
    throw new Error(await failure.getAttribute("aria-label") ?? `${command} failed`);
  }));
  const completed = Promise.race(resultOrFault);
  const [result] = await Promise.all([
    completed,
    invoke(command),
  ]);
  const path = join(output, localName);
  await result.saveAs(path);
  console.log(`Downloaded ${command}: ${filename}`);
  return readFile(path);
};
const fillColor = "#ce17c5";
const targetRgb = [206, 23, 197];
const countFill = async pixels => {
  const rgba = await sharp(pixels).ensureAlpha().raw().toBuffer();
  let count = 0;
  for (let index = 0; index < rgba.length; index += 4) {
    if (rgba[index + 3] >= 240 && targetRgb.every((channel, offset) => Math.abs(rgba[index + offset] - channel) <= 18)) count++;
  }
  return count;
};
const verifyBatchPng = async document => {
  const pngShot = document.shots.find(item => item.format === "png");
  assert.ok(pngShot, "the example has a PNG shot");
  const beginning = delivered.length;
  const png = await download("Export All Shots", `${pngShot.label}.png`);
  const batch = delivered.slice(beginning);
  assert.deepEqual(batch, document.shots.map(shot => `${shot.label}.${shot.format}`), "all batch files arrive in document order");
  const pngMetadata = await sharp(png).metadata();
  assert.equal(pngMetadata.format, "png");
  assert.equal(pngMetadata.width, pngShot.width);
  assert.equal(pngMetadata.height, pngShot.height);
  const rgba = await sharp(png).ensureAlpha().raw().toBuffer();
  const colors = new Set();
  let foreground = 0;
  for (let offset = 0; offset < rgba.length; offset += 4) {
    if (rgba[offset + 3] > 0) foreground++;
    if (rgba[offset + 3] === 255) colors.add(rgba.readUIntBE(offset, 3));
  }
  assert.ok(colors.size > 1, "the downloaded PNG contains rendered colors");
  assert.ok(foreground > 100 && foreground < pngShot.width * pngShot.height, "the downloaded PNG contains model pixels and a transparent background");
  return {
    batch, pngShot: pngShot.id, pngBytes: png.length, pngWidth: pngMetadata.width,
    pngHeight: pngMetadata.height, pngColors: colors.size, pngForegroundPixels: foreground,
  };
};
const frameStats = () => page.evaluate(async () => {
  const bridge = window.semioWgpuIntrospection;
  if (!bridge) return null;
  let timer;
  try {
    const raw = await Promise.race([
      bridge.dumpFrameStats(),
      new Promise(resolve => { timer = setTimeout(() => resolve(null), 2_500); }),
    ]);
    return raw === null ? null : JSON.parse(raw);
  } finally {
    clearTimeout(timer);
  }
});
const verifyRolePresentation = async () => {
  await clickChrome("playground.navbar.roles.viewer");
  let nextSample = Date.now() + 15_000;
  const viewer = await waitUntil("Shooting Viewer scene", async () => {
    const {surfaces} = await chrome();
    const surface = surfaces.find(surface => hasSurface(surface, "shooting-view-scene"));
    if (!surface && Date.now() >= nextSample) {
      nextSample = Date.now() + 15_000;
      const stats = await frameStats();
      const last = stats?.frameLatency?.recentPhases.filter(phase => phase.authority.domain === "rendererFrame").at(-1);
      console.log("Viewer presentation pending", JSON.stringify({
        surfaces: surfaces.map(surface => surface.id),
        generation: last?.authority.generation,
        stage: last?.stage,
        observations: last?.observationCount,
      }));
    }
    return surface;
  }, 300_000);
  console.log(`Shooting Viewer presented ${viewer.id}`);
  const viewerFrame = await waitUntil("geometry in the Shooting Viewer", async () => {
    const stats = await frameStats();
    return stats?.windowIds?.includes(viewer.id) && stats.sceneInstances > 0 ? stats : null;
  }, 180_000);
  console.log(`Shooting Viewer drew ${viewerFrame.sceneInstances} model instances`);
  await clickChrome("playground.navbar.roles.editor");
  await waitUntil("Shooting returned to Editor", async () => {
    const {surfaces} = await chrome();
    return surfaces.some(surface => hasSurface(surface, "shooting-icon"))
      && !surfaces.some(surface => hasSurface(surface, "shooting-view-scene"));
  }, 300_000);
  console.log("Shooting Editor presented after the Viewer");
  return {viewer: viewer.id, viewerInstances: viewerFrame.sceneInstances};
};

const run = async () => {
  const url = new URL(process.env.SEMIO_WGPU_PROBE_URL ?? "http://127.0.0.1:6119/");
  url.searchParams.set("plugin", "shooting");
  url.searchParams.set("example", "hexagonal-cut-concrete-forest-left");
  await page.goto(url.href, {waitUntil: "domcontentloaded"});
  const boot = await page.waitForFunction(() => {
    const html = document.documentElement;
    const ready = html.getAttribute("data-semio-os-ready");
    const fault = html.getAttribute("data-semio-os-error");
    return ready !== null || fault !== null ? { ready, fault } : null;
  }, undefined, {timeout: 180_000});
  const {ready, fault} = await boot.jsonValue();
  assert.equal(fault, null, `Shooting boot reported ${fault}`);
  assert.equal(ready, "shooting", "Shooting reaches the ready beacon");
  console.log(`Shooting ready at ${url.origin}`);
  const skip = page.getByRole("button", {name: "Skip", exact: true}).first();
  if (await skip.count() && await skip.isVisible()) await skip.click();
  if (!pngOnly) await waitUntil("Shooting icon surface", async () => (await chrome()).surfaces.some(surface => hasSurface(surface, "shooting-icon")));
  if (roleOnly) {
    const {viewer, viewerInstances} = await verifyRolePresentation();
    await writeFile(join(output, "report.json"), JSON.stringify({viewer, viewerInstances, roundTrip: true}, null, 2));
    return;
  }
  const canvas = page.locator("canvas").first();
  const initial = JSON.parse(await download("Save Download", "shooting.shooting.ops", "initial.shooting.ops"));
  const assetUrl = initial.assets.find(asset => asset.id === initial.activeAssetId)?.url;
  assert.ok(assetUrl, "the current example has a selected bundled asset");
  const assetPath = decodeURI(new URL(assetUrl, url).pathname);
  assert.ok(assetPath.endsWith("/🧊️hexagonal-cut-concrete-forest-left.glb"), assetPath);
  const logsBundledAsset = line => line.includes(assetPath) || line.includes(encodeURI(assetPath));
  if (pngOnly) {
    await writeFile(join(output, "report.json"), JSON.stringify(await verifyBatchPng(initial), null, 2));
    return;
  }
  const baseline = await countFill(await canvas.screenshot());
  await openInspector();
  await select("Projection", "Orthographic", "orthographic");
  await select("Framing", "Fit model", "fit");
  await select("Hidden lines", "On", "true");
  const color = named("textbox", "Fill color (empty for material)");
  await color.fill(fillColor, {force: true});
  await color.blur();
  await waitUntil("fill color action", async () => (await chrome()).actions.some(action => action.action === "patchShots" && action.args.includes(fillColor)));
  await clickChrome("framework.panel.inspection");
  await named("combobox", "Projection").waitFor({state: "detached", timeout: 90_000});
  const saved = JSON.parse(await download("Save Download", "shooting.shooting.ops", "styled.shooting.ops"));
  const shot = saved.shots.find(item => item.id === saved.activeShotId);
  assert.equal(shot.id, initial.activeShotId, "editing keeps the selected shot");
  assert.equal(shot.drawing.fillColor, fillColor);
  assert.equal(shot.drawing.hiddenLines, true);
  assert.equal(shot.autoFit, true);
  assert.equal(saved.savedCameras.find(camera => camera.id === shot.cameraId)?.camera.projection, "orthographic");
  const svg = await download("Export Active Shot", `${shot.label}.svg`);
  assert.match(svg.toString("utf8"), /id="hidden-lines"/u);
  const raster = Buffer.from(pixelSized(svg.toString("utf8")));
  assert.equal((await sharp(raster).metadata()).width, shot.width);
  assert.ok(await countFill(await sharp(raster).png().toBuffer()) > 100, "download uses the same fill");
  assert.ok(!logs.some(line => /^(?:pageerror |error wgpu renderer fault:)/u.test(line)), "no uncaught page or renderer faults");
  assert.ok(logs.some(line => line.includes("asset ready kind=Glb") && logsBundledAsset(line)), "the bundled model finishes decoding");
  assert.ok(!logs.some(line => line.includes("asset refused:") && logsBundledAsset(line)), "the bundled model has no WGPU decode refusals");
  assert.ok(!(await chrome()).actions.some(action => action.action === "registerBrushMesh"), "Shooting does not receive brush uploads");
  const report = {
    baseline, shot: shot.id, camera: shot.cameraId,
    svgBytes: svg.length, width: shot.width, height: shot.height
  };
  await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2));
  const filled = await waitUntil("styled SVG ink in a presented WGPU canvas frame", async () => {
    const count = await countFill(await canvas.screenshot());
    return count > baseline + 100 ? count : null;
  });
  console.log(`Presented SVG fill: ${filled} pixels`);
  const {viewer, viewerInstances} = await verifyRolePresentation();
  const snapshot = JSON.parse(await download("Save Download", "shooting.shooting.ops", "roundtrip.shooting.ops"));
  assert.deepEqual(snapshot, saved, "Editor → Viewer → Editor preserves the Shooting document");
  console.log("Editor → Viewer → Editor preserved the Shooting document");
  const replay = {...report, filled, viewer, viewerInstances, roundTrip: true};
  await writeFile(join(output, "report.json"), JSON.stringify(replay, null, 2));
  const pngReport = await verifyBatchPng(snapshot);
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  await writeFile(join(output, "report.json"), JSON.stringify({...replay, ...pngReport}, null, 2));
};

try {
  await run();
} finally {
  await writeFile(join(output, "console.txt"), logs.join("\n"));
  const browserState = await page.evaluate(async () => {
    const bridge = window.semioWgpuIntrospection;
    const probe = pending => Promise.race([
      pending ?? Promise.resolve(null),
      new Promise(resolve => setTimeout(() => resolve(null), 1200))
    ]).catch(() => null);
    const [chrome, frameStats] = await Promise.all([probe(bridge?.dumpChrome()), probe(bridge?.dumpFrameStats())]);
    return {
      fault: document.documentElement.getAttribute("data-semio-os-error"), chrome, frameStats,
      accessibility: [...document.querySelectorAll('#semio-wgpu-accessibility [data-node-key]')].slice(0,200).map(element => ({
        tag: element.tagName, key: element.getAttribute("data-node-key"), role: element.getAttribute("role"),
        label: element.getAttribute("aria-label"), text: element.textContent?.trim().slice(0,120)
      }))
    };
  }).catch(() => null);
  if (browserState) await writeFile(join(output, "browser-state.json"), JSON.stringify(browserState,null,2));

  await page.screenshot({path: join(output, "final.png")}).catch(() => {});
  await browser.close();
}
