import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({ channel: process.argv[2] ?? "chrome" });
try {
  const page = await browser.newPage({ viewport: { width: 240, height: 180 }, deviceScaleFactor: 1 });
  await page.setContent('<style>body{margin:0}canvas{display:block}</style><canvas width="240" height="180"></canvas>');
  const canvas = page.locator("canvas");
  const pixels = async () => {
    const png = await canvas.screenshot();
    return page.evaluate(async data => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const sample = document.createElement("canvas");
      sample.width = image.naturalWidth;
      sample.height = image.naturalHeight;
      const context = sample.getContext("2d")!;
      context.drawImage(image, 0, 0);
      return Array.from(context.getImageData(0, 0, sample.width, sample.height).data);
    }, png.toString("base64"));
  };
  await canvas.evaluate(element => {
    const context = (element as HTMLCanvasElement).getContext("2d")!;
    context.fillStyle = "#fff";
    context.fillRect(0, 0, 240, 180);
  });
  const blank = await pixels();
  await canvas.evaluate(element => {
    const context = (element as HTMLCanvasElement).getContext("2d")!;
    context.fillStyle = "#2040c0";
    context.beginPath();
    context.moveTo(40, 140);
    context.lineTo(120, 25);
    context.lineTo(200, 140);
    context.closePath();
    context.fill();
  });
  const painted = await pixels();
  const changed = painted.reduce((count, value, index) => count + (index % 4 === 0 && value !== blank[index] ? 1 : 0), 0);
  assert.ok(changed > 8000 && changed < 11000, `unexpected painted area: ${changed}`);
  assert.equal(blank[4 * (10 * 240 + 10)], painted[4 * (10 * 240 + 10)]);
  assert.notEqual(blank[4 * (80 * 240 + 120)], painted[4 * (80 * 240 + 120)]);
  console.log(`Synthetic control: ${changed} triangle pixels differ from the blank canvas`);
} finally {
  await browser.close();
}
