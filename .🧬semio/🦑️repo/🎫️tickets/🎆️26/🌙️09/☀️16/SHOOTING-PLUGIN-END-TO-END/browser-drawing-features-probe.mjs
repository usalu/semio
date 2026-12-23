/** 🎬️ Replays the Shooting drawing features live through either renderer: `<react|wgpu> <origin> [journeys, e.g. a,b,g]`. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import sharp from "sharp";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { analyseSvg, checkFillRegions, checkLayerGroups, checkLineOverlap, checkPhysicalSize, checkPng, checkScaledExtent, checkSectionCut, modelFacts } from "./drawing-features-checks.mjs";
import { installWgpuFrameFaultDiagnostic } from "./wgpu-frame-fault-diagnostic.mjs";

const [renderer, origin, only] = process.argv.slice(2);
assert.ok((renderer === "react" || renderer === "wgpu") && origin, "usage: browser-drawing-features-probe.mjs <react|wgpu> <origin> [journeys]");
const wgpu = renderer === "wgpu";
const workspace = findWorkspaceRoot();
const output = join(import.meta.dir, "🗑️generated", "drawing-features", renderer);
await mkdir(output, { recursive: true });
const exportLimit = Number(process.env.SEMIO_PROBE_EXPORT_LIMIT_MS ?? 10_000);
const standards = "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const views = JSON.parse(await readFile(join(workspace, standards, "🧪️tests/🧫️fixtures/🧫️standard-views/🔣️.json"), "utf8")).views;
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const model = async (name, path) => {
  const file = join(workspace, gltf, path), bytes = await readFile(file);
  return { name, file, bytes, ...modelFacts(bytes) };
};
const house = await model("house", "🏠️house/🏠️house.glb");
const components = await model("components", "🪑️components/🪑️components.glb");
const mod = process.platform === "darwin" ? "Meta" : "Control";
const escape = text => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

const { chromium } = await loadPlaywrightV1(workspace);
const launch = { ...browserLaunchOptionsV1(), channel: "chromium" };
const angle = process.env.SEMIO_WGPU_ANGLE ?? ({ darwin: "metal", win32: "d3d11" }[process.platform] ?? "vulkan");
const browser = await chromium.launch(wgpu && angle !== "swiftshader" ? { ...launch, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=" + angle] } : launch);

const logs = [], consoleErrors = [], pageErrors = [], exports = [], history = [], journeys = [];
let page, mirror, root, crashed = false, current = null, shotId = null, downloadCount = 0;

const waitUntil = async (label, check, timeout = 90_000, interval = 300) => {
  const deadline = Date.now() + timeout;
  for (;;) {
    assert.ok(!crashed, `the page crashed while waiting for ${label}`);
    const fault = await page.locator("html").getAttribute("data-semio-os-error");
    assert.equal(fault, null, `${label}: the renderer reported ${fault}`);
    const result = await check();
    if (result) return result;
    if (Date.now() >= deadline) throw new Error(`timed out waiting for ${label}`);
    await page.waitForTimeout(interval);
  }
};
const clickChrome = async id => {
  const hit = await waitUntil(`chrome control ${id}`, () => page.evaluate(async id => {
    const bridge = window.semioWgpuIntrospection;
    return bridge ? JSON.parse(await bridge.dumpChrome()).hits.find(target => target.controlId === id)?.rect : null;
  }, id));
  const [x, y, width, height] = hit;
  await page.mouse.click(x + width / 2, y + height / 2);
};
const named = (role, name) => root.getByRole(role, { name, exact: typeof name === "string", includeHidden: wgpu }).first();
const activate = async control => {
  await control.waitFor({ state: "attached", timeout: 60_000 });
  if (wgpu) await control.dispatchEvent("click");
  else await control.click();
};
const focusShell = async () => {
  if (wgpu) await page.locator("canvas").first().focus();
  else await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
};
const press = async keys => {
  await focusShell();
  await page.keyboard.press(keys);
  await page.waitForTimeout(700);
};
const invoke = async (label, { trusted = false } = {}) => {
  const button = named("button", label);
  if (await button.count() && !(wgpu && trusted)) return activate(button);
  const input = wgpu ? mirror.locator('input[data-node-key="ui.search.input"]') : page.locator("[role='dialog'] [data-slot='command-input']").first();
  if (!await input.count() || !wgpu && !await input.isVisible()) await press(`${mod}+p`);
  await input.fill(label, { force: wgpu, timeout: 30_000 });
  const result = wgpu ? named("option", label) : page.getByText(label, { exact: true }).last();
  if (wgpu && trusted) await clickChrome(await result.getAttribute("data-node-key", { timeout: 60_000 }));
  else await activate(result);
  if (wgpu) await input.waitFor({ state: "detached", timeout: 90_000 });
};
const snapshot = async () => {
  const pending = page.waitForEvent("download", { predicate: item => item.suggestedFilename() === "shooting.shooting.ops", timeout: 60_000 });
  pending.catch(() => {});
  await invoke("Save Download");
  const path = join(output, "document.ops.json");
  await (await pending).saveAs(path);
  return JSON.parse(await readFile(path, "utf8"));
};
const waitDocument = async (label, predicate, timeout = 60_000) => {
  let last;
  try {
    return await waitUntil(label, async () => { last = await snapshot(); return predicate(last) ? last : null; }, timeout, 800);
  } catch (error) {
    error.document = last;
    throw error;
  }
};
const edit = async (name, act, predicate, { optional = false } = {}) => {
  const before = current ??= await snapshot();
  if (predicate?.(before) && !optional) return before;
  const changed = after => !isDeepStrictEqual(after, before);
  const record = after => {
    if (!after) return;
    if (changed(after)) history.push({ name, before, after });
    current = after;
  };
  await act();
  if (optional) {
    await page.waitForTimeout(3_000);
    record(await snapshot());
    return current;
  }
  try {
    record(await waitDocument(`"${name}" to reach the document`, after => predicate ? predicate(after) : changed(after)));
  } catch (error) {
    record(error.document);
    throw error;
  }
  return current;
};

const panel = async (id, probe) => {
  for (let attempt = 0; attempt < 2; attempt++) {
    if (await probe.count()) return;
    if (wgpu) await clickChrome(id);
    else await page.locator(`[id="${id}"]`).first().click();
    if (await probe.first().waitFor({ state: "attached", timeout: 20_000 }).then(() => true, () => false)) return;
  }
  throw new Error(`panel ${id} does not open`);
};
const openInspector = () => panel("framework.panel.inspection", root.getByRole("combobox", { name: "Projection", exact: true, includeHidden: wgpu }));
const openCatalogue = () => panel("framework.panel.catalogue", root.getByRole("treeitem", { name: /^SVG Rectangle/, includeHidden: wgpu }));
const openArtifact = () => panel("framework.panel.artifact", root.getByRole("treeitem", { name: /^Duplicate/, includeHidden: wgpu }));
const locate = async (locator, label) => {
  if (await locator.count()) return locator;
  if (await locator.waitFor({ state: "attached", timeout: 4_000 }).then(() => true, () => false)) return locator;
  await page.mouse.move(1450, 500);
  await page.mouse.wheel(0, -40_000);
  for (let step = 0; step < 40; step++) {
    await page.waitForTimeout(300);
    if (await locator.count()) return locator;
    await page.mouse.wheel(0, 350);
  }
  throw new Error(`the inspector has no control "${label}"`);
};
const inspect = async (label, locator) => {
  await openInspector();
  const found = await locate(locator, label);
  if (!wgpu) await found.scrollIntoViewIfNeeded();
  return found;
};
const field = label => inspect(String(label), wgpu
  ? mirror.getByRole("textbox", { name: label, exact: typeof label === "string", includeHidden: true }).or(mirror.getByRole("spinbutton", { name: label, exact: typeof label === "string", includeHidden: true })).first()
  : page.getByLabel(label, { exact: typeof label === "string" }).and(page.locator("input")).first());
const type = async (label, value) => {
  const input = await field(label);
  await input.fill(String(value), { force: wgpu });
  if (wgpu) await input.blur();
  else await input.press("Tab");
};
const choose = async (label, option) => {
  await activate(await inspect(label, named("combobox", label)));
  await activate(named("option", option));
};
const toggle = async label => activate(await inspect(label, root.getByRole("checkbox", { name: label, exact: true, includeHidden: wgpu }).or(root.getByRole("switch", { name: label, exact: true, includeHidden: wgpu })).first()));
const button = async label => activate(await inspect(label, named("button", label)));
const treeRows = (label, expandable) => {
  const rows = root.locator(`[role="treeitem"]${expandable ? "[aria-expanded]" : ":not([aria-expanded])"}`), name = new RegExp(`^\\s*${escape(label)}`);
  return wgpu ? rows.and(mirror.getByRole("treeitem", { name, includeHidden: true })) : rows.filter({ hasText: name });
};
const setOpen = async (label, open) => {
  const row = await inspect(label, treeRows(label, true).last());
  if (await row.getAttribute("aria-expanded") === String(open)) return row;
  if (wgpu) await row.dispatchEvent("click");
  else await row.click({ position: { x: 24, y: 8 } });
  await waitUntil(`"${label}" to ${open ? "open" : "close"}`, async () => await row.getAttribute("aria-expanded") === String(open), 30_000);
  return row;
};

const shotOf = document => document.shots.find(shot => shot.id === shotId);
const cameraOf = document => document.savedCameras.find(camera => camera.id === shotOf(document)?.cameraId)?.camera;
const assetBytes = asset => Buffer.from(asset?.url.match(/^data:[^,]*;base64,(.*)$/s)?.[1] ?? "", "base64");
const activeModel = (document, wanted) => assetBytes(document.assets.find(asset => asset.id === document.activeAssetId)).equals(wanted.bytes);
const drawing = document => shotOf(document)?.drawing ?? {};
const mappingOf = (document, source) => drawing(document).layerMappings?.find(mapping => mapping.source === source);

const importModel = async wanted => {
  const chooser = page.waitForEvent("filechooser", { timeout: 60_000 });
  chooser.catch(() => {});
  if (wgpu) await press(`${mod}+o`);
  else {
    await openCatalogue();
    await activate(named("treeitem", /^Import GLB…/));
  }
  await (await chooser).setFiles(wanted.file);
};
const ensureModel = async () => {
  current ??= await snapshot();
  if (!activeModel(current, house)) await edit("import house.glb", () => importModel(house), document => activeModel(document, house));
};
const activateShot = async () => {
  const label = shotOf(current).label;
  await openArtifact();
  await edit(`activate ${label}`, () => activate(treeRows(label, false).first()), document => document.activeShotId === shotId, { optional: true });
  assert.equal(current.activeShotId, shotId, `${label} is the active shot`);
};
const ensureShot = async () => {
  await ensureModel();
  if (!shotOf(current)) {
    const known = new Set(current.shots.map(shot => shot.id));
    await openCatalogue();
    await edit("add an SVG shot", () => activate(named("treeitem", /^SVG Rectangle/)), document => document.shots.length > known.size);
    const added = current.shots.find(shot => !known.has(shot.id));
    shotId = added.id;
    assert.deepEqual([added.format, added.width, added.height, added.shape], ["svg", 1200, 900, "rectangle"], "a new shot is a 1200x900 SVG");
  }
  await activateShot();
};

const exportShot = async journey => {
  const shot = shotOf(current), expected = `${shot.label}.${shot.format}`;
  const failures = wgpu
    ? mirror.locator('[data-node-key="shell.icon-export.progress"][aria-label^="Export failed"]')
    : page.locator('[data-semio-transient-notice][data-notice-code="icon-render-export.failed"]');
  let received = null;
  const listener = item => { if (item.suggestedFilename() !== "shooting.shooting.ops") received = item; };
  page.on("download", listener);
  try {
    await focusShell();
    const started = performance.now();
    await page.keyboard.press(`${mod}+e`);
    await waitUntil(`the export of ${expected}`, async () => {
      if (await failures.count()) throw new Error(`export failed: ${await failures.first().getAttribute("aria-label") ?? await failures.first().textContent()}`);
      return received;
    }, 180_000, 50);
    const path = join(output, `${journey.id}-${++downloadCount}.${shot.format}`);
    await received.saveAs(path);
    const milliseconds = Math.round(performance.now() - started);
    const bytes = await readFile(path);
    exports.push({ journey: journey.id, format: shot.format, width: shot.width, height: shot.height, bytes: bytes.length, milliseconds });
    journey.expect(received.suggestedFilename() === expected ? [] : [`the file is named ${received.suggestedFilename()}, expected ${expected}`], "file name");
    return shot.format === "svg" ? bytes.toString("utf8") : bytes;
  } finally {
    page.off("download", listener);
  }
};
const exportSvg = async journey => analyseSvg(await exportShot(journey));
const setFormat = async format => {
  if (shotOf(current).format !== format) await edit(`set format ${format}`, () => choose("Format", format.toUpperCase()), document => shotOf(document).format === format);
};
const setView = async view => {
  const fixture = views.find(entry => entry.view === view);
  await press(fixture.keys);
  await edit(`take over the ${view} view`, () => press("Shift+C"), document => facing(document, fixture));
};
const facing = (document, fixture) => {
  const camera = cameraOf(document);
  if (!camera || camera.projection !== "orthographic") return false;
  const offset = camera.position.map((value, axis) => value - camera.target[axis]), length = Math.hypot(...offset);
  return offset.every((value, axis) => Math.abs(value / length - fixture.direction[axis]) < 1e-3);
};
const layersOf = async () => {
  for (const layer of house.layers) await inspect(`layer switch ${layer}`, root.getByRole("checkbox", { name: layer, exact: true, includeHidden: wgpu }).or(root.getByRole("switch", { name: layer, exact: true, includeHidden: wgpu })).first());
};

const chooseStyles = async () => {
  await ensureShot();
  await layersOf();
  await edit("apply the tones preset", () => choose("Style preset", "Tones"), document => drawing(document).fillStyle === "tones");
  await edit("flat fills", () => choose("Fill style", "Flat"), document => drawing(document).fillStyle === "flat");
  await edit("hidden lines on", () => choose("Hidden lines", "On"), document => drawing(document).hiddenLines === true);
  await edit("visible line color", () => type("Visible line color", "#d01010"), document => drawing(document).visibleColor === "#d01010");
  await edit("visible line width", () => type("Visible line width (px)", 1.5), document => drawing(document).visibleWidth === 1.5);
  await edit("outline width", () => type("Outline width (px)", 2.5), document => drawing(document).outlineWidth === 2.5);
  await edit("hide layer Roof", () => toggle("Roof"), document => mappingOf(document, "Roof")?.visible === false);
  await edit("show layer Roof", () => toggle("Roof"), document => drawing(document).layerMappings?.every(mapping => mapping.source !== "Roof") ?? true);
};

const checkDrawing = (journey, svg, layers, shot, what) => {
  journey.expect(checkLayerGroups(svg, layers), `${what} layer groups`);
  journey.expect(checkFillRegions(svg), `${what} fill regions`);
  journey.expect(checkLineOverlap(svg), `${what} lines`);
  journey.expect(checkPhysicalSize(svg, shot), `${what} physical size`);
};

const exportLayers = async journey => {
  await ensureShot();
  await setFormat("svg");
  checkDrawing(journey, await exportSvg(journey), house.layers, shotOf(current), "house");
  const before = current;
  await importModel(components);
  current = await waitDocument("components.glb to be active", document => activeModel(document, components));
  const imported = current;
  try {
    checkDrawing(journey, await exportSvg(journey), components.layers, shotOf(current), "components");
  } finally {
    await press(`${mod}+z`);
    try {
      current = await waitDocument("undo to restore the house", document => isDeepStrictEqual(document, before), 30_000);
    } catch (error) {
      current = error.document ?? imported;
      history.push({ name: "import components.glb", before, after: current });
      throw error;
    }
  }
};

const mapLayers = async journey => {
  await ensureShot();
  await setFormat("svg");
  const original = await exportShot(journey);
  await setOpen("Roof", true);
  await edit("rename layer Roof to Cover", () => type("Target layer (empty to keep the name)", "Cover"), document => mappingOf(document, "Roof")?.target === "Cover");
  await setOpen("Roof", false);
  await setOpen("Ground", true);
  await edit("recolour layer Ground", () => type("Line color (empty to keep)", "#0055ff"), document => mappingOf(document, "Ground")?.color === "#0055ff");
  await setOpen("Ground", false);
  await setOpen("First", true);
  const merge = await setOpen("Merge into", true);
  const option = wgpu ? treeRows("Ground", false).last() : merge.locator('[role="treeitem"]').filter({ hasText: /^\s*Ground/ }).last();
  await edit("merge layer First into Ground", () => activate(option), document => mappingOf(document, "First")?.target === "Ground");
  await setOpen("First", false);
  const mapped = await exportSvg(journey);
  journey.expect(checkLayerGroups(mapped, ["Ground", "Cover"]), "mapped layer groups");
  journey.expect(checkFillRegions(mapped), "mapped fill regions");
  journey.expect(checkLineOverlap(mapped), "mapped lines");
  const strokes = new Set(mapped.sections["visible-lines"]?.paths.filter(path => path.layer === "Ground").map(path => path.stroke));
  journey.expect(isDeepStrictEqual([...strokes], ["#0055ff"]) ? [] : [`Ground is drawn with ${[...strokes].join(", ")}`], "mapped line colour");
  for (const source of ["Roof", "Ground", "First"]) {
    await setOpen(source, true);
    await edit(`reset layer ${source}`, () => button("Reset layer"), document => !mappingOf(document, source));
    await setOpen(source, false);
  }
  const restored = await exportShot(journey);
  journey.expect(restored === original ? [] : [`the export without mappings differs from the original (${original.length} and ${restored.length} characters)`], "restored drawing");
};

const sizeAndScale = async journey => {
  await ensureShot();
  await setView("front");
  await edit("set resolution 150 dpi", () => type("Resolution (dpi)", 150), document => shotOf(document).resolution === 150);
  await edit("set sheet width 297 mm", () => type("Width (mm)", 297), document => Math.abs(shotOf(document).width - 297 / 25.4 * 150) <= 1);
  await edit("set sheet height 210 mm", () => type("Height (mm)", 210), document => Math.abs(shotOf(document).height - 210 / 25.4 * 150) <= 1);
  await edit("set scale 1:100", () => type(/^Scale 1 : n/, 100), document => shotOf(document).scale === 100);
  await setFormat("png");
  const png = await exportShot(journey);
  journey.expect(checkPng(png, await sharp(png).ensureAlpha().raw().toBuffer(), shotOf(current)), "PNG");
  await setFormat("svg");
  const svg = await exportSvg(journey), shot = shotOf(current);
  journey.expect(checkPhysicalSize(svg, shot), "SVG size");
  journey.expect(checkScaledExtent(svg, { metres: [house.size[0], house.size[2]], scale: 100, resolution: shot.resolution }), "SVG at 1:100");
  const widths = new Set(svg.sections["visible-lines"]?.paths.map(path => Number(path["stroke-width"])));
  const expected = shot.drawing.visibleWidth * shot.resolution / 96;
  journey.expect([...widths].every(width => Math.abs(width - expected) < 0.001) && widths.size ? [] : [`visible lines are ${[...widths].join(", ")} px wide, expected ${expected}`], "line width");
};

const changeViews = async journey => {
  await ensureShot();
  await setFormat("svg");
  if (shotOf(current).scale !== 100) await edit("set scale 1:100", () => type(/^Scale 1 : n/, 100), document => shotOf(document).scale === 100);
  const extents = { top: [0, 1], front: [0, 2], right: [1, 2] };
  const exported = async (view, what) => {
    const svg = await exportSvg(journey);
    journey.expect(checkScaledExtent(svg, { metres: extents[view].map(axis => house.size[axis]), scale: 100, resolution: shotOf(current).resolution ?? 96 }), what);
  };
  for (const view of Object.keys(extents)) {
    await setView(view);
    await exported(view, `${view} view`);
  }
  if (!await root.getByRole("combobox", { name: "Shot view", exact: true, includeHidden: wgpu }).count()) {
    if (wgpu) await clickChrome("framework.window.shootingScene.measures.unfold");
    else await activate(page.locator('[id="framework.window.shootingScene.measures.unfold"]').or(page.getByRole("button", { name: "Window Options", exact: true })).first());
  }
  const isometric = views.find(entry => entry.view === "isometric");
  await edit("set the shot view to isometric", async () => {
    await activate(named("combobox", "Shot view"));
    await activate(named("option", "Isometric"));
  }, document => facing(document, isometric));
  await setView("front");
  await press(views.find(entry => entry.view === "top").keys);
  await press("Shift+V");
  await edit("take over the view seen through the shot", () => press("Shift+C"), null, { optional: true });
  journey.expect(facing(current, views.find(entry => entry.view === "front")) ? [] : [`after looking through the front shot the scene view faces ${JSON.stringify(cameraOf(current))}`], "view through shot");
  await exported("front", "view through shot drawing");
};

const cutSection = async journey => {
  await ensureShot();
  await setFormat("svg");
  await setView("top");
  await edit("cut a plan", () => choose("Cut plane", "Plan (1 m above the lowest point)"), document => shotOf(document).section?.normal[2] === 1);
  const height = shotOf(current).section.origin[2], expected = house.min[2] + 1;
  journey.expect(Math.abs(height - expected) < 0.01 ? [] : [`the plan cuts at ${height}, expected ${expected}`], "plan height");
  await edit("cut fill color", () => type("Cut face color (empty darkens the material)", "#c08040"), document => shotOf(document).section?.fill === "#c08040");
  for (const [option, hatch] of [["Solid", "solid"], ["Lines", "lines"], ["Crossed lines", "cross"]]) {
    await edit(`hatch ${hatch}`, () => choose("Hatch", option), document => shotOf(document).section?.hatch === hatch);
    journey.expect(checkSectionCut(await exportSvg(journey), { hatch, ink: "#c08040" }), `${hatch} cut`);
  }
  await edit("remove the cut", () => button("Remove cut"), document => !shotOf(document).section);
};

const replayHistory = async journey => {
  assert.ok(history.length, "no edit was recorded by an earlier journey");
  current = await snapshot();
  journey.expect(isDeepStrictEqual(current, history.at(-1).after) ? [] : ["the document changed outside the recorded edits"], "history start");
  const step = async (keys, target, what) => {
    await press(keys);
    try {
      current = await waitDocument(what, document => isDeepStrictEqual(document, target), 20_000);
      return true;
    } catch (error) {
      current = error.document ?? current;
      journey.expect([`${what} did not restore the document`], "history");
      return false;
    }
  };
  let index = history.length - 1, undone = 0;
  for (; index >= 0; index--, undone++) if (!await step(`${mod}+z`, history[index].before, `undo of "${history[index].name}"`)) break;
  for (let next = index + 1; next < history.length; next++) if (!await step(`${mod}+Shift+z`, history[next].after, `redo of "${history[next].name}"`)) break;
  journey.details = { edits: history.map(entry => entry.name), undone };
};

const timeExports = async journey => {
  await ensureShot();
  for (const format of ["svg", "png"]) {
    await setFormat(format);
    await exportShot(journey);
  }
  journey.expect(exports.filter(entry => entry.milliseconds > exportLimit).map(entry => `journey ${entry.journey}: ${entry.format} ${entry.width}x${entry.height} took ${entry.milliseconds} ms, limit ${exportLimit}`), "export time");
  journey.details = { exports };
};

const boot = async () => {
  if (page) await page.close().catch(() => {});
  crashed = false;
  current = null;
  shotId = null;
  history.length = 0;
  page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-US", acceptDownloads: true });
  if (wgpu) await installWgpuFrameFaultDiagnostic(page, fault => logs.push(`frame-fault ${JSON.stringify(fault)}`));
  page.on("console", event => {
    logs.push(`${event.type()} ${event.text()}`);
    if (event.type() === "error") consoleErrors.push(event.text().slice(0, 600));
  });
  page.on("pageerror", error => { logs.push(`pageerror ${error.message}`); pageErrors.push(error.message); });
  page.on("crash", () => { crashed = true; logs.push("crash"); });
  mirror = page.locator("#semio-wgpu-accessibility");
  root = wgpu ? mirror : page.locator("body");
  const url = new URL(origin);
  url.searchParams.set("plugin", "shooting");
  url.searchParams.set("example", "hexagonal-cut-concrete-forest-left");
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") !== null || document.documentElement.getAttribute("data-semio-os-error") !== null, undefined, { timeout: 180_000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), "shooting", `boot fault: ${await page.locator("html").getAttribute("data-semio-os-error")}`);
  const skip = page.getByRole("button", { name: "Skip", exact: true }).first();
  if (await skip.isVisible()) await skip.click();
  if (wgpu) await mirror.locator('[data-node-key="shooting.play.icon"]').first().waitFor({ state: "attached", timeout: 180_000 });
  else await page.waitForFunction(() => [...document.querySelectorAll("[data-surface-id]")].some(host => host.querySelector("canvas")), undefined, { timeout: 180_000 });
};

const all = [
  ["a", "import GLB with layers, create a shot, choose styles", chooseStyles],
  ["b", "export SVG: layers, fill regions, clean lines, millimetres", exportLayers],
  ["c", "map layers, export, remove the mapping", mapLayers],
  ["d", "sheet size, resolution and scale: PNG and SVG", sizeAndScale],
  ["e", "standard views, view through shot, use current view", changeViews],
  ["f", "section cut with hatch and fill", cutSection],
  ["g", "undo and redo every edit", replayHistory],
  ["h", "time from the export action to the file", timeExports],
];
let booted = false;
try {
  for (const [id, title, run] of all.filter(([id]) => !only || only.split(",").includes(id))) {
    const problems = [], started = Date.now(), errorStart = consoleErrors.length, crashStart = pageErrors.length;
    const journey = { id, title, expect: (found, what) => problems.push(...found.map(problem => `${what}: ${problem}`)) };
    console.log(`journey ${id}: ${title}`);
    try {
      if (!booted || crashed) {
        await boot();
        booted = true;
      } else await press("Escape");
      await run(journey);
    } catch (error) {
      problems.push(String(error.message ?? error).split("\n").slice(0, 6).join(" | "));
    }
    problems.push(...pageErrors.slice(crashStart).map(message => `page error: ${message}`));
    if (crashed) problems.push("the page crashed");
    const report = { id, title, status: problems.length ? "fail" : "pass", reason: problems.join("; ") || "all checks passed", milliseconds: Date.now() - started, consoleErrors: consoleErrors.slice(errorStart), details: journey.details };
    journeys.push(report);
    console.log(`journey ${id}: ${report.status.toUpperCase()} ${report.reason}`);
    await page?.screenshot({ path: join(output, `journey-${id}.png`), timeout: 15_000 }).catch(() => {});
    await writeFile(join(output, "summary.json"), JSON.stringify({ renderer, origin, journeys, exports, pageErrors, consoleErrors: consoleErrors.length }, null, 2));
    await writeFile(join(output, "console.txt"), logs.join("\n"));
  }
} finally {
  await browser.close();
}
process.exitCode = journeys.length && journeys.every(journey => journey.status === "pass") ? 0 : 1;
