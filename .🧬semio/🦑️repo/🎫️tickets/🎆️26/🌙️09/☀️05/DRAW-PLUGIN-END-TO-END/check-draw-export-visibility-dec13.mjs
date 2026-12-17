import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { SaxesParser } from "saxes";
import sharp from "sharp";

const [output, fixture] = process.argv.slice(2);
const examples = JSON.parse(await readFile(fixture, "utf8"));
const trace = examples.find(row => row.name === "actual traced geometry is a Boolean operand");
const image = examples.find(row => row.name === "affine image selection").expected.nodes[0];
const source = trace.document.assets.source;
const resultId = trace.expectedGeometry.id;
const { samples, width: rasterWidth, height: rasterHeight } = source;
const width = 40, height = 32;
const svgNamespace = "http://www.w3.org/2000/svg";
const linkNamespace = "http://www.w3.org/1999/xlink";
const prefix = "data:image/png;base64,";
const rgba = Buffer.from(samples.flat());
const pixels = bytes => sharp(bytes).ensureAlpha().raw().toBuffer();
const png = await sharp(rgba, { raw: { width: rasterWidth, height: rasterHeight, channels: 4 } }).png().toBuffer();
const fill = "#" + trace.document.layers[0].attributes.fill.color.slice(0, 3)
    .map(component => Math.round(component * 255).toString(16).padStart(2, "0")).join("");
const cells = samples.flatMap(([r, g, b, alpha], index) =>
    (r + g + b) / 765 >= trace.document.layers[0].params.threshold && alpha
        ? ['<rect x="' + index % rasterWidth + '" y="' + Math.floor(index / rasterWidth) + '" width="1" height="1" fill="' + fill + '"/>']
        : []).join("");

const browser = await chromium.launch({ headless: true, executablePath: process.env.DRAW_ORACLE_CHROMIUM,
    args: ["--renderer-process-limit=1"] });
const outputs = new Map();
try {
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
    const faults = [];
    page.on("pageerror", error => faults.push(error.message));
    const screenshot = async bytes => {
        await page.goto("data:image/svg+xml;base64," + bytes.toString("base64"), { waitUntil: "load" });
        return pixels(await page.screenshot({ omitBackground: true }));
    };
    for (const [phase, visible] of [["direct-visible", true], ["direct-hidden", false], ["nested-hidden", false]]) {
        const caps = [1, 7, 4096];
        const [svg, ...repeated] = await Promise.all(caps.map(cap => readFile(join(output, phase + "-" + cap + ".svg"))));
        assert.ok(repeated.every(bytes => bytes.equals(svg)));
        outputs.set(phase, svg);
        const ids = [];
        let href;
        const xml = new SaxesParser({ xmlns: true });
        xml.on("opentag", tag => {
            if (tag.local === "svg") assert.equal(tag.uri, svgNamespace);
            if (tag.local === "g") ids.push(tag.attributes["data-layer-id"]?.value);
            if (tag.local === "image") {
                assert.equal(href, undefined);
                href = Object.values(tag.attributes).find(attribute =>
                    attribute.local === "href" && attribute.uri === linkNamespace)?.value;
            }
        });
        xml.write(svg.toString("utf8")).close();
        assert.deepEqual(ids, [...(visible ? [trace.document.layers[0].id] : []), "visible-image", resultId]);
        assert.ok(href?.startsWith(prefix));
        const decoded = await sharp(Buffer.from(href.slice(prefix.length), "base64")).ensureAlpha().raw()
            .toBuffer({ resolveWithObject: true });
        assert.deepEqual([decoded.info.width, decoded.info.height, decoded.info.channels], [rasterWidth, rasterHeight, 4]);
        assert.deepEqual(decoded.data, rgba);
        const boolean = trace.oracle.paths[0];
        const expected = Buffer.from([
            '<svg xmlns="' + svgNamespace + '" xmlns:xlink="' + linkNamespace + '" width="40" height="32" viewBox="-8 -8 40 32">',
            visible ? cells : "",
            '<image transform="matrix(' + image.transform.join(" ") + ')" width="' + image.content.width + '" height="' +
                image.content.height + '" preserveAspectRatio="none" xlink:href="' + prefix + png.toString("base64") + '"/>',
            '<path fill="' + fill + '" transform="matrix(' + boolean.matrix.join(" ") + ')" d="' + boolean.d + '"/>',
            "</svg>",
        ].join(""));
        assert.deepEqual(await pixels(svg), await pixels(expected));
        assert.deepEqual(await screenshot(svg), await screenshot(expected));
        console.log(phase, createHash("sha256").update(svg).digest("hex"),
            width * height + " pixels match Sharp and Chromium " + browser.version());
    }
    assert.ok(outputs.get("direct-hidden").equals(outputs.get("nested-hidden")));
    assert.deepEqual(faults, []);
} finally {
    await browser.close();
}
