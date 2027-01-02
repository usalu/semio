/** 🖼️ Observes bitmap allocation and unchanged world placement in actual browsers. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium, webkit } from "playwright";
import sharp from "sharp";

const bundle = await readFile(process.argv[2], "utf8");
const specimens = await Promise.all([[2400, 1200], [300, 180]].map(async ([width, height]) => ({
  width, height,
  data: (await sharp({ create: { width, height, channels: 3, background: "#2475a0" } }).png().toBuffer()).toString("base64"),
})));
const point = { x: 101, y: 80 };
for (const engine of [chromium, webkit]) test(`${engine.name()} imports one positioned raster before any extra bitmap decode`, { timeout: 15000 }, async () => {
  const browser = await engine.launch({ timeout: 10000, ...(engine === chromium ? { channel: "chrome" } : {}) });
  try {
    const page = await browser.newPage();
    const result = await page.evaluate(async ({ bundle, specimens, point }) => {
      const url = URL.createObjectURL(new Blob([bundle], { type: "text/javascript" }));
      const { planDroppedFilesV1, droppedSizeV1 } = await import(url);
      URL.revokeObjectURL(url);
      const files = specimens.map(({ data }, index) => new File([Uint8Array.from(atob(data), value => value.charCodeAt(0))], `image-${index}.png`, { type: "image/png" }));
      const native = createImageBitmap, decoded = [];
      window.createImageBitmap = async (file, ...args) => {
        const bitmap = await native(file, ...args);
        decoded.push([bitmap.width, bitmap.height]);
        return bitmap;
      };
      const run = async selection => {
        const steps = await planDroppedFilesV1(selection, point, droppedSizeV1, false);
        return { steps: steps.map(step => [step.kind, step.file.name, step.args]), decoded: decoded.splice(0) };
      };
      return { single: await run(files.slice(0, 1)), pair: await run(files) };
    }, { bundle, specimens, point });
    assert.deepEqual(result.single, { steps: [["import", "image-0.png", point]], decoded: [] });
    assert.deepEqual(result.pair, {
      steps: [["import", "image-0.png", point], ["import", "image-1.png", { x: point.x + (2400 + 300) / 2 + 16, y: point.y }]],
      decoded: [[specimens[0].width, specimens[0].height], [specimens[1].width, specimens[1].height]],
    });
  } finally { await browser.close(); }
});
