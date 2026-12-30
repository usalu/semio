import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { chromium, webkit } from "playwright";
const file = process.argv[2];
const { base64, dimensions } = JSON.parse(readFileSync(file, "utf8"));
const engine = process.env.TENDER_BROWSER || "chromium";
const browser = await (engine === "webkit" ? webkit.launch() : chromium.launch({ channel: "chrome" }));
try {
  const page = await browser.newPage();
  const result = await page.evaluate(async (data) => {
    const bytes = Uint8Array.from(atob(data), (v) => v.charCodeAt(0));
    const url = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
    const image = new Image();
    image.src = url;
    await image.decode();
    URL.revokeObjectURL(url);
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    return [image.naturalWidth, image.naturalHeight, ...context.getImageData(0, 0, 1, 1).data];
  }, base64);
  assert.deepEqual(result, [...dimensions, 18, 76, 137, 255]);
  console.log(engine + " decoded the fixture to the expected dimensions and pixel.");
} finally {
  await browser.close();
}
