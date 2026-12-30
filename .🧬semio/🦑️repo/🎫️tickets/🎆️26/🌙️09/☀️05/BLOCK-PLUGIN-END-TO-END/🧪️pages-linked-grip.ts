import assert from "node:assert/strict";
import { chromium } from "playwright";
import { panVisibleCanvas, readCanvasTransform, watchCanvasTransform } from "./🧪️canvas-transform.ts";
import fixture from "./🔣️block5d-linked-grip.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const url = new URL("/block5d/", origin);
url.searchParams.set("example", fixture.example);
const target = `grip:${fixture.grip.id}`;

const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await watchCanvasTransform(page, "window:block5d-board");
  assert.ok((await page.goto(url.href))?.ok());
  const board = page.locator('[data-surface-id="window:block5d-board"]:visible').first();
  const world = page.locator('[data-surface-id="window:block5d-world"]:visible').first();
  const canvas = board.locator("canvas").first();
  await Promise.all([canvas.waitFor({ timeout: 45_000 }), world.locator("canvas").first().waitFor({ timeout: 45_000 })]);
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });

  const marker = await page.waitForFunction(({ target, part, id }) => {
    const world = document.querySelector('[data-surface-id="window:block5d-world"]');
    const markers = JSON.parse(world?.getAttribute("data-vortices-json") ?? "[]");
    return markers.find((value: { interactionId?: string; fullId?: string }) => value.interactionId === target && value.fullId === `${part}:${id}`);
  }, { target, part: fixture.partId, id: fixture.grip.id }, { timeout: 15_000 });
  const { position, direction, radius, color } = await marker.jsonValue();
  assert.deepEqual({ position, direction, radius }, { position: fixture.grip.position, direction: fixture.grip.direction, radius: fixture.grip.radius3d });

  if (process.env.SEMIO_EXPECT_LINKED_GRIP_COLOR === "1") {
    assert.equal(color, fixture.grip.worldColor);
  }

  const row = page.locator(`[role="treeitem"][data-ui-node-key="${target}"]:visible`);
  if (!await row.count()) {
    const panelName = /^(Artifact|Document)$/;
    const panel = page.getByRole("treeitem", { name: panelName }).or(page.getByRole("button", { name: panelName })).first();
    await panel.click({ timeout: 10_000 });
    const collapsed = page.locator('[role="treeitem"][data-ui-node-key="block5d-play-document.grips"][aria-expanded="false"]');
    if (await collapsed.count()) await collapsed.click();
  }
  await row.waitFor({ timeout: 10_000 });
  assert.notEqual(await row.getAttribute("aria-selected"), "true");

  const bounds = await panVisibleCanvas(page, canvas, fixture.camera.x * fixture.camera.zoom / 4, fixture.camera.y * fixture.camera.zoom / 4, 4);
  const planX = fixture.grip.radius2d * Math.cos(fixture.grip.angle);
  const planY = fixture.grip.radius2d * Math.sin(fixture.grip.angle);
  const before = await readCanvasTransform(page, "window:block5d-board");
  assert.ok(before);
  const destination = await canvas.evaluate((el) => {
    const r = el.getBoundingClientRect();
    for (const x of [0.75, 0.65, 0.55, 0.45, 0.35, 0.25]) for (const y of [0.5, 0.35, 0.65, 0.25, 0.75]) {
      const point = { x: r.left + r.width * x, y: r.top + r.height * y };
      if (document.elementFromPoint(point.x, point.y) === el) return point;
    }
    return null;
  });
  assert.ok(destination);
  const projectedX = bounds.x + bounds.width / 2 + (planX - before.x) * before.zoom;
  const projectedY = bounds.y + bounds.height / 2 + (planY - before.y) * before.zoom;
  await panVisibleCanvas(page, canvas, (destination.x - projectedX) / 4, (destination.y - projectedY) / 4, 4);
  const camera = await readCanvasTransform(page, "window:block5d-board");
  assert.ok(camera);
  const beforeClick = await world.getAttribute("data-guest-selection-json");
  const clickX = bounds.x + bounds.width / 2 + (planX - camera.x) * camera.zoom;
  const clickY = bounds.y + bounds.height / 2 + (planY - camera.y) * camera.zoom;
  const hit = await page.evaluate(({ x, y }) => { const el = document.elementFromPoint(x, y); return { tag: el?.tagName, surface: el?.closest('[data-surface-id]')?.getAttribute('data-surface-id') }; }, { x: clickX, y: clickY });
  assert.equal(hit.surface, "window:block5d-board", JSON.stringify({ clickX, clickY, hit }));
  await page.mouse.click(
    clickX,
    clickY,
  );
  try {
    await row.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 10_000 });
  } catch (error) {
    const currentCamera = await readCanvasTransform(page, "window:block5d-board");
    console.error(JSON.stringify({ bounds, camera, currentCamera, planX, planY, clickX, clickY, hit, beforeClick, guest: await world.getAttribute('data-guest-selection-json'), painted: await world.getAttribute('data-selection-json'), selected: await page.locator('[aria-selected="true"]').evaluateAll(els => els.map(el => ({key: el.getAttribute('data-ui-node-key'), text: el.textContent}))) }));
    throw error;
  }
  try {
    await page.waitForFunction(({ target, part, id }) => {
      const world = document.querySelector('[data-surface-id="window:block5d-world"]');
      const guest = JSON.parse(world?.getAttribute("data-guest-selection-json") ?? "{}");
      const displayed = JSON.parse(world?.getAttribute("data-selection-json") ?? "{}");
      const markerSelected = JSON.parse(world?.getAttribute("data-vortices-json") ?? "[]")
        .some((marker: { interactionId?: string; selected?: boolean }) => marker.interactionId === target && marker.selected === true);
      return markerSelected && [guest, displayed].every(({ selectedIds = [] }) =>
        selectedIds.includes(target) || selectedIds.includes(`${part}:${id}`));
    }, { target, part: fixture.partId, id: fixture.grip.id }, { timeout: 10_000 });
  } catch (error) {
    console.error(JSON.stringify({ guest: await world.getAttribute("data-guest-selection-json"), painted: await world.getAttribute("data-selection-json"), vortices: await world.getAttribute("data-vortices-json"), treeSelected: await row.getAttribute("aria-selected") }));
    throw error;
  }
  console.log(`Block 5D plan, document tree and World confirmed ${target}`);
} finally {
  await browser.close();
}
