import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { SaxesParser } from "saxes";
import sharp from "sharp";

const [output, fixture, size] = process.argv.slice(2);
const medium = size === "medium";
const caps = medium ? [512, 4096] : [1, 7, 4096];
const name = medium ? "medium" : "scoped";
const samples = await Promise.all(caps.map(cap => readFile(join(output, `${name}-${cap}.svg`))));
const [svg] = samples;
assert.ok(samples.every(sample => sample.equals(svg)));
const examples = JSON.parse(await readFile(fixture, "utf8"));
const trace = examples.find(row => row.name === "actual traced geometry is a Boolean operand");
const source = medium ? { width: 384, height: 384 } : trace.document.assets.source;
const path = trace.oracle.paths[0];
const image = examples.find(row => row.name === "affine image selection").expected.nodes[0];
const [left, top, width, height] = medium ? [0, 0, 416, 416] : [-8, -8, 40, 32];
const imageMatrix = medium ? [1, 0, 0, 1, 0, 0] : image.transform;
const imageSize = medium ? source : image.content;
const pathMatrix = medium ? [1, 0, 0, 1, 400, 400] : path.matrix;

const ids = [];
let href;
let paths = 0;
const xml = new SaxesParser({ xmlns: true });
xml.on("opentag", tag => {
    if (tag.local === "svg") assert.equal(tag.uri, "http://www.w3.org/2000/svg");
    if (tag.local === "g") ids.push(tag.attributes["data-layer-id"]?.value);
    if (tag.local === "path") paths++;
    if (tag.local === "image") {
        assert.equal(href, undefined);
        href = Object.values(tag.attributes).find(attribute => {
            return attribute.local === "href" && attribute.uri === "http://www.w3.org/1999/xlink";
        })?.value;
    }
});
xml.write(svg.toString("utf8")).close();
assert.deepEqual(ids, ["visible-image", trace.expectedGeometry.id]);
assert.equal(paths, 1);
const prefix = "data:image/png;base64,";
assert.ok(href?.startsWith(prefix));
const rgba = medium ? Buffer.alloc(source.width * source.height * 4) : Buffer.from(source.samples.flat());
if (medium) for (let y = 0; y < source.height; y++) for (let x = 0; x < source.width; x++) {
    const offset = (y * source.width + x) * 4;
    rgba[offset] = x & 255;
    rgba[offset + 1] = y & 255;
    rgba[offset + 2] = (x ^ y) & 255;
    rgba[offset + 3] = 255;
}
const decoded = await sharp(Buffer.from(href.slice(prefix.length), "base64")).ensureAlpha().raw()
    .toBuffer({ resolveWithObject: true });
assert.deepEqual([decoded.info.width, decoded.info.height, decoded.info.channels], [source.width, source.height, 4]);
assert.deepEqual(decoded.data, rgba);

const png = await sharp(rgba, { raw: { width: source.width, height: source.height, channels: 4 } }).png().toBuffer();
const expected = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${width}" height="${height}" viewBox="${left} ${top} ${width} ${height}">
  <image transform="matrix(${imageMatrix.join(" ")})" width="${imageSize.width}" height="${imageSize.height}" preserveAspectRatio="none" xlink:href="${prefix + png.toString("base64")}"/>
  <path fill="#f00" transform="matrix(${pathMatrix.join(" ")})" d="${path.d}"/>
</svg>`);
const pixels = bytes => sharp(bytes).ensureAlpha().raw().toBuffer();
const rendered = await pixels(svg);
assert.equal(rendered.length, width * height * 4);
assert.deepEqual(rendered, await pixels(expected));

const executablePath = process.env.DRAW_ORACLE_CHROMIUM;
const browser = await chromium.launch({ headless: true, executablePath });
try {
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
    const faults = [];
    page.on("pageerror", error => faults.push(error.message));
    const screenshot = async bytes => {
        await page.goto(`data:image/svg+xml;base64,${bytes.toString("base64")}`, { waitUntil: "load" });
        return pixels(await page.screenshot({ omitBackground: true }));
    };
    assert.deepEqual(await screenshot(svg), await screenshot(expected));
    assert.deepEqual(faults, []);
    console.log(`Matched ${source.width * source.height} decoded PNG pixels and ${width * height} composed SVG pixels in Sharp and Chromium ${browser.version()}`);
} finally {
    await browser.close();
}
console.log(`SHA-256 ${createHash("sha256").update(svg).digest("hex")} at Work caps ${caps.join(", ")}`);
