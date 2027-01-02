import assert from "node:assert/strict";
import { parseCurve } from "./curve-observation.mjs";
import { curvePointScreen } from "./curve-pointer-observation.mjs";

/** 🧭️ Verifies that a target edit updates hover while the physical pointer stays still. */
export async function inspectStationaryCurveHover(page, { startupTimeout = 90000, awaitReady } = {}) {
  const before = [[0, 0], [600, 0], [600, 400], [1000, 400]];
  const after = [[0, 0], [600, 0], [600, 250], [1000, 400]];
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  const field = page.getByRole("textbox", { name: "Target points: x,y; x,y", exact: true });
  if (!await field.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await field.waitFor({ state: "visible", timeout: startupTimeout });
  await awaitReady?.();
  assert.deepEqual(parseCurve(await field.inputValue()), before);
  const surface = page.locator("[data-drawing-surface]:visible").filter({ has: page.locator("canvas") }).first();
  const canvas = surface.locator("canvas:visible").first();
  await canvas.waitFor({ state: "visible", timeout: startupTimeout });
  const box = await canvas.boundingBox();
  assert.ok(box?.width > 0 && box?.height > 0);
  const oldPoint = curvePointScreen(box, before, [800, 400]);
  const newPoint = curvePointScreen(box, after, [800, 325]);
  const outside = await page.getByRole("menuitem", { name: "File", exact: true }).boundingBox();
  assert.ok(outside, "A stationary hover check needs a point outside the canvas");
  const leave = () => page.mouse.move(outside.x + outside.width / 2, outside.y + outside.height / 2);
  const changed = (baseline, sample) => baseline.reduce(
    (count, value, index) => count + Number(Math.abs(value - sample[index]) > 12), 0);
  const ink = () => canvas.evaluate(async (element, points) => {
    for (let frame = 0; frame < 3; frame++) await new Promise(resolve => requestAnimationFrame(resolve));
    const box = element.getBoundingClientRect();
    const scaleX = element.width / box.width, scaleY = element.height / box.height;
    const context = element.getContext("2d");
    if (!context) throw new Error("Missing Canvas2D paint");
    return points.map(({ x, y }) => {
      const px = Math.floor((x - box.x - 12) * scaleX), py = Math.floor((y - box.y - 7) * scaleY);
      return Array.from(context.getImageData(px, py, Math.ceil(24 * scaleX), Math.ceil(14 * scaleY)).data);
    });
  }, [oldPoint, newPoint]);
  const waitForPaint = async (test, message) => {
    const until = Date.now() + Math.min(startupTimeout, 8000);
    do {
      const sample = await ink();
      if (test(sample)) return sample;
    } while (Date.now() < until);
    throw new Error(message);
  };

  const editCurve = async points => {
    await field.fill(points.map(point => point.join(",")).join(";"));
    await field.press("Tab");
  };
  await leave();
  const baseline = await ink();
  await editCurve(after);
  const neutral = await waitForPaint(sample => changed(baseline[0], sample[0]) > 16 && changed(baseline[1], sample[1]) > 16, "The target never moved to its new path");
  await editCurve(before);
  await waitForPaint(sample => changed(baseline[0], sample[0]) === 0 && changed(baseline[1], sample[1]) === 0, "The authored target did not return to the original path");
  await page.mouse.move(oldPoint.x, oldPoint.y);
  await waitForPaint(sample => changed(baseline[0], sample[0]) > 16, "The pointer never highlighted the authored target");

  await editCurve(after);
  const settled = await waitForPaint(sample => changed(neutral[0], sample[0]) === 0 && changed(neutral[1], sample[1]) === 0, "The target stayed highlighted after moving away from the stationary pointer");
  assert.deepEqual(parseCurve(await field.inputValue()), after);
  const stableBox = await canvas.boundingBox();
  assert.deepEqual(stableBox, box, "The viewport moved while the pointer was stationary");

  await page.mouse.move(newPoint.x, newPoint.y);
  const reentered = await waitForPaint(sample => changed(settled[1], sample[1]) > 16, "Moving to the new target did not highlight it");
  await leave();
  const cleared = await waitForPaint(sample => changed(settled[1], sample[1]) === 0, "Leaving the new target did not restore the stationary paint");
  return { outcome: "passed", oldPoint, newPoint, channelsAfterReenter: changed(settled[1], reentered[1]), channelsAfterLeave: changed(settled[1], cleared[1]) };
}
