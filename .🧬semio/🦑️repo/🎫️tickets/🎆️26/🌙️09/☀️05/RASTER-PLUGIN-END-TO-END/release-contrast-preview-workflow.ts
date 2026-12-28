import assert from "node:assert/strict";
import sharp from "sharp";
import type { Page } from "playwright";

/** 🎛️ Check live contrast preview, committed pixels, and undo on a selected neutral adjustment layer. */
export async function verifyRasterContrast(page: Page): Promise<void> {
  const canvas = page.locator('[data-surface-id$=":raster-composite"] canvas').first();
  const contrast = page.locator('input[id$=".contrast.input"]:visible').first();
  await canvas.waitFor({ state: "visible", timeout: 90000 });
  await contrast.waitFor({ state: "visible", timeout: 30000 });
  assert.equal(Number(await contrast.inputValue()), 0, "The selected adjustment must start neutral");
  const png = async () => {
    const bytes = await page.evaluate(async () => {
      const h = (window as any).__h;
      const file = await h.exportAs("PNG");
      if (!file) throw new Error("PNG export failed");
      return Array.from(new Uint8Array(await file[1].arrayBuffer()));
    });
    return sharp(Buffer.from(bytes)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  };
  const original = await png();
  if (!(await contrast.isVisible())) await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
  await contrast.waitFor({ state: "visible" });
  assert.equal(await contrast.getAttribute("min"), "-100", "Contrast must use the signed percentage control");
  assert.equal(await contrast.getAttribute("max"), "100", "Contrast must use the signed percentage control");
  await contrast.focus();
  await page.waitForTimeout(300);
  const imageRegion = async () => {
    const screenshot = await canvas.screenshot();
    const { width, height } = await sharp(screenshot).metadata();
    if (!width || !height) throw new Error("Canvas screenshot has no extent");
    return sharp(screenshot).extract({ left: Math.floor(width / 4), top: Math.floor(height / 4), width: Math.floor(width / 2), height: Math.floor(height / 2) }).png().toBuffer();
  };
  const before = await imageRegion();
  await contrast.fill("25");
  await page.waitForFunction(() => Number((document.querySelector('input[id$=".contrast.input"]:not([hidden])') as HTMLInputElement | null)?.value) === 25);
  let preview = before;
  for (let attempt = 0; attempt < 30 && preview.equals(before); attempt++) {
    await page.waitForTimeout(100);
    preview = await imageRegion();
  }
  assert(!preview.equals(before), "Contrast edit should visibly preview before leaving the field");
  const projected = await page.locator('[data-surface-id$=":raster-composite"]').first().getAttribute("data-layers-json");
  const adjustments = JSON.parse(projected ?? "[]") as { kind?: string; adjustmentKind?: string; params?: { contrast?: number } }[];
  assert.ok(adjustments.some(layer => layer.kind === "adjustment" && layer.adjustmentKind === "brightnessContrast" && layer.params?.contrast === 0.25), "The painting surface must show the exact live contrast");
  assert.ok(await contrast.evaluate(input => document.activeElement === input), "The contrast field must still own focus during the preview");
  await contrast.press("Tab");
  const adjusted = await png();
  assert.deepEqual(adjusted.info, original.info);
  const visible = [];
  for (let i = 0; i < original.data.length; i += 4) if (original.data[i + 3] === 255) visible.push(i);
  assert(visible.length > 0, "Fixture needs opaque pixels");
  const count = Math.min(visible.length, 4096);
  const samples = Array.from({ length: count }, (_, index) => visible[Math.floor(index * visible.length / count)]);
  const rgb = Buffer.alloc(count * 3);
  samples.forEach((offset, index) => original.data.copy(rgb, index * 3, offset, offset + 3));
  const oracle = await sharp(rgb, { raw: { width: count, height: 1, channels: 3 } }).linear(2, -127.5).raw().toBuffer();
  let changed = 0;
  samples.forEach((offset, index) => {
    for (let channel = 0; channel < 3; channel++) {
      const actual = adjusted.data[offset + channel];
      assert(Math.abs(actual - oracle[index * 3 + channel]) <= 1, "Contrast must match Sharp within one rounding unit");
      if (actual !== original.data[offset + channel]) changed++;
    }
  });
  assert(changed > 0, "Fixture must expose a contrast change");
  for (let i = 3; i < original.data.length; i += 4) assert.equal(adjusted.data[i], original.data[i], "Contrast preserves alpha");
  const undo = await page.evaluate(async () => (window as any).__h.menu("Edit", "Undo"));
  assert.equal(undo, "ok", "Undo must be reachable");
  assert.deepEqual((await png()).data, original.data, "Undo must restore original pixels");
}
