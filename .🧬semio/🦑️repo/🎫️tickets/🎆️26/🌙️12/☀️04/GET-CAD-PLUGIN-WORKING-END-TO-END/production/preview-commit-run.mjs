/** 📐️ Exercises actual packed CAD pages from transient box geometry through commit, history and reload. */
import assert from "node:assert/strict";
import { close, session, shape, sleep } from "./checks-lib.mjs";

const s = await session(process.argv[2]);
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const ids = async () => (await s.snap()).map(object => object.id);
const previews = () => s.page.locator(shape).evaluate(host =>
  JSON.parse(host.dataset.engagementPreviewJson ?? "[]").filter(item => item.role === "preview" && item.kind !== "label"));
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
  console.log("Booted with", before.length, "objects after", Math.round(performance.now() - start), "ms");
  assert.ok(before.length > 0);
  await s.page.keyboard.press("Shift+B");
  await s.click(95, 320);
  await s.page.mouse.move(150, 342);
  const first = await until("Box preview", async () => {
    const items = await previews();
    return items.length > 0 ? items : false;
  });
  await s.page.mouse.move(170, 348);
  const second = await until("Updated box preview", async () => {
    const items = await previews();
    return items.length > 0 && JSON.stringify(items) !== JSON.stringify(first.observed) ? items : false;
  });
  assert.deepEqual(await ids(), before);
  await s.page.keyboard.press("Escape");
  await until("Preview cancellation", async () => !(await previews()).length);
  assert.deepEqual(await ids(), before);
  console.log("Transient box geometry changed with the pointer in", second.elapsed, "ms and cleared on Escape");

  await s.box(95, 320);
  const committed = await until("One committed object", async () => {
    const current = await ids();
    return current.length === before.length + 1 && before.every(id => current.includes(id)) ? current : false;
  });
  await s.page.keyboard.press(`${modifier}+z`);
  await until("Undo of that object", async () => JSON.stringify(await ids()) === JSON.stringify(before));
  await s.page.keyboard.press(`${modifier}+Shift+z`);
  await until("Redo of the same object", async () => JSON.stringify(await ids()) === JSON.stringify(committed.observed));
  await s.reload();
  assert.deepEqual(await ids(), committed.observed);
  assert.equal(await s.stopped(), null);
  console.log("Commit, undo, redo and reload preserved exact object identities");
} finally {
  await s.close();
  await close();
}
