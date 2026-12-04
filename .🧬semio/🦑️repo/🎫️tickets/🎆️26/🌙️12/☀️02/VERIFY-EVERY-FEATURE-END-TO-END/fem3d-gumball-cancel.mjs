import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const preview = new URL(process.argv[2] ?? "http://127.0.0.1:6249/?plugin=fem3d&role=editor");
assert.equal(preview.protocol, "http:");
assert.equal(preview.hostname, "127.0.0.1");
const url = preview.href;
const out = fileURLToPath(new URL("./🗑️generated/fem3d-gumball-cancel/", import.meta.url));
const app = { ...APPS["3d"], url };
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });
try {
  await ctx.init();
  await ctx.boot();
  const model = ctx.page.locator('.semio-world-3d-host[data-surface-id*="model"][data-instances-json]').first();
  const picked = await ctx.selectRow(app.rows.node, { group: "Nodes" });
  assert.ok(picked.ok);
  const selected = picked.sel.id;
  const position = () => model.evaluate((element, id) => {
    const instances = JSON.parse(element.dataset.instancesJson);
    const node = instances.find(row => row.interactionGranularityId === "node" && (row.label === id || row.id === id));
    return node?.position ?? null;
  }, selected);
  const initial = await position();
  assert.ok(initial, "selected node is present in the Model projection");
  const moved = current => current?.some((coordinate, axis) => Math.abs(coordinate - initial[axis]) > 1e-6);
  const caption = await ctx.caption();
  await ctx.util("Transform");
  await ctx.optionsLayout();
  await ctx.soloOption("Move", ["Move", "Move Planes", "Rotate", "Scale Axes", "Uniform Scale"]);

  const handlePoint = async () => {
    const projected = () => model.evaluate(element => {
      const points = JSON.parse(element.dataset.gumballHits ?? "[]");
      const tip = points.find(row => row.kind === "moveX");
      const origin = points.find(row => row.kind === "origin");
      const rect = element.querySelector("canvas")?.getBoundingClientRect() ?? element.getBoundingClientRect();
      return tip && origin ? { tip, origin, left: rect.left, top: rect.top } : null;
    });
    assert.ok(await ctx.until(projected, 15000, 200) >= 0);
    const { tip, origin, left, top } = await projected();
    const dx = tip.sx - origin.sx;
    const dy = tip.sy - origin.sy;
    assert.ok(Math.hypot(dx, dy) > 10);
    const length = Math.hypot(dx, dy);
    const probes = [];
    for (const scale of [1, 1.1, 0.9, 1.2, 0.8, 1.3, 0.7, 0.6, 0.5]) for (const offset of [0, -6, 6, -12, 12]) {
      const point = [left + origin.sx + dx * scale - dy * offset / length, top + origin.sy + dy * scale + dx * offset / length];
      await ctx.page.mouse.move(...point);
      await ctx.page.waitForTimeout(70);
      const hit = await model.getAttribute("data-gumball-handle-hit");
      probes.push({ point, hit });
      if (hit === "moveX") return { x: point[0], y: point[1], dx, dy };
    }
    console.log(JSON.stringify({ phase: "handle-missed", tip, origin, left, top, probes }));
    assert.fail("the authored Move X handle is hit by the actual pointer");
  };

  const start = await handlePoint();
  console.log(JSON.stringify({ phase: "handle", selected, initial, start }));
  await ctx.page.evaluate(() => {
    window.addEventListener("pointerdown", event => {
      window.fem3dCancelPointer = { target: event.target, id: event.pointerId, type: event.pointerType };
    }, { capture: true, once: true });
  });
  const drag = async point => {
    const factor = 65 / Math.hypot(point.dx, point.dy);
    await ctx.page.mouse.move(point.x, point.y);
    await ctx.page.mouse.down();
    assert.ok(await ctx.until(async () => (await model.getAttribute("data-gumball-drag-handle")) === "moveX", 5000, 100) >= 0);
    for (let step = 1; step <= 12; step++) {
      await ctx.page.mouse.move(point.x + point.dx * factor * step / 12, point.y + point.dy * factor * step / 12);
      await ctx.page.waitForTimeout(100);
    }
  };

  await drag(start);
  const streamedAt = await ctx.until(async () => moved(await position()), 15000, 200);
  assert.ok(streamedAt >= 0, "the dragged pose is streamed to the document before cancellation");
  const streamedPosition = await position();
  const pointer = await ctx.page.evaluate(() => {
    const { target, id, type } = window.fem3dCancelPointer;
    target.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, pointerId: id, pointerType: type, isPrimary: true }));
    return { tag: target.tagName, id, type };
  });
  await ctx.page.mouse.up();
  await ctx.page.mouse.move(2, 2);
  assert.ok(await ctx.until(async () => (await model.getAttribute("data-gumball-drag-handle")) === null, 15000, 200) >= 0);
  const observedPositions = [];
  for (let sample = 0; sample < 16; sample++) {
    await ctx.page.waitForTimeout(500);
    observedPositions.push(await position());
  }
  const afterCancel = observedPositions.at(-1);
  console.log(JSON.stringify({ phase: "cancel", pointer, initial, streamedPosition, streamedAt, afterCancel, observedPositions, caption: await ctx.caption(), console: ctx.consoleSince(0) }));
  assert.deepEqual(afterCancel, initial, "pointer cancellation preserves the authored Model coordinates");
  assert.equal((await ctx.selection()).id, selected);
  assert.equal(await ctx.caption(), caption);

  await drag(await handlePoint());
  await ctx.page.mouse.up();
  const changedAt = await ctx.until(async () => moved(await position()), 35000, 300);
  assert.ok(changedAt >= 0, "an ordinary release on the same handle commits the Move X");
  await ctx.page.waitForTimeout(8000);
  assert.ok(await ctx.solved(100000) >= 0);
  const afterMove = await position();
  console.log(JSON.stringify({ phase: "follow-up-release", changedAt, afterMove, caption: await ctx.caption() }));
  assert.ok(Math.abs(afterMove[0] - initial[0]) > 1e-6);
  assert.ok(Math.abs(afterMove[1] - initial[1]) < 1e-6 && Math.abs(afterMove[2] - initial[2]) < 1e-6);
  assert.equal(ctx.consoleSince(0).fatal, 0);
} finally {
  await browser.close();
}
