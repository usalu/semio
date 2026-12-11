/** 🖱️ Drives exact held-pointer Drawing retirement and a positive commit on WGPU. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { gestureCornerWitness } from "./browser-drawing-gesture.mjs";
import { drawingSvgGeometry } from "./browser-drawing-geometry.mjs";
import { waitForProjection } from "./browser-projection.mjs";

export function drawingGestureCorners([x, y, w, h], { x: left, y: top, width, height }) {
  const relative = (fx, fy) => [x + w * fx, y + h * fy];
  const start = relative(0.43, 0.42), end = relative(0.57, 0.57);
  const local = ([px, py]) => [px - left, py - top];
  const [a, b] = [local(start), local(end)];
  assert.ok([a, b].every(([px, py]) => px >= 12 && py >= 12 && px <= width - 12 && py <= height - 12), "Drawing corners fit the canvas viewport");
  return { start, end, witness: { width, height, start: a, end: b } };
}

export function drawingShapeAdditions(before, after) {
  const remaining = after.slice();
  for (const shape of before) {
    const index = remaining.indexOf(shape);
    if (index < 0) return null;
    remaining.splice(index, 1);
  }
  return remaining;
}

/** 🟨️ Detects the gold rectangle edge and translucent fill near the actual drag bounds. */
export function rectanglePaintWitness(before, after, bounds) {
  const corner = gestureCornerWitness(before, after, bounds);
  const sx = before.info.width / bounds.width, sy = before.info.height / bounds.height;
  const nearbyGold = (x, y, radius = 3) => {
    const right = Math.min(before.info.width, Math.ceil((x + radius) * sx));
    const bottom = Math.min(before.info.height, Math.ceil((y + radius) * sy));
    for (let row = Math.max(0, Math.floor((y - radius) * sy)); row < bottom; row++) {
      for (let column = Math.max(0, Math.floor((x - radius) * sx)); column < right; column++) {
        const i = (row * before.info.width + column) * 4;
        const dr = after.data[i] - before.data[i], dg = after.data[i + 1] - before.data[i + 1], db = after.data[i + 2] - before.data[i + 2];
        if (dr - db >= 6 && dg - db >= 5 && after.data[i] + 3 >= after.data[i + 1]) return true;
      }
    }
    return false;
  };
  const [x0, y0] = bounds.start, [x1, y1] = bounds.end;
  const span = [0.2, 0.35, 0.5, 0.65, 0.8];
  const row = y => span.filter(t => nearbyGold(x0 + t * (x1 - x0), y)).length;
  const column = x => span.filter(t => nearbyGold(x, y0 + t * (y1 - y0))).length;
  const inside = [0.38, 0.62].flatMap(tx => [0.38, 0.62].map(ty => nearbyGold(x0 + tx * (x1 - x0), y0 + ty * (y1 - y0))));
  return { ...corner, edges: [row(y0), row(y1), column(x0), column(x1)], inside: inside.filter(Boolean).length, outside: row(y0 - 8) + row(y1 + 8) + column(x0 - 8) + column(x1 + 8) };
}

export const paintedRectangle = result => result.start >= 4 && result.end >= 4 && result.edges.every(count => count >= 3) && result.inside >= 3 && result.outside <= 2;
export const clearedRectangle = result => result.start < 4 && result.end < 4 && result.edges.every(count => count <= 2) && result.inside <= 1;

export async function runDrawingRetirement({ page, canvas, scene, prepare, chooseTool, setPan, svg }) {
  const sharp = createRequire(import.meta.url)("sharp");
  await canvas.evaluate(element => {
    const witness = { sequence: 0, held: null, released: null, cancelled: null };
    element.layoutDrawingPointerWitness = witness;
    element.addEventListener("pointerdown", event => {
      if (!event.isTrusted || !event.isPrimary || event.button !== 0) return;
      witness.held = { id: event.pointerId, sequence: ++witness.sequence };
    }, true);
    for (const [type, field] of [["pointerup", "released"], ["pointercancel", "cancelled"]]) {
      window.addEventListener(type, event => {
        if (!event.isTrusted || witness.held?.id !== event.pointerId) return;
        witness[field] = witness.held;
        witness.held = null;
      }, true);
    }
  });
  const pointer = () => canvas.evaluate(element => element.layoutDrawingPointerWitness);
  const decode = bytes => sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const capture = async () => decode(await canvas.screenshot());
  const geometry = async label => page.evaluate(drawingSvgGeometry, (await svg(label)).toString("utf8"));
  const baseline = await geometry("baseline");
  const options = { pause: milliseconds => page.waitForTimeout(milliseconds), timeout: 45000 };
  const begin = async () => {
    await prepare();
    const box = await canvas.boundingBox();
    assert.ok(box, "Blueprint canvas is visible");
    const { start, end, witness } = drawingGestureCorners((await scene(box)).rect, box);
    for (const point of [start, end]) {
      assert.equal(await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.id, point), "semio-wgpu-canvas", "Drawing corner reaches the WGPU canvas");
    }
    await page.mouse.move(...start);
    const before = await capture();
    await page.mouse.down();
    const { held } = await pointer();
    assert.ok(held && Number.isInteger(held.id), "trusted primary pointer is held on Blueprint");
    await page.mouse.move(...end, { steps: 6 });
    const read = async () => rectanglePaintWitness(before, await capture(), witness);
    return { read, end, held };
  };
  const retire = async (label, switchTo, switchBack) => {
    const { read, end, held } = await begin();
    const draft = await waitForProjection(label + " painted draft", read, paintedRectangle, options);
    await switchTo();
    const cleared = await waitForProjection(label + " removes both draft corners while held", read, clearedRectangle, options);
    assert.deepEqual((await pointer()).held, held, label + " kept the original DOM pointer held");
    await switchBack();
    assert.deepEqual((await pointer()).held, held, label + " kept the original DOM pointer through switch-back");
    await page.mouse.move(end[0] + 1, end[1]);
    await page.mouse.up();
    assert.deepEqual((await pointer()).released, held, label + " releases the same trusted pointer");
    assert.deepEqual(await geometry(label), baseline, label + " release preserves exported geometry");
    await waitForProjection(label + " released without reappearing draft", read, clearedRectangle, options);
    return { draftObserved: true, switchWhilePointerHeld: true, releaseAfterSwitchBack: true, svgGeometryUnchanged: true, draft, cleared };
  };
  const toolRetirement = await retire("tool-switch", () => chooseTool("shapeEllipse", "Page Ellipse"), () => chooseTool("shapeRect", "Page Rectangle"));
  const panRetirement = await retire("pan-switch", () => setPan("true"), () => setPan("false"));
  const { read, held } = await begin();
  const draft = await waitForProjection("fresh rectangle paints both corners", read, paintedRectangle, options);
  await page.mouse.up();
  assert.deepEqual((await pointer()).released, held, "fresh rectangle receives its trusted pointer-up");
  const committed = await waitForProjection("fresh rectangle is exported once", () => geometry("fresh"), actual => drawingShapeAdditions(baseline, actual)?.length === 1, { ...options, timeout: 120000 });
  return { toolRetirement, panRetirement, freshGesture: { previewObserved: true, releaseAddedExactlyOneShape: true, draft, added: drawingShapeAdditions(baseline, committed) } };
}
