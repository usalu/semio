import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";
import sharp from "sharp";
import law from "./pages-animation-preview-law.json" with { type: "json" };

export function changedAnimationSamples(before: Uint8Array, after: Uint8Array): number {
  assert.equal(before.byteLength, law.extent ** 2 * 3);
  assert.equal(after.byteLength, before.byteLength);
  let changed = 0;
  for (let offset = 0; offset < before.byteLength; offset += 3) {
    const delta = Math.abs(before[offset]! - after[offset]!)
      + Math.abs(before[offset + 1]! - after[offset + 1]!)
      + Math.abs(before[offset + 2]! - after[offset + 2]!);
    if (delta >= law.channelDelta) changed++;
  }
  return changed;
}

export async function verifyAnimationPreview(page: Page, canvas: Locator, transport: Locator) {
  const timeline = transport.getByRole("slider", { name: "Time", exact: true });
  const world = page.locator(".semio-world-3d-host").first();
  const cameraAttribute = "data-viewport-camera-json";
  const camera = await world.getAttribute(cameraAttribute);
  assert.ok(camera, "The animation preview has no active camera");
  const capture = async (key: "Home" | "End", time: number) => {
    await timeline.press(key, { timeout: 20_000 });
    await page.waitForFunction(time => {
      const timeline = document.querySelector('[data-slot="rig-transport"] [role="slider"][aria-label="Time"]');
      const value = timeline?.getAttribute("aria-valuenow");
      return value != null && Number(value) === time;
    }, time, { timeout: 15_000 });
    await page.evaluate(async () => {
      for (let frame = 0; frame < 4; frame++) await new Promise(requestAnimationFrame);
    });
    const pixels = await sharp(await canvas.screenshot({ timeout: 10_000 }))
      .resize(law.extent, law.extent, { fit: "fill" }).removeAlpha().raw().toBuffer();
    assert.equal(await world.getAttribute(cameraAttribute), camera, "Seeking changed the preview camera");
    return pixels;
  };
  const first = await capture("Home", law.start);
  const last = await capture("End", law.end);
  const restored = await capture("Home", law.start);
  const moved = changedAnimationSamples(first, last);
  const drift = changedAnimationSamples(first, restored);
  assert.ok(moved >= law.minimumMovedSamples, `Seeking the translation changed only ${moved} viewport samples`);
  assert.ok(drift <= law.maximumRestoreDrift, `Seeking back changed ${drift} viewport samples at the same time`);
  return { moved, drift };
}
