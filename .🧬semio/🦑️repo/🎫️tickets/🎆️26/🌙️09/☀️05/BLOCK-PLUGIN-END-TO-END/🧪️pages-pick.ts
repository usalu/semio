import assert from "node:assert/strict";
import { chromium } from "playwright";
import { watchCanvasTransform, readCanvasTransform, panVisibleCanvas } from "./🧪️canvas-transform.ts";
import fixture from "./🔣️block2d-pick.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));

const url = new URL("/block2d/", origin);
url.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await watchCanvasTransform(page, "window:block2d-board");
  assert.ok((await page.goto(url.href))?.ok());
  const board = page.locator('[data-surface-id="window:block2d-board"][data-drawing-surface]:visible').first();
  const canvas = board.locator("canvas").first();
  await canvas.waitFor({ timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });

  const row = page.locator(`[role="treeitem"][data-ui-node-key="${fixture.expected.rowKey}"]:visible`);
  if (!await row.count()) {
    const panelName = /^(Artifact|Document)$/;
    const panel = page.getByRole("treeitem", { name: panelName }).or(page.getByRole("button", { name: panelName })).first();
    await panel.click({ timeout: 10_000 });
    const collapsed = page.locator('[role="treeitem"][data-ui-node-key="block2d-play-document.handles"][aria-expanded="false"]');
    if (await collapsed.count()) await collapsed.click();
  }
  await row.waitFor({ timeout: 10_000 });
  assert.notEqual(await row.getAttribute("aria-selected"), "true");

  const initialCamera = await readCanvasTransform(page, "window:block2d-board");
  const bounds = await panVisibleCanvas(page, canvas, fixture.panPixels[0]! / 2, fixture.panPixels[1]! / 2, 2);
  const [worldX, worldY] = fixture.pickWorld as [number, number];
  await page.mouse.click(bounds.x + bounds.width / 2 + worldX * fixture.camera.zoom, bounds.y + bounds.height / 2 + worldY * fixture.camera.zoom);
  try {
    await row.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 10_000 });
  } catch (error) {
    const currentCamera = await readCanvasTransform(page, "window:block2d-board");
    const selected = await page.locator('[role="treeitem"][aria-selected="true"][data-ui-node-key]').evaluateAll(rows => rows.map(row => row.getAttribute("data-ui-node-key")));
    console.error(JSON.stringify({ bounds, initialCamera, currentCamera, selected }));
    throw error;
  }
  console.log(`Block 2D board selected ${fixture.expected.id} in the accessible document tree`);
} finally {
  await browser.close();
}
