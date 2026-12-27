/** 📐️ Exercises actual packed CAD pages from transient box geometry through commit, history and reload. */
import assert from "node:assert/strict";
import { finishBoxWithPointer } from "./box-height-browser.mjs";
import { boxFootprint, boxFootprintMoved } from "./box-preview-footprint.mjs";
import { close, session, shape, sleep } from "./checks-lib.mjs";

const s = await session(process.argv[2]);
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const ids = () => s.page.locator(shape).evaluateAll(([host]) => {
  const rows = host?.dataset.instancesJson;
  return rows ? JSON.parse(rows).map(object => object.id).sort() : null;
});
const previews = () => s.page.locator(shape).evaluateAll(([host]) =>
  JSON.parse(host?.dataset.engagementPreviewJson ?? "[]").filter(item => item.role === "preview" && item.kind !== "label"));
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
  await s.click(95, 320);
  await s.page.mouse.move(150, 342);
  const first = await until("Unique ground-plane Box footprint", async () => boxFootprint(await previews()));
  await s.page.mouse.move(170, 348);
  const second = await until("Box footprint moved with its originating corner fixed", async () => {
    const footprint = boxFootprint(await previews());
    return boxFootprintMoved(first.observed, footprint) ? footprint : null;
  });
  assert.deepEqual(await ids(), before);
  await s.page.keyboard.press("Escape");
  await until("Preview cancellation", async () => (await ids()) !== null && !(await previews()).length);
  assert.deepEqual(await ids(), before);
  console.log("Transient box footprint", first.observed.extent, "changed to", second.observed.extent, "around", first.observed.origin, "in", second.elapsed, "ms and cleared on Escape");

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
