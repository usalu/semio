import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";

/** ⏩️ Ctrl+Z a given time after a slider drag ends: whether the drag is taken back. usage: SOURCING_URL=… bun journeys/probe-quick-undo-dec29.ts */
const SLAB = "wood-slabs-clt-160-5s";
const browser = await chromium.launch();
for (const wait of [0, 200, 1000, 3000]) {
  const editor = await open(browser, "en");
  const { page } = editor;
  await editor.select(SLAB);
  if (!(await editor.reveal("sourcing-field-length-slider").then(() => true, () => false))) {
    const read = async () => (await editor.details().innerText()).replace(/\s+/gu, " ").slice(0, 260);
    console.log(`wait ${wait} details lack the field:`, await read());
    await page.screenshot({ path: `/Users/ueli/t/s26-work/details-${wait}.png` });
    await page.waitForTimeout(8000);
    console.log("8 s later:", await read());
    await page.context().close();
    continue;
  }
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!, track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  const before = await editor.value("sourcing-field-length");
  await page.mouse.move(thumb.x + thumb.width / 2, thumb.y + thumb.height / 2);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * 0.8, thumb.y + thumb.height / 2, { steps: 12 });
  await page.waitForTimeout(1200);
  await page.mouse.up();
  const end = Date.now();
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.waitForTimeout(wait);
  await page.keyboard.press("ControlOrMeta+z");
  const seen: string[] = [];
  let last = "";
  while (Date.now() - end < 15_000) {
    const value = await editor.value("sourcing-field-length").catch(() => "?");
    if (value !== last) seen.push(`${Date.now() - end}:${last = value}`);
    await page.waitForTimeout(50);
  }
  console.log(`wait ${wait} before ${before} seen ${seen.join(" ")}`);
  await page.context().close();
}
await browser.close();
