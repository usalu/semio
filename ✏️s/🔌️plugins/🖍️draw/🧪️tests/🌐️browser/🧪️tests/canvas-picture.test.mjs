import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium } from "playwright";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import { canvasPixelsV1 } from "../📷️canvas-picture.mjs";

test("canvas pixels ignore overlapping UI and preserve draw and undo", async () => {
  const law = JSON.parse(await readFile(new URL("./canvas-picture.json", import.meta.url), "utf8"));
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    await page.setContent('<canvas></canvas><div id="overlay" style="position:absolute;left:8px;top:8px;width:16px;height:16px"></div>');
    const canvas = page.locator("canvas");
    await canvas.evaluate((element, row) => {
      element.width = row.width; element.height = row.height;
      element.getContext("2d").fillStyle = row.background;
      element.getContext("2d").fillRect(0, 0, row.width, row.height);
    }, law);
    const before = await canvasPixelsV1(canvas);
    await page.locator("#overlay").evaluate((element, color) => { element.style.background = color; }, law.overlay);
    assert.deepEqual(await canvasPixelsV1(canvas), before);
    await canvas.evaluate((element, color) => { const ctx = element.getContext("2d"); ctx.fillStyle = color; ctx.fillRect(4, 4, 8, 8); }, law.drawing);
    const after = await canvasPixelsV1(canvas);
    assert.notDeepEqual(after, before);
    const image = await loadImage(after), target = createCanvas(law.width, law.height), ctx = target.getContext("2d");
    ctx.drawImage(image, 0, 0);
    assert.deepEqual([...ctx.getImageData(5, 5, 1, 1).data], [255, 0, 0, 255]);
    await canvas.evaluate((element, color) => { const ctx = element.getContext("2d"); ctx.fillStyle = color; ctx.fillRect(4, 4, 8, 8); }, law.background);
    assert.deepEqual(await canvasPixelsV1(canvas), before);
  } finally { await browser.close(); }
});
