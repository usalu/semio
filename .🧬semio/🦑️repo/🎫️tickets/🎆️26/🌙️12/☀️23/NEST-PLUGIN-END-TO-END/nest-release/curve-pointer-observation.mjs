import assert from "node:assert/strict";
import { parseCurve } from "./curve-observation.mjs";

export class CurvePointerInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "CurvePointerInconclusive"; this.evidence = evidence; }
}

export function curvePointScreen(box, curve, [x, y]) {
  const xs = curve.map(([x]) => x), ys = curve.map(([, y]) => y);
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  const extent = Math.max(x1 - x0, y1 - y0, 1);
  const frame = [x0 - extent * 0.06, y0 - extent * 0.76, Math.max(x1, x0 + extent * 0.9), y1 + extent * 0.06];
  const scale = 520 / Math.max(frame[2] - frame[0], frame[3] - frame[1]);
  const world = [x * scale - (frame[0] + frame[2]) / 2 * scale, -y * scale + (frame[1] + frame[3]) / 2 * scale];
  return { x: box.x + box.width / 2 + world[0], y: box.y + box.height / 2 + world[1], scale };
}

export function vertexGripScreen(box, curve) {
  const point = curvePointScreen(box, curve, curve[0]);
  return { ...point, y: point.y - 18 };
}

export async function inspectCurvePointer(page, { startupTimeout = 90000, awaitReady, startNest, moveWhole = false, changeOrder = false, removeGroup = false } = {}) {
  const expected = [[0, 0], [600, 0], [600, 400], [1000, 400]];
  const evidence = { assumption: "fresh default camera (0,0,1), no automatic framing" };
  const layout = page.getByRole("tab", { name: "Layout", exact: true }).first();
  await layout.click();
  const field = page.getByRole("textbox", { name: "Target points: x,y; x,y", exact: true });
  if (!await field.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await field.waitFor({ state: "visible", timeout: startupTimeout });
  await awaitReady?.();
  const runButton = page.getByRole("button", { name: "Tool runs", exact: true });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true });
  const showInspection = async () => {
    if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  };

  let status;
  const requireRunning = async stage => {
    if (!status) return;
    if (!await status.isVisible()) await runButton.click();
    const text = (await status.innerText()).trim();
    evidence[stage] = text;
    if (!/^Running\b/.test(text)) throw new CurvePointerInconclusive(`The run was no longer Running at ${stage}`, evidence);
    if (!await field.isVisible()) await showInspection();
    await field.waitFor({ state: "visible" });
  };
  if (startNest) {
    const tree = page.getByRole("button", { name: "Artifact", exact: true });
    const copy = id => page.locator(`[data-ui-node-key="linear:copy:${id}"]:visible`).first();
    const short = copy("short-rail#0"), long = copy("long-rail#0");
    if (!await short.isVisible()) await tree.click();
    await short.locator('[data-slot="tree-label"]').first().click();
    const quantity = page.locator('[data-ui-node-key="nest-nest2d-inspector.linear-group-Quantity.control"]');
    if (!await quantity.isVisible()) await showInspection();
    await quantity.waitFor({ state: "visible" });
    assert.equal(await quantity.inputValue(), "3");
    await quantity.fill("1200");
    await quantity.press("Tab");
    await long.locator('[data-slot="tree-label"]').first().click();
    await short.locator('[data-slot="tree-label"]').first().click();
    await quantity.waitFor({ state: "visible" });
    assert.equal(await quantity.inputValue(), "1200", "Short-rail quantity must persist after reselection");
    evidence.shortRailQuantity = Number(await quantity.inputValue());
    const target = page.locator('[data-ui-node-key="linear:target"]:visible').first();
    if (!await target.isVisible()) await tree.click();
    await target.locator('[data-slot="tree-label"]').first().click();
    await target.filter({ has: page.locator('[data-slot="tree-label"]') }).waitFor({ state: "visible" });
    if (await target.isVisible()) await tree.click();
    if (!await field.isVisible()) await showInspection();
    await field.waitFor({ state: "visible" });
    evidence.run = await startNest(page, /^(Running|Complete, ready to finalize)\b/);
    status = page.locator(`[data-ui-node-key="${evidence.run}.status"]`);
    await requireRunning(changeOrder ? "beforeOrderChange" : removeGroup ? "beforeGroupRemoval" : "beforePointer");
  }

  if (removeGroup) {
    assert.ok(status, "The group removal probe requires a running solver");
    const tree = page.getByRole("button", { name: "Artifact", exact: true });
    const copy = id => page.locator(`[data-ui-node-key="linear:copy:${id}"]:visible`).first();
    const removed = copy("long-rail#0"), retained = copy("short-rail#0");
    if (!await retained.isVisible()) await tree.click();
    await removed.locator('[data-slot="tree-label"]').first().click();
    const removeAction = page.locator('[data-ui-node-key="nest-nest2d-inspector.linear-group-remove"]').getByText("Remove group", { exact: true });
    if (!await removeAction.isVisible()) await showInspection();
    await removeAction.click();
    if (!await retained.isVisible()) await tree.click();
    await retained.waitFor({ state: "visible", timeout: startupTimeout });
    await removed.waitFor({ state: "hidden", timeout: startupTimeout });
    await copy("long-rail#1").waitFor({ state: "hidden", timeout: startupTimeout });
    await requireRunning("afterGroupRemoval");
    return { ...evidence, outcome: "passed", removedGroup: "long-rail", retainedGroup: "short-rail" };
  }

  if (changeOrder) {
    assert.ok(status, "The processing-order probe requires a running solver");
    const selector = page.locator('[data-ui-node-key="nest-nest2d-inspector.linearPriority.control"]');
    await selector.waitFor({ state: "visible", timeout: startupTimeout });
    if (await selector.evaluate(node => node instanceof HTMLSelectElement)) await selector.selectOption("ShortestFirst");
    else {
      await selector.click();
      await page.getByRole("option", { name: "Shortest first", exact: true }).click();
    }
    await requireRunning("afterOrderChange");
    await page.waitForFunction(() => {
      const node = document.querySelector('[data-ui-node-key="nest-nest2d-inspector.linearPriority.control"]');
      return node instanceof HTMLSelectElement ? node.value === "ShortestFirst" : node?.textContent?.trim() === "Shortest first";
    }, undefined, { timeout: startupTimeout });
    assert.deepEqual(parseCurve(await field.inputValue()), expected, "Processing order must preserve the authored curve");
    return { ...evidence, outcome: "passed", priority: "ShortestFirst" };
  }

  const initialText = await field.inputValue();
  const initial = parseCurve(initialText);
  assert.deepEqual(initial, expected, "The loaded example must expose its authored points");
  const help = page.locator("[data-ui-node-key=\"nest-nest2d-inspector.linear-target-edit\"]:visible").first();
  if (!startNest && await help.isVisible()) throw new CurvePointerInconclusive("Target was already selected before the pointer test", evidence);
  const surface = page.locator("[data-drawing-surface]:visible").filter({ has: page.locator("canvas") }).first();
  await surface.waitFor({ state: "visible" });
  const canvas = surface.locator("canvas:visible").first();
  await canvas.waitFor({ state: "visible" });
  const box = await surface.boundingBox();
  assert.ok(box && box.width > 0 && box.height > 0);
  const layoutGrip = (surfaceBox) => {
    const point = vertexGripScreen(surfaceBox, initial);
    return moveWhole ? { ...point, y: point.y + 36 } : point;
  };
  evidence.gesture = moveWhole ? "whole-target" : "first-vertex";
  let grip = layoutGrip(box);
  evidence.grip = grip; evidence.surface = box;
  if (grip.x < box.x + 5 || grip.x > box.x + box.width - 25 || grip.y < box.y + 5 || grip.y > box.y + box.height - 5) throw new CurvePointerInconclusive("Predicted grip and drag do not fit in the viewport", evidence);
  const unobstructed = await surface.evaluate((element, at) => { const hit = document.elementFromPoint(at.x, at.y); return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]"); }, grip);
  if (!unobstructed) throw new CurvePointerInconclusive("Predicted grip is covered by another control", evidence);
  if (!startNest) {
    await page.mouse.move(grip.x, grip.y);
    await page.mouse.down();
    await page.mouse.up();
    try { await help.waitFor({ state: "visible", timeout: Math.min(startupTimeout, 8000) }); }
    catch { throw new CurvePointerInconclusive("Predicted grip did not select the target; the actual camera or hit path is unknown", evidence); }
    evidence.selectedByPointer = true;
  } else {
    await help.waitFor({ state: "visible" });
    evidence.preselectedTarget = true;
  }
  const selectedBox = await surface.boundingBox();
  if (!selectedBox || selectedBox.width <= 0 || selectedBox.height <= 0) throw new CurvePointerInconclusive("Canvas disappeared after selection", evidence);
  grip = layoutGrip(selectedBox);
  evidence.selectedGrip = grip;
  if (grip.x < selectedBox.x + 5 || grip.x > selectedBox.x + selectedBox.width - 25 || grip.y < selectedBox.y + 5 || grip.y > selectedBox.y + selectedBox.height - 5) throw new CurvePointerInconclusive("Selected grip and drag do not fit in the viewport", evidence);
  const selectedClear = await surface.evaluate((element, at) => { const hit = document.elementFromPoint(at.x, at.y); return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]"); }, grip);
  if (!selectedClear) throw new CurvePointerInconclusive("Selected grip is covered by another control", evidence);
  const moved = initial.map((point, index) => (moveWhole || index === 0) ? [point[0] + 20 / grip.scale, point[1]] : [...point]);
  await page.mouse.move(grip.x, grip.y);
  await page.mouse.down();
  await page.mouse.move(grip.x + 20, grip.y, { steps: 4 });
  await page.mouse.up();
  const waitPoints = async (points, timeout = startupTimeout) => page.waitForFunction(({ points }) => {
    const input = document.querySelector("[data-ui-node-key=\"nest-nest2d-inspector.linearCurve.control\"]");
    if (!(input instanceof HTMLInputElement)) return false;
    const actual = input.value.split(";").map((row) => row.split(",").map(Number));
    return actual.length === points.length && actual.every((point, i) => point.length === 2 && point.every((value, axis) => Number.isFinite(value) && Math.abs(value - points[i][axis]) < 0.01));
  }, { points }, { timeout });
  await requireRunning("afterPointer");
  try { await waitPoints(moved, startNest ? 8000 : startupTimeout); }
  catch (error) {
    if (!startNest) throw error;
    evidence.observedPoints = parseCurve(await field.inputValue());
    throw new CurvePointerInconclusive("The live drag did not expose the expected target movement", evidence);
  }
  evidence.moved = parseCurve(await field.inputValue());
  await field.fill(initialText);
  await field.press("Enter");
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await field.waitFor({ state: "visible" });
  await waitPoints(initial);
  evidence.restored = parseCurve(await field.inputValue());
  assert.deepEqual(evidence.restored, initial);
  evidence.initial = initial;
  evidence.outcome = "passed";
  return evidence;
}
