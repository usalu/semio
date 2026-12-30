import assert from "node:assert/strict";
import { renderedColourBoundsV1, worldPointFromColourBoundsV1 } from "./🎯️pixel-target.mjs";
import fixture from "./🖊️coalesced-pen.json" with { type: "json" };

const point = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);

/** 📐️ Tests the exported path against an independently tessellated ordered zigzag. */
export function assertPenPathV1(layer, expected, tolerance) {
  const t = layer.transform;
  assert.deepEqual([t.scaleX, t.scaleY, t.rotation, t.shear], [1, 1, 0, 0]);
  const world = ([x, y]) => [x + t.x, y + t.y], curve = [];
  let previous;
  for (const segment of layer.segments) {
    if (segment.kind === "move") { previous = world(segment.to); curve.push(previous); continue; }
    assert(previous && Array.isArray(segment.to), "The stroke must contain traversable geometry");
    const end = world(segment.to), start = previous;
    if (segment.kind === "line") {
      for (let step = 1; step <= 64; step++) curve.push(point(start, end, step / 64));
    } else if (segment.kind === "cubic") {
      const a = world(segment.ctrl1), b = world(segment.ctrl2);
      for (let step = 1; step <= 128; step++) {
        const u = step / 128, one = point(start, a, u), two = point(a, b, u), three = point(b, end, u);
        curve.push(point(point(one, two, u), point(two, three, u), u));
      }
    } else assert.fail(`Unexpected stroke segment ${segment.kind}`);
    previous = end;
  }
  assert(curve.length > 1);
  assert(distance(curve[0], expected[0]) <= tolerance, "The stroke starts at the press");
  assert(distance(curve.at(-1), expected.at(-1)) <= tolerance, "The stroke ends at release");
  let at = 0;
  for (const target of expected.slice(1, -1)) {
    const found = curve.findIndex((candidate, index) => index >= at && distance(candidate, target) <= tolerance);
    assert(found >= at, `The stroke must pass the ordered coalesced point ${target}`);
    at = found;
  }
}

/** 🖊️ Delivers one Chrome pen pointermove with coalesced samples through the mounted canvas. */
export async function coalescedPenJourneyV1(draw, colour) {
  await draw.rectangle(fixture.anchor, 1);
  await draw.recolour();
  const baseline = await draw.saved(), [reference] = JSON.parse(baseline).layers;
  assert.equal(reference.kind, "shape");
  const t = reference.transform, { x, y, width, height } = reference.rect;
  assert.deepEqual([t.scaleX, t.scaleY, t.rotation, t.shear], [1, 1, 0, 0]);
  const world = [[t.x + x, t.y + y], [t.x + x + width, t.y + y + height]];
  await draw.key("Shift+1");
  const picture = await draw.picture(), painted = await renderedColourBoundsV1(picture, colour);
  const frame = await draw.canvas.evaluate(canvas => { const { x, y, width, height } = canvas.getBoundingClientRect(); return { x, y, width, height, pixelWidth: canvas.width, pixelHeight: canvas.height }; });
  assert(painted.left > 1 && painted.top > 1 && painted.right < frame.pixelWidth - 2 && painted.bottom < frame.pixelHeight - 2, "Calibration rectangle must be visible");
  const positions = await Promise.all(fixture.points.map(draw.at));
  const expected = positions.map(position => worldPointFromColourBoundsV1({ painted, frame, world }, position));
  const tolerance = fixture.tolerancePixels * Math.max(width / (painted.right - painted.left + 1), height / (painted.bottom - painted.top + 1));
  await draw.key("b");
  await draw.keyboardReady("pencil");
  const delivery = await draw.canvas.evaluate((canvas, { positions, pressure }) => {
    const id = 19, common = { bubbles: true, cancelable: true, composed: true, pointerId: id, pointerType: "pen", isPrimary: true };
    let calls = 0;
    const sample = (position, force, buttons = 1) => new PointerEvent("pointermove", { ...common, clientX: position[0], clientY: position[1], button: -1, buttons, pressure: force });
    canvas.dispatchEvent(new PointerEvent("pointerdown", { ...common, clientX: positions[0][0], clientY: positions[0][1], button: 0, buttons: 1, pressure: 0.15 }));
    const middle = positions.slice(1, -1).map((position, index) => sample(position, pressure[index]));
    const last = positions.at(-1), move = sample(last, 0.9);
    if (typeof move.getCoalescedEvents !== "function") throw new Error("Chrome coalesced events API required");
    Object.defineProperty(move, "getCoalescedEvents", { value: () => { calls++; return [...middle, move]; } });
    canvas.dispatchEvent(move);
    canvas.dispatchEvent(new PointerEvent("pointerup", { ...common, clientX: last[0], clientY: last[1], button: 0, buttons: 0, pressure: 0 }));
    return { calls, count: middle.length + 1, nativeApi: typeof PointerEvent.prototype.getCoalescedEvents === "function" };
  }, { positions, pressure: fixture.pressure });
  assert.deepEqual(delivery, { calls: 1, count: fixture.points.length - 1, nativeApi: true }, "Canvas must request the coalesced pen samples");
  await draw.counts(2);
  const paths = JSON.parse(await draw.saved()).layers.filter(layer => layer.kind === "path");
  assert.equal(paths.length, 1, "The coalesced pen gesture creates one path");
  assertPenPathV1(paths[0], expected, tolerance);
  return { delivery, samples: expected, tolerance };
}
