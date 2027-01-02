import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import sharp from "sharp";

const require = createRequire(resolve(process.argv[2], "🧭️journeys.mjs"));
const { chromium, webkit } = require("playwright");
const fixture = JSON.parse(await readFile(resolve("🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode", "🧪️tests", "🧫️fixtures", "exif.json"), "utf8"));
const source = Buffer.from(fixture.rows[0].data);
const rgb = await sharp(source).flatten({ background: "white" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
const samples = [];
for (const format of process.argv.slice(3).length ? process.argv.slice(3) : ["webp"]) {
  for (const orientation of [1, 2, 6, 8]) {
    const encoder = sharp(rgb.data, { raw: rgb.info }).withMetadata({ orientation });
    const input = format === "jpeg" ? await encoder.jpeg({ quality: 100, chromaSubsampling: "4:4:4" }).toBuffer()
      : format === "png" ? await encoder.png().toBuffer() : await encoder.webp({ lossless: true }).toBuffer();
    const meta = await sharp(input).metadata();
    if (meta.orientation !== orientation) { console.log(format, orientation, "no encoded orientation"); continue; }
    const raw = await sharp(input).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const upright = await sharp(input).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    samples.push({
      format, orientation, source: input.toString("base64"),
      raw: { w: raw.info.width, h: raw.info.height, data: [...raw.data] },
      upright: { w: upright.info.width, h: upright.info.height, data: [...upright.data] },
    });
  }
}
for (const engine of [chromium, webkit]) {
  const browser = await engine.launch(engine === chromium ? { executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" } : {});
  try {
    const page = await browser.newPage();
    const results = await page.evaluate(async samples => {
      const treatments = [
        ["default", ""],
        ["inlineNone", 'style="image-orientation:none"'],
        ["attributeNone", 'image-orientation="none"'],
        ["fromImage", 'style="image-orientation:from-image"'],
      ];
      async function distance(format, source, attributes, expected) {
        const { w, h, data } = expected;
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><image width="${w}" height="${h}" ${attributes} preserveAspectRatio="none" href="data:image/${format};base64,${source}"/></svg>`;
        const image = new Image();
        image.src = "data:image/svg+xml;base64," + btoa(svg);
        await image.decode();
        const canvas = new OffscreenCanvas(w, h);
        const context = canvas.getContext("2d");
        context.drawImage(image, 0, 0);
        const observed = context.getImageData(0, 0, w, h).data;
        return Array.from(observed).filter((value, i) => value !== data[i]).length;
      }
      const result = [];
      for (const { format, orientation, source, raw, upright } of samples) {
        for (const [treatment, attributes] of treatments) {
          result.push([format, orientation, treatment, await distance(format, source, attributes, raw), await distance(format, source, attributes, upright)]);
        }
      }
      return result;
    }, samples);
    for (const result of results) console.log(engine.name(), ...result);
    assert.ok(results.filter(([format, orientation]) => format === "webp" && orientation === 1).every(([, , , raw, upright]) => raw === 0 && upright === 0));
  } finally {
    await browser.close();
  }
}
