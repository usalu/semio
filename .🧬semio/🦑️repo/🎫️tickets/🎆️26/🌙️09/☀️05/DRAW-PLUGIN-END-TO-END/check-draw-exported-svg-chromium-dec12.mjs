import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import sharp from "sharp";

const width = 384;
const height = 384;
const browser = await chromium.launch({ headless: true });
try {
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
    const faults = [];
    page.on("pageerror", error => faults.push(error.message));
    await page.goto(pathToFileURL(resolve(process.argv[2])).href, { waitUntil: "load" });
    const source = await page.evaluate(() => {
        const image = document.querySelector("image");
        return {
            namespace: document.documentElement.namespaceURI,
            data: image?.getAttributeNS("http://www.w3.org/1999/xlink", "href"),
            extent: [document.documentElement.width.baseVal.value, document.documentElement.height.baseVal.value],
        };
    });
    assert.equal(source.namespace, "http://www.w3.org/2000/svg");
    assert.deepEqual(source.extent, [width, height]);
    assert.ok(source.data.startsWith("data:image/png;base64,"));
    const rendered = await sharp(await page.screenshot({ clip: { x: 0, y: 0, width, height } }))
        .ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([rendered.info.width, rendered.info.height, rendered.info.channels], [width, height, 4]);
    const expected = Buffer.alloc(width * height * 4);
    for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
            const offset = (y * width + x) * 4;
            expected[offset] = x & 255;
            expected[offset + 1] = y & 255;
            expected[offset + 2] = (x ^ y) & 255;
            expected[offset + 3] = 255;
        }
    }
    assert.deepEqual(rendered.data, expected);
    assert.deepEqual(faults, []);
    console.log(`Chromium ${browser.version()}: all ${width * height} rendered SVG pixels match the fixture`);
} finally {
    await browser.close();
}
