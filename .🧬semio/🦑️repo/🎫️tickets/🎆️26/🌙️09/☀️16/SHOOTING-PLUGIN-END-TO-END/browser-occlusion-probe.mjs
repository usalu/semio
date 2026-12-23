/** 📸️ Replays Shooting import, camera controls, SVG export and visible, hidden and outline layer toggles in Chromium. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const wgpu = process.env.SEMIO_OCCLUSION_RENDERER === "wgpu";
const fixture = process.env.SEMIO_OCCLUSION_GLB ?? join(import.meta.dir, "🗑️generated", "occlusion", "mesh.glb");
const caseName = basename(fixture, ".glb");
const certified = caseName === "playbook-certified-preview";
const perspective = caseName === "perspective";
assert.ok(certified || ["mesh", "brep", "depth", "large", "perspective", "reflected"].includes(caseName), "known projection input");
const isBrep = caseName === "brep" || caseName === "large";
const neutral = certified ? undefined : JSON.parse(readFileSync(join(findWorkspaceRoot(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/📤️svg-export/🔣️.json"), "utf8")).projectionCases[caseName === "large" ? "brep" : caseName];
const output = join(import.meta.dir, "🗑️generated", "occlusion-replay", wgpu ? "wgpu" : "react", caseName);
mkdirSync(output, { recursive: true });

const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium", downloadsPath: output });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, acceptDownloads: true, locale: "en-US" });
const logs = [];
page.on("console", event => logs.push(event.type() + " " + event.text()));
page.on("pageerror", error => logs.push("pageerror " + error.message));

const mirror = page.locator("#semio-wgpu-accessibility");
const named = (role, label) => (wgpu ? mirror : page).getByRole(role, { name: label, exact: true, includeHidden: wgpu }).first();
const activate = control => wgpu ? control.dispatchEvent("click") : control.click();
const clickChrome = async id => {
  const wait = await page.waitForFunction(async id => {
    const bridge = window.semioWgpuIntrospection;
    if (!bridge) return false;
    return JSON.parse(await bridge.dumpChrome()).hits.find(target => target.controlId === id)?.rect ?? false;
  }, id, { timeout: 90000 });
  const [x, y, width, height] = await wait.jsonValue();
  await page.mouse.click(x + width / 2, y + height / 2);
};
const invoke = async (label, { trusted = false } = {}) => {
  const button = named("button", label);
  if (await button.count() && !(wgpu && trusted)) {
    await activate(button);
    return;
  }
  const input = wgpu ? mirror.locator('input[data-node-key="ui.search.input"]') : page.locator("[role='dialog'] [data-slot='command-input']").first();
  if (!await input.count() || !wgpu && !await input.isVisible()) {
    if (wgpu) await page.locator("canvas").first().focus();
    else await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  }
  await input.fill(label, { force: wgpu });
  const result = wgpu ? named("option", label) : page.getByText(label, { exact: true }).last();
  if (wgpu && trusted) {
    const id = await result.getAttribute("data-node-key", { timeout: 90000 });
    assert.match(id ?? "", /^ui\.search\.item\.\d+$/, "the named action has a retained pointer hit");
    await clickChrome(id);
  } else {
    await activate(result);
  }
};
const download = async (label, name, local) => {
  const pending = page.waitForEvent("download", { predicate: download => download.suggestedFilename() === name, timeout: 180000 });
  await invoke(label);
  const path = join(output, local);
  await (await pending).saveAs(path);
  return readFileSync(path, "utf8");
};
const snapshot = async name => JSON.parse(await download("Save Download", "shooting.shooting.ops", name + ".json"));
const select = async (label, option, committed) => {
  const control = named("combobox", label);
  await activate(control);
  await activate(named("option", option));
  if (wgpu) await page.waitForFunction(({ label, committed }) => {
    const selector = Array.from(document.querySelectorAll('#semio-wgpu-accessibility [role="combobox"]'));
    return selector.some(element => element.getAttribute("aria-label") === label && element.textContent.trim() === committed);
  }, { label, committed }, { timeout: 90000 });
};
const numeric = async (label, value) => {
  const input = named("spinbutton", label);
  await input.fill(String(value), { force: wgpu });
  await input.blur();
};
const exportSvg = async (shot, label) => {
  const svg = await download("Export Active Shot", shot.label + ".svg", label + ".svg");
  return page.evaluate(svg => {
    const doc = new DOMParser().parseFromString(svg, "image/svg+xml");
    if (doc.querySelector("parsererror")) throw new Error("malformed downloaded SVG");
    return Object.fromEntries(["visible-lines", "hidden-lines", "outline-lines"].map(id => [id, [...doc.querySelectorAll("#" + id + " path")].map(path => path.getAttribute("d"))]));
  }, svg);
};
const spans = paths => paths.flatMap(path => {
  const tokens = path.match(/[MmLlZz]|[-+]?(?:\d*\.\d+|\d+\.?\d*)(?:[eE][-+]?\d+)?|[^\s,]/g) ?? [];
  const result = []; let command = null, x = 0, y = 0, startX = 0, startY = 0, i = 0;
  while (i < tokens.length) {
    if (/^[Zz]$/.test(tokens[i])) { result.push([x, y, startX, startY]); x = startX; y = startY; command = null; i++; continue; }
    if (/^[MmLl]$/.test(tokens[i])) command = tokens[i++];
    if (!command || i + 1 >= tokens.length || !Number.isFinite(Number(tokens[i])) || !Number.isFinite(Number(tokens[i + 1]))) throw new Error(`Unsupported SVG path: ${path}`);
    let nextX = Number(tokens[i++]), nextY = Number(tokens[i++]);
    if (command === command.toLowerCase()) { nextX += x; nextY += y; }
    if (command.toLowerCase() === "l") result.push([x, y, nextX, nextY]);
    x = nextX; y = nextY;
    if (command.toLowerCase() === "m") { startX = x; startY = y; }
    if (command === "M") command = "L"; else if (command === "m") command = "l";
  }
  return result;
});
const close = (actual, expected) => Math.abs(actual - expected) < 0.06;
const contains = (list, target) => list.some(span => target.every((value, i) => close(span[i], value)) || target.every((value, i) => close(span[(i + 2) % 4], value)));
const axisSpans = paths => paths
  .filter(([, y0, , y1]) => close(y0, 0) && close(y1, 0))
  .map(([x0, , x1]) => [Math.min(x0, x1), Math.max(x0, x1)])
  .sort((a, b) => a[0] - b[0]);
const covers = (intervals, from, to) => {
  let cursor = from;
  for (const [a, b] of intervals) { if (b < cursor - 0.06) continue; if (a > cursor + 0.06) break; cursor = Math.max(cursor, b); }
  return cursor >= to - 0.06;
};
const length = list => list.reduce((sum, [x0, y0, x1, y1]) => sum + Math.hypot(x1 - x0, y1 - y0), 0);
const openInspector = async () => {
  if (await named("combobox", "Projection").count()) return;
  if (wgpu) await clickChrome("framework.panel.inspection");
  else await page.locator('[id="framework.panel.inspection"]').first().click();
};
try {
  const url = new URL(process.env.SEMIO_PROBE_URL ?? (wgpu ? "http://127.0.0.1:6119/" : "http://127.0.0.1:6019/"));
  url.searchParams.set("plugin", "shooting");
  url.searchParams.set("example", "hexagonal-cut-concrete-forest-left");
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "shooting", null, { timeout: 180000 });
  const skip = page.getByRole("button", { name: "Skip", exact: true }).first();
  if (await skip.isVisible()) await skip.click();

  const chooser = page.waitForEvent("filechooser", { timeout: 90000 });
  await invoke("Import Asset", { trusted: true });
  await (await chooser).setFiles(fixture);
  const imported = await snapshot("imported");
  const importedUrl = imported.assets.find(asset => asset.id === imported.activeAssetId)?.url;
  const encoded = importedUrl?.match(/^data:[^,]*;base64,([A-Za-z0-9+/=]+)$/)?.[1];
  assert.ok(encoded, "the file picker activated the selected GLB in the saved document");
  assert.deepEqual(Buffer.from(encoded, "base64"), readFileSync(fixture), "the saved document retains the exact input GLB");
  const artifact = named("button", "Artifact");
  if (!wgpu) {
    const panel = page.locator('[id="framework.panel.artifact"]').first();
    if (await panel.getAttribute("aria-pressed") !== "true") await panel.click();
  } else if (await artifact.count()) await activate(artifact);
  await activate(named("treeitem", "Overview Svg"));
  await openInspector();
  const projection = perspective ? "perspective" : "orthographic";
  await select("Projection", perspective ? "Perspective" : "Orthographic", projection);
  await select("Framing", "Manual", "manual");
  await select("Face fills", "Off", "false");
  await select("Visible lines", "On", "true");
  await select("Hidden lines", "On", "true");
  await select("Outline", "Off", "false");
  const eye = certified ? [4, -5, 3] : [0, -5, 0];
  const zoom = certified || perspective ? 1 : 8;
  for (const [label, value] of [
    ["Camera position X", eye[0]], ["Camera position Y", eye[1]], ["Camera position Z", eye[2]],
    ["Camera target X", 0], ["Camera target Y", 0], ["Camera target Z", 0],
    ["Camera up X", 0], ["Camera up Y", 0], ["Camera up Z", 1],
    ["Zoom (×)", zoom],
  ]) await numeric(label, value);
  if (perspective) await numeric("Perspective field of view (°)", neutral.camera.fov);
  if (certified) await select("Framing", "Fit model", "fit");
  const configured = await snapshot("configured");
  const shot = configured.shots.find(item => item.id === configured.activeShotId);
  assert.equal(shot.format, "svg");
  const camera = configured.savedCameras.find(item => item.id === shot.cameraId)?.camera;
  assert.equal(camera?.projection, projection);
  if (perspective) assert.equal(camera.fov, neutral.camera.fov);
  assert.deepEqual(camera.position, eye);
  assert.deepEqual(camera.target, [0, 0, 0]);
  assert.deepEqual(camera.up, [0, 0, 1]);
  assert.equal(camera.zoom, zoom);
  assert.equal(shot.autoFit, certified);
  assert.equal(shot.drawing.hiddenLines, true);

  const full = await exportSvg(shot, "occluded");
  assert.deepEqual(full["outline-lines"], [], "a disabled outline layer exports nothing");
  const visible = spans(full["visible-lines"]);
  const hidden = spans(full["hidden-lines"]);
  if (certified) {
    assert.ok(visible.length > 0 && hidden.length > 0, "the downloaded solid has both visible and occluded topological edges");
  } else {
    const scale = perspective ? shot.height / 128 : 1;
    const end = Math.min(neutral.visibleEnd * scale, shot.width / 2);
    const hiddenEnd = neutral.hiddenEnd * scale;
    const visibleAxis = axisSpans(visible);
    const hiddenAxis = axisSpans(hidden);
    assert.ok(covers(visibleAxis, -end, -hiddenEnd) && covers(visibleAxis, hiddenEnd, end), JSON.stringify(visibleAxis));
    assert.ok(visibleAxis.every(([left, right]) =>
      left >= -end - 0.06 && right <= -hiddenEnd + 0.06 ||
      left >= hiddenEnd - 0.06 && right <= end + 0.06
    ), JSON.stringify(visibleAxis));
    assert.ok(covers(hiddenAxis, -hiddenEnd, hiddenEnd), JSON.stringify(hiddenAxis));
    assert.ok(hidden.every(([x0, y0, x1, y1]) => close(y0, 0) && close(y1, 0) &&
      Math.min(x0, x1) >= -hiddenEnd - 0.06 && Math.max(x0, x1) <= hiddenEnd + 0.06
    ), JSON.stringify(hidden));
  }
  if (isBrep) {
    assert.ok(!contains(visible, [-48, 0, -8, 0]), "fallback GLB edge would bypass the authoritative BRep trim");
    const arc = visible.filter(([x0, y0, x1, y1]) => [x0, x1].every(x => x < 0) && [y0, y1].every(y => y < -22));
    assert.ok(arc.length >= 4, "the curved BRep edge must be subdivided into the actual projected arc");
    assert.ok(arc.flatMap(([x0,y0,x1,y1]) => [[x0,y0],[x1,y1]]).some(([x,y]) => close(x,-32) && close(y,-32)));
  }
  await openInspector();
  await select("Outline", "On", "true");
  const outlined = await exportSvg(shot, "outlined");
  const outline = spans(outlined["outline-lines"]);
  const interior = spans(outlined["visible-lines"]);
  assert.deepEqual(outlined["hidden-lines"], full["hidden-lines"], "the outline layer never changes hidden lines");
  assert.ok(outline.length > 0, "the model profile is exported");
  if (certified) assert.ok(interior.length > 0, "edges between visible faces stay in the visible layer");
  else assert.deepEqual(interior, [], "every visible edge of the neutral input borders the background");
  assert.ok(Math.abs(length(outline) + length(interior) - length(visible)) <= Math.max(1, length(visible) * 0.002),
    `outline ${length(outline)} + visible ${length(interior)} must partition ${length(visible)}`);
  await openInspector();
  await select("Outline", "Off", "false");
  await select("Hidden lines", "Off", "false");
  const visibleOnly = await exportSvg(shot, "hidden-disabled");
  assert.deepEqual(visibleOnly["hidden-lines"], []);
  assert.deepEqual(visibleOnly["visible-lines"], full["visible-lines"]);
  if (certified || caseName === "mesh") {
    await openInspector();
    await select("Hidden lines", "On", "true");
    await select("Visible lines", "Off", "false");
    const hiddenOnly = await exportSvg(shot, "visible-disabled");
    assert.deepEqual(hiddenOnly["visible-lines"], []);
    assert.deepEqual(hiddenOnly["hidden-lines"], full["hidden-lines"]);
  }
  let roundTrip;
  if (caseName === "large") {
    const saved = await snapshot("before-role-switch");
    if (wgpu) {
      await clickChrome("playground.navbar.roles.viewer");
      await page.waitForFunction(async () => {
        const bridge = window.semioWgpuIntrospection;
        const chrome = JSON.parse(await bridge.dumpChrome());
        const viewer = chrome.surfaces.find(surface => [surface.id, surface.elementId].some(id => id?.includes("shooting-view-scene")));
        if (!viewer) return false;
        const frame = JSON.parse(await bridge.dumpFrameStats());
        return frame.windowIds?.includes(viewer.id) && frame.sceneInstances > 0;
      }, null, { timeout: 300000 });
      await clickChrome("playground.navbar.roles.editor");
      await page.waitForFunction(async () => {
        const chrome = JSON.parse(await window.semioWgpuIntrospection.dumpChrome());
        return chrome.surfaces.some(surface => [surface.id, surface.elementId].some(id => id?.includes("shooting-icon"))) &&
          !chrome.surfaces.some(surface => [surface.id, surface.elementId].some(id => id?.includes("shooting-view-scene")));
      }, null, { timeout: 300000 });
    } else {
      const viewer = page.locator('[id="playground.navbar.roles.viewer"]').first();
      await viewer.click({ force: true });
      await page.locator('[data-surface-id*="shooting-view-scene"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
      const editor = page.locator('[id="playground.navbar.roles.editor"]').first();
      await editor.click();
      await editor.and(page.locator('[aria-pressed="true"]')).waitFor({ state: "visible", timeout: 90000 });
    }
    const restored = await snapshot("after-role-switch");
    assert.deepEqual(restored, saved, "role switch preserves the large imported source, camera and layer settings");
    assert.deepEqual(await exportSvg(shot, "roundtrip"), visibleOnly, "role switch preserves the exported geometry");
    roundTrip = true;
  }
  writeFileSync(join(output, "report.json"), JSON.stringify({ fixture, wgpu, camera, visible, hidden, outline, interior, roundTrip }, null, 2));
} catch (error) {
  await page.screenshot({ path: join(output, "failure.png"), timeout: 5000 }).catch(() => undefined);
  throw error;
} finally {
  writeFileSync(join(output, "console.txt"), logs.join("\n"));
  await browser.close();
}
