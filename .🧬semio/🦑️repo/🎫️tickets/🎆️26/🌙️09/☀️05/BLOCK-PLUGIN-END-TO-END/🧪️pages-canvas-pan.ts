import assert from "node:assert/strict";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
const diff = (left: Buffer, right: Buffer) => {
  const a = PNG.sync.read(left), b = PNG.sync.read(right);
  assert.equal(a.width, b.width); assert.equal(a.height, b.height);
  let changed = 0;
  for (let i = 0; i < a.data.length; i += 4) if (a.data[i] !== b.data[i] || a.data[i + 1] !== b.data[i + 1] || a.data[i + 2] !== b.data[i + 2]) changed++;
  return changed;
};
try {
  for (const [route, surface] of [["block2d", "window:block2d-board"], ["block5d", "window:block5d-board"]] as const) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
    try {
      const page = await context.newPage(), url = new URL(`/${route}/`, origin);
      url.searchParams.set("example", forest.example);
      assert.ok((await page.goto(url.href))?.ok());
      const canvas = page.locator(`[data-surface-id="${surface}"] canvas:visible`).first();
      await canvas.waitFor({ timeout: 45_000 });
      await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
      await page.waitForTimeout(1000);
      const rect = await canvas.boundingBox(); assert.ok(rect && rect.width > 100 && rect.height > 100);
      const first = await canvas.screenshot(); await page.waitForTimeout(300); const before = await canvas.screenshot();
      const baseline = diff(first, before);
      const x = rect.x + rect.width * .35, y = rect.y + rect.height * .4;
      await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 80, y, { steps: 8 }); await page.mouse.up();
      await page.waitForTimeout(500); const after = await canvas.screenshot();
      const changed = diff(before, after);
      assert.ok(changed > baseline + 100, `${route}: ${changed} changed pixels against ${baseline} baseline`);
      console.log(`${route}: pan changed ${changed} canvas pixels; baseline drift ${baseline}`);
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
