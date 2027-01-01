/** 📐️ Exercises actual packed CAD pages from transient box geometry through commit, history and reload. */
import assert from "node:assert/strict";
import { PNG } from "pngjs";
import { finishBoxWithPointer } from "./box-height-browser.mjs";
import { boxFootprint, boxFootprintMoved } from "./box-preview-footprint.mjs";
import { previewPixelEvidence } from "./box-preview-pixels.mjs";
import { close, session, shape, sleep } from "./checks-lib.mjs";
import { drawnPoint } from "./drawn-points.mjs";

const s = await session(process.argv[2]);
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const ids = () => s.page.locator(shape).evaluateAll(([host]) => {
  const rows = host?.dataset.instancesJson;
  return rows ? JSON.parse(rows).map(object => object.id).sort() : null;
});
const previews = () => s.page.locator(shape).evaluateAll(([host]) =>
  JSON.parse(host?.dataset.engagementPreviewJson ?? "[]").filter(item => item.role === "preview" && item.kind !== "label"));
const originPoint = [95, 320];
const firstPoint = [150, 342];
const nextPoint = [170, 348];

/** 📸️ Samples the actual compositor output at the foot of the Box, with prompts and HTML annotations hidden during capture. */
async function boxPixelCapture() {
  const drawing = s.page.locator(`${shape} canvas:visible`);
  const bounds = await drawing.boundingBox();
  assert.ok(bounds?.width && bounds?.height, "The Shape viewport has no visible drawing canvas");
  const points = await Promise.all([originPoint, firstPoint, nextPoint].map(point => drawnPoint(s.page, ...point)));
  const span = (axis, start, size) => {
    const values = points.map(point => point[axis]);
    return [Math.ceil(Math.max(start, Math.min(...values) - 16)),
      Math.floor(Math.min(start + size, Math.max(...values) + 16))];
  };
  const [x, right] = span(0, bounds.x, bounds.width);
  const [y, bottom] = span(1, bounds.y, bounds.height);
  const clip = { x, y, width: right - x, height: bottom - y };
  assert.ok(clip.width >= 16 && clip.height >= 16, "The Box footprint is outside the visible Shape drawing");
  const style = `body * { visibility: hidden !important; } ${shape} canvas { visibility: visible !important; }`;
  return async () => {
    await s.page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    const camera = await s.page.locator(shape).getAttribute("data-viewport-camera-json");
    assert.ok(camera, "The Shape viewport did not expose a camera for the pixel witness");
    const image = PNG.sync.read(await s.page.screenshot({ clip, scale: "css", style, timeout: 5000 }));
    return { image, camera };
  };
}

const until = async (label, observe) => {
  const start = performance.now();
  while (performance.now() - start < 15000) {
    const observed = await observe();
    if (observed) return { observed, elapsed: Math.round(performance.now() - start) };
    await sleep(100);
  }
  throw new Error(label + " did not arrive");
};
try {
  const start = performance.now();
  await s.open();
  const before = await ids();
  assert.ok(before?.length > 0);
  console.log("Booted with", before.length, "objects after", Math.round(performance.now() - start), "ms");
  await s.page.keyboard.press("Shift+B");
  await s.click(...originPoint);
  await s.page.mouse.move(...firstPoint);
  const first = await until("Unique ground-plane Box footprint", async () => boxFootprint(await previews()));
  const capture = await boxPixelCapture();
  const firstFrame = await capture();
  await s.page.mouse.move(...nextPoint);
  const second = await until("Box footprint moved with its originating corner fixed", async () => {
    const footprint = boxFootprint(await previews());
    return boxFootprintMoved(first.observed, footprint) ? footprint : null;
  });
  const nextFrame = await capture();
  assert.deepEqual(await ids(), before);
  await s.page.keyboard.press("Escape");
  await until("Preview cancellation", async () => (await ids()) !== null && !(await previews()).length);
  const frames = [firstFrame, nextFrame, await capture(), await capture()];
  assert.ok(frames.every(frame => frame.camera === firstFrame.camera), "Shape camera changed during the Box pixel witness");
  const [firstImage, nextImage, clearedImage, settledImage] = frames.map(frame => frame.image);
  const visual = previewPixelEvidence(firstImage, nextImage, clearedImage, settledImage);
  assert.ok(visual.passed, "Composited Box preview did not draw, move and clear: " + JSON.stringify(visual.interiorPixels));
  assert.deepEqual(await ids(), before);
  console.log("Transient box footprint", first.observed.extent, "changed to", second.observed.extent, "around", first.observed.origin, "in", second.elapsed, "ms and cleared on Escape");
  console.log("Composited Box footprint", JSON.stringify(visual.interiorPixels));

  await s.page.keyboard.press("Shift+B");
  await until("Box start prompt after Escape", async () => /first corner/iu.test(await s.step()));
  await s.click(95, 320);
  await until("Box footprint prompt", async () => /opposite corner/iu.test(await s.step()));
  await s.click(150, 342);
  await until("Box height prompt", async () => /height/iu.test(await s.step()));
  const committed = await finishBoxWithPointer(s, { x: 150, y: 342 }, before, ids);
  console.log("Committed Box with trusted pointer height", committed.height, "at", committed.point);
  await s.page.keyboard.press(`${modifier}+z`);
  await until("Undo of that object", async () => JSON.stringify(await ids()) === JSON.stringify(before));
  await s.page.keyboard.press(`${modifier}+Shift+z`);
  await until("Redo of the same object", async () => JSON.stringify(await ids()) === JSON.stringify(committed.ids));
  await s.reload();
  assert.deepEqual(await ids(), committed.ids);
  assert.equal(await s.stopped(), null);
  console.log("Commit, undo, redo and reload preserved exact object identities");
} catch (error) {
  const [step, objects] = await Promise.allSettled([s.step(), ids()]);
  console.log("Box failure", JSON.stringify({ step: step.value, objectCount: objects.value?.length, logs: s.logs }));
  throw error;
} finally {
  await s.close();
  await close();
}
