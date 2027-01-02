import assert from "node:assert/strict";
import { locateHeading } from "./sheet-heading-raster.mjs";

export class Target2dInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "Target2dInconclusive"; this.evidence = evidence; }
}

/** 🟫 Physically select the first sheet stock and resize it during one solver run. */
export async function inspectTarget2d(page, { startNest, startupTimeout = 90000 } = {}) {
  const evidence = { target: "stock:back-board", samples: [] };
  const stop = message => { throw new Target2dInconclusive(message, evidence); };
  const button = name => page.getByRole("button", { name, exact: true });
  const field = name => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${name}"]`).first();
  if (!await field("workLimit.control").isVisible()) await button("Inspection").click();
  await field("workLimit.control").fill("1000000"); await field("workLimit.control").press("Tab");
  const prefix = await startNest(page, /^Running\b/);
  assert.match(prefix, /^framework\.toolRun\.\d+$/); evidence.run = prefix;
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  const running = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    const text = (await status.innerText()).trim(); evidence.samples.push({ phase, text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) stop(`The run finished ${phase}`);
    assert.match(text, /^Running\b/, `The same run must be Running ${phase}`);
  };
  await running("before physical sheet selection");
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  const stock = page.locator('[data-ui-node-key="stock:back-board"]:visible').first();
  if (!await stock.isVisible()) await button("Artifact").click();
  await stock.waitFor({ state: "visible", timeout: startupTimeout });
  evidence.beforeSelected = await stock.getAttribute("aria-selected");
  if (!await field("workLimit.control").isVisible()) await button("Inspection").click();
  const label = field("label.control");
  evidence.beforeLabel = await label.isVisible() ? await label.inputValue() : null;
  if (evidence.beforeSelected === "true" || evidence.beforeLabel === "HDF board 8 mm") stop("The target stock was already selected before physical probing");
  const surface = page.locator("[data-drawing-surface]:visible").filter({ has: page.locator("canvas") }).first();
  await surface.waitFor({ state: "visible", timeout: startupTimeout });
  const box = await surface.boundingBox();
  if (!box || !box.width || !box.height) stop("The 2D sheet surface is unavailable");
  evidence.surface = box;
  const centerX = Math.round(box.x + box.width / 2 - 260);
  const centerY = Math.round(box.y + box.height / 2);
  const left = centerX - 11, top = Math.max(Math.ceil(box.y), centerY - 240);
  const region = { x: left, y: top, width: 23, height: centerY - top };
  const raster = await surface.locator("canvas:visible").first().evaluate((canvas, bounds) => {
    const rect = canvas.getBoundingClientRect();
    const scaleX = canvas.width / rect.width, scaleY = canvas.height / rect.height;
    const capture = document.createElement("canvas");
    capture.width = bounds.width; capture.height = bounds.height;
    const context = capture.getContext("2d");
    if (!context) return null;
    context.drawImage(canvas, (bounds.x - rect.x) * scaleX, (bounds.y - rect.y) * scaleY,
      bounds.width * scaleX, bounds.height * scaleY, 0, 0, bounds.width, bounds.height);
    return { width: bounds.width, height: bounds.height, rgba: Array.from(context.getImageData(0, 0, bounds.width, bounds.height).data) };
  }, region);
  const marker = raster && locateHeading(raster);
  if (!marker) { await running("after inspecting the sheet heading raster"); stop("No unique painted sheet-heading diamond was found"); }
  const point = [left + marker.x + 0.5, top + marker.y + 0.5];
  const clear = await surface.evaluate((element, p) => {
    const hit = document.elementFromPoint(p[0], p[1]);
    return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]");
  }, point);
  if (!clear) stop("The painted sheet heading is obstructed");
  evidence.physicalPoint = point;
  const selectionStarted = Date.now();
  await page.mouse.click(...point);
  const selected = await page.waitForFunction(() => {
    const stock = document.querySelector('[data-ui-node-key="stock:back-board"]');
    const inspector = document.querySelector('[data-ui-node-key="nest-nest2d-inspector.label.control"]');
    if (stock?.getAttribute("aria-selected") === "true") return "tree";
    if (inspector?.getClientRects().length && inspector.value === "HDF board 8 mm") return "inspector";
    return false;
  }, undefined, { timeout: Math.min(startupTimeout, 30000) }).then(handle => handle.jsonValue()).catch(() => null);
  evidence.selectionWaitMs = Date.now() - selectionStarted;
  if (!selected) { await running("after unsuccessful sheet selection"); stop("The painted sheet heading did not select the stock identity"); }
  evidence.selectionWitness = selected;
  await running("after physical sheet selection");
  const width = field("width.control");
  if (!await width.isVisible()) await button("Inspection").click();
  try { await width.waitFor({ state: "visible", timeout: 5000 }); }
  catch { await running("after selection without stock inspector"); stop("The physical stock selection did not expose its width inspector"); }
  const original = Number(await width.inputValue());
  assert.equal(original, 2440, "Selected stock must expose the authored HDF width");
  await page.getByRole("tab", { name: "Stock", exact: true }).click();
  const row = page.getByRole("row").filter({ has: page.getByText("HDF board 8 mm", { exact: true }) });
  const shown = value => row.getByRole("cell", { name: new RegExp("^" + value + "\\s*×") });
  await shown(original).waitFor({ state: "visible", timeout: startupTimeout });
  const set = async value => {
    if (!await width.isVisible()) await button("Inspection").click();
    await width.fill(String(value)); await width.press("Tab");
    try { await shown(value).waitFor({ state: "visible", timeout: 5000 }); }
    catch (error) { await running("while waiting for stock width commit"); throw error; }
    assert.equal(Number(await width.inputValue()), value);
    if (evidence.selectionWitness === "tree") assert.equal(await stock.getAttribute("aria-selected"), "true");
    else assert.equal(await label.inputValue(), "HDF board 8 mm");
  };
  evidence.width = { before: original, changed: original + 10 };
  await set(original + 10); await running("after stock width edit");
  await set(original); await running("after stock width restore");
  evidence.width.restored = original;
  evidence.outcome = "passed";
  return evidence;
}
