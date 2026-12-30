/** 🛑️ Exercises the actual Raster pending-import bar under reduced motion. */
import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import { offerPictureFixtureV1, patternImage, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";

type Gate = { emptyExample(page: Page): Promise<void> };
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 📶️ The actual indeterminate import cue remains visible and still until the import settles. */
export async function verifyRasterReducedMotion(page: Page, gate: Gate): Promise<void> {
  assert.equal(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches), true, "The browser context must request reduced motion");
  await gate.emptyExample(page);
  const image = await patternImage(2000, 2000, "jpeg");
  const composite = page.locator('[data-surface-id$=":raster-composite"]').first();
  const bar = page.locator('[data-paint2d-pending-import] progress[data-slot="progress-bar"]:indeterminate');
  try {
    assert.match(await offerPictureFixtureV1(page, "reduced-motion.jpg", "image/jpeg", image), /^fed reduced-motion[.]jpg /u);
    await bar.first().waitFor({ state: "visible", timeout: limit });
    const cue = bar.first();
    assert.equal(await cue.getAttribute("aria-label"), "reduced-motion.jpg");
    const style = await cue.evaluate(element => {
      const own = getComputedStyle(element);
      const track = getComputedStyle(element, "::-webkit-progress-bar");
      return { own: own.animationName, track: track.animationName, opacity: own.opacity, width: element.getBoundingClientRect().width, height: element.getBoundingClientRect().height };
    });
    assert.equal(style.own, "none");
    assert.equal(style.track, "none", "The indeterminate track must stop animating under reduced motion");
    assert.ok(Number(style.opacity) > 0 && style.width > 0 && style.height > 0, "The progress cue must remain visible");
    const first = await cue.screenshot();
    await page.waitForTimeout(150);
    const second = await cue.screenshot();
    const a = await sharp(first).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const b = await sharp(second).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const colors = new Set<string>();
    for (let i = 0; i < a.data.length; i += 4) colors.add(a.data.subarray(i, i + 4).toString("hex"));
    assert.ok(colors.size > 1, "The cue must paint a visible band against its track");
    assert.deepEqual(a.info, b.info);
    assert.deepEqual(a.data, b.data, "The visible cue must remain pixel-still");
    const deadline = Date.now() + limit;
    while (true) {
      const layers = JSON.parse(await composite.getAttribute("data-layers-json") ?? "[]") as unknown[];
      if (layers.length === 2 && await page.locator('[data-paint2d-pending-import]').count() === 0) break;
      assert.ok(Date.now() < deadline, "The real import must settle into a second layer and retire its cue");
      await page.waitForTimeout(250);
    }
  } finally {
    await releasePictureFixturesV1(page);
  }
}
