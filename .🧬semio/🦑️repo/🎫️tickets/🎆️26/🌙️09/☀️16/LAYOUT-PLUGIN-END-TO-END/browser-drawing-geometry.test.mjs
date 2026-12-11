import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { drawingSvgGeometry } from "./browser-drawing-geometry.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const fixture = JSON.parse(readFileSync(join(ticket, "browser-drawing-geometry.json"), "utf8"));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage();
  const baseline = await page.evaluate(drawingSvgGeometry, fixture.before);
  const added = await page.evaluate(drawingSvgGeometry, fixture.committed);
  const reopened = await page.evaluate(drawingSvgGeometry, fixture.reopened);
  assert.deepEqual(baseline, fixture.initialGeometry);
  assert.deepEqual(added, fixture.committedGeometry);
  assert.deepEqual(reopened, added);
  await assert.rejects(page.evaluate(drawingSvgGeometry, fixture.invalid), /valid SVG/);

  const raster = source => sharp(Buffer.from(source)).flatten({ background: "#ffffff" }).raw().toBuffer();
  const [beforePixels, afterPixels, reopenedPixels] = await Promise.all([
    raster(fixture.before), raster(fixture.committed), raster(fixture.reopened),
  ]);
  assert.notDeepEqual(beforePixels, afterPixels);
  assert.deepEqual(afterPixels, reopenedPixels);
  console.log("Chromium SVG geometry and independent sharp pixels agree on the added shape and reopened drawing.");
} finally {
  await browser.close();
}
