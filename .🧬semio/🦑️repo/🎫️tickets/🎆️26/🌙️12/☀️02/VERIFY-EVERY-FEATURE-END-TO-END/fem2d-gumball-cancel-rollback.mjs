import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const origin = "http://127.0.0.1:6248/?plugin=fem2d&role=editor";
const out = fileURLToPath(new URL("./🗑️generated/fem2d-gumball-cancel-rollback/", import.meta.url));
const app = { ...APPS["2d"], url: origin };
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });

try {
  await ctx.init();
  await ctx.boot();
  await ctx.toSummary();
  assert.ok((await ctx.pickAt(app.nodeA)).ok);
  const selected = await ctx.selection();
  assert.equal(selected.id, "ridge");
  const coordinates = async () => {
    const x = await ctx.field("X", ["node.x"]);
    const y = await ctx.field("Y", ["node.y"]);
    assert.ok(x && y);
    return [Number(await ctx.readField(x)), Number(await ctx.readField(y))];
  };
  const initial = await coordinates();
  const caption = await ctx.caption();
  await ctx.util("Transform");
  await ctx.soloOption("Move", ["Move", "Rotate", "Scale Axes", "Uniform Scale"]);
  const handle = ctx.page.locator('.semio-canvas-2d-host svg[aria-hidden="true"] circle.pointer-events-auto.cursor-ew-resize');
  await handle.waitFor({ state: "visible", timeout: 15000 });
  assert.equal(await handle.count(), 1);
  const handleBox = await handle.boundingBox();
  assert.ok(handleBox);
  const x = handleBox.x + handleBox.width / 2;
  const y = handleBox.y + handleBox.height / 2;
  assert.ok(await handle.evaluate((node, point) => document.elementFromPoint(point.x, point.y) === node, { x, y }));
  console.log(JSON.stringify({ phase: "move-handle", x, y, handleBox }));

  await ctx.hover(x, y, 1200);
  await ctx.page.evaluate(() => {
    window.addEventListener("pointerdown", event => {
      window.femCancelPointer = { target: event.target, id: event.pointerId, type: event.pointerType };
    }, { capture: true, once: true });
  });
  await ctx.page.mouse.down();
  await ctx.page.waitForTimeout(300);
  for (let step = 1; step <= 12; step++) {
    await ctx.page.mouse.move(x + step * 5, y);
    await ctx.page.waitForTimeout(100);
  }
  const pointer = await ctx.page.evaluate(() => {
    const { target, id, type } = window.femCancelPointer;
    const captured = target.hasPointerCapture(id);
    const preview = Boolean(target.ownerSVGElement?.querySelector('circle[r="3"][fill="var(--warning-border)"]'));
    target.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, pointerId: id, pointerType: type, isPrimary: true }));
    return { id, type, tag: target.tagName, captured, preview };
  });
  assert.equal(pointer.type, "mouse");
  assert.equal(pointer.tag, "circle");
  assert.equal(pointer.captured, true);
  assert.equal(pointer.preview, true);
  await ctx.page.mouse.up();
  await ctx.page.mouse.move(2, 2);
  assert.ok(await ctx.solved(30000) >= 0);
  const afterCancel = await coordinates();
  assert.deepEqual(afterCancel, initial);
  assert.equal((await ctx.selection()).id, selected.id);
  assert.equal(await ctx.caption(), caption);
  assert.equal(await ctx.page.locator('.semio-canvas-2d-host svg circle[r="3"][fill="var(--warning-border)"]').count(), 0);

  await ctx.drag(x, y, x + 60, y, { n: 12, dt: 100, hover: 1200 });
  const movedMs = await ctx.until(async () => (await coordinates()).some((value, i) => value !== initial[i]), 30000, 300);
  const afterCommit = await coordinates();
  console.log(JSON.stringify({ initial, afterCancel, afterCommit, pointer, movedMs, caption, console: ctx.consoleSince(0) }));
  assert.ok(movedMs >= 0, "a real follow-up release commits a move on the same handle");
  assert.ok(await ctx.solved(100000) >= 0);
  assert.equal(ctx.consoleSince(0).fatal, 0);
} finally {
  await browser.close();
}
