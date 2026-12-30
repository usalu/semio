/** 🖼️ Checks verbatim JPEG XObjects, color transforms and display geometry with independent decoders. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import sharp from "sharp";
import { blake3 } from "@noble/hashes/blake3.js";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";

const [fixture, output, mode = "--reference"] = process.argv.slice(2);
const spec = JSON.parse(await readFile(fixture, "utf8"));
const {pixelWidth: columns, pixelHeight: rows, sheetPt, marginPt, quadrants, gray, tolerance} = spec;
const [width, height] = sheetPt;
function imagePlacement(margin) {
    const placedWidth = width - 2 * margin;
    const placedHeight = margin === 0 ? height : placedWidth * rows / columns;
    if (margin) assert.ok(placedHeight < height - 2 * margin);
    return [placedWidth, 0, 0, placedHeight, margin, (height - placedHeight) / 2];
}
const createCanvas = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas").createCanvas;
await mkdir(output, {recursive: true});
const app0 = Buffer.from([255, 224, 0, 16, 74, 70, 73, 70, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0]);
const canonical = bytes => fixtureMarkers(bytes).some(([marker]) => marker === 0xe0) ? bytes
    : Buffer.concat([bytes.subarray(0, 2), app0, bytes.subarray(2)]);
async function writeSource(label, bytes) {
    await writeFile(join(output, label + ".jpg"), bytes);
    await writeFile(join(output, label + ".address.txt"), "blake3:" + Buffer.from(blake3(bytes)).toString("hex"));
}
assert.deepEqual(sheetPt.map(side => Math.ceil(side * 300 / 72)), [columns, rows]);

function raster(width, height, colors) {
    const data = Buffer.alloc(width * height * 3);
    const channels = colors.map(color => Buffer.from(color));
    for (let y = 0; y < height; y++) {
        const lower = y >= Math.floor(height / 2) ? 2 : 0;
        const split = (y * width + Math.floor(width / 2)) * 3;
        data.fill(channels[lower], y * width * 3, split);
        data.fill(channels[lower + 1], split, (y + 1) * width * 3);
    }
    return sharp(data, {raw: {width, height, channels: 3}});
}

function fixtureMarkers(data) {
    assert.equal(data.readUInt16BE(0), 0xffd8);
    const headers = [];
    let at = 2;
    while (at < data.length) {
        const prefix = data.readUInt16BE(at);
        assert.equal(prefix >> 8, 0xff);
        if (prefix === 0xffd9) break;
        const size = data.readUInt16BE(at + 2);
        assert.ok(size >= 2 && at + 2 + size <= data.length);
        const payload = data.subarray(at + 4, at + 2 + size);
        headers.push([prefix & 255, payload, at + 2 + size]);
        if (prefix === 0xffda) break;
        at += 2 + size;
    }
    return headers;
}

function assemble(data, components, transform, matrix) {
    const colorSpace = components === 1 ? "DeviceGray" : "DeviceRGB";
    const decode = transform === undefined ? "" : ` /DecodeParms << /ColorTransform ${transform} >>`;
    const content = Buffer.from(`q ${matrix.join(" ")} cm /Original Do Q
`);
    const objects = [
        ["<< /Type /Catalog /Pages 2 0 R >>"],
        ["<< /Type /Pages /Count 1 /Kids [3 0 R] >>"],
        [`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << /XObject << /Original 4 0 R >> >> /Contents 5 0 R >>`],
        [`<< /Type /XObject /Subtype /Image /Width ${columns} /Height ${rows} /ColorSpace /${colorSpace} /BitsPerComponent 8 /Interpolate false /Filter /DCTDecode${decode} /Length ${data.length} >>`, data],
        [`<< /Length ${content.length} >>`, content],
    ];
    const parts = [Buffer.from("%PDF-1.4\n")];
    const offsets = [0];
    let position = parts[0].length;
    let encodedAt;
    const add = part => { const bytes = Buffer.isBuffer(part) ? part : Buffer.from(part, "ascii"); parts.push(bytes); position += bytes.length; };
    for (const [ordinal, [dictionary, body]] of objects.entries()) {
        offsets.push(position);
        add(`${ordinal + 1} 0 obj
${dictionary}`);
        if (body) {
            add("\nstream\n");
            if (ordinal === 3) encodedAt = position;
            add(body);
            add("\nendstream");
        }
        add("\nendobj\n");
    }
    const xref = position;
    add(`xref
0 ${offsets.length}
0000000000 65535 f 
`);
    for (const offset of offsets.slice(1)) add(`${String(offset).padStart(10, "0")} 00000 n 
`);
    add(`trailer
<< /Size ${offsets.length} /Root 1 0 R >>
startxref
${xref}
%%EOF
`);
    const pdf = Buffer.concat(parts);
    assert.deepEqual(pdf.subarray(encodedAt, encodedAt + data.length), data);
    return pdf;
}

async function samplePaint(pdf, matrix, sampleDimensions = [columns,rows]) {
    const [placedWidth, , , placedHeight, x, y] = matrix;
    const open = getDocument({data: new Uint8Array(pdf), stopAtErrors: true, isImageDecoderSupported: false});
    try {
        const document = await open.promise;
        assert.equal(document.numPages, 1);
        const page = await document.getPage(1);
        const viewport = page.getViewport({scale: 1});
        assert.ok(Math.abs(viewport.width - width) < 0.001 && Math.abs(viewport.height - height) < 0.001);
        const {fnArray, argsArray} = await page.getOperatorList();
        const paint = fnArray.indexOf(OPS.paintImageXObject);
        assert.ok(paint >= 0);
        assert.deepEqual(argsArray[paint].slice(1, 3), sampleDimensions);
        assert.ok(fnArray.some((op, index) => op === OPS.transform &&
            argsArray[index].every((value, i) => Math.abs(value - matrix[i]) < 0.001)));
        const canvas = createCanvas(Math.ceil(viewport.width), Math.ceil(viewport.height));
        const context = canvas.getContext("2d");
        await page.render({canvasContext: context, viewport, background: "rgb(255,255,255)"}).promise;
        const sample = (x, y) => [...context.getImageData(Math.floor(x), Math.floor(y), 1, 1).data].slice(0, 3);
        if (x > 0) assert.deepEqual(sample(x / 2, y / 2), [255, 255, 255]);
        return [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]].map(([u, v]) => sample(x + placedWidth * u, y + placedHeight * v));
    } finally { await open.destroy(); }
}

function matches(actual, expected) {
    return actual.every((color, i) => color.every((channel, j) => Math.abs(channel - expected[i][j]) <= tolerance));
}

const verified = [];
for (const [label, components, transform, colors, make] of [
    ["baseline-420-ycbcr", 3, 1, quadrants, img => img.jpeg({quality: 97, chromaSubsampling: "4:2:0"})],
    ["baseline-444-ycbcr", 3, 1, quadrants, img => img.jpeg({quality: 97, chromaSubsampling: "4:4:4"})],
    ["baseline-gray", 1, undefined, gray.map(value => [value, value, value]), img => img.toColourspace("b-w").jpeg({quality: 97})],
]) {
    const data = canonical(await make(raster(columns, rows, colors)).toBuffer());
    const meta = await sharp(data).metadata();
    assert.deepEqual([meta.width, meta.height, meta.channels], [columns, rows, components]);
    assert.equal(meta.isProgressive, false);
    assert.ok(!meta.icc && !meta.exif);
    const headers = fixtureMarkers(data);
    assert.equal(headers.find(([marker]) => marker === 0xe0)?.[1].subarray(0, 5).toString("ascii"), "JFIF\0");
    const [, frame] = headers.find(([marker]) => marker === 0xc0);
    assert.deepEqual([...frame.subarray(0,6)], [8, rows >> 8, rows & 255, columns >> 8, columns & 255, components]);
    assert.deepEqual([...frame].filter((_, i) => i >= 6 && (i - 6) % 3 === 0), components === 3 ? [1, 2, 3] : [1]);
    const [, scan] = headers.at(-1);
    assert.equal(scan[0], components);
    assert.deepEqual([...scan.subarray(-3)], [0, 63, 0]);
    assert.equal(data.readUInt16BE(data.length - 2), 0xffd9);

    const independentlyDecoded = await sharp(data).toColourspace("srgb").removeAlpha().raw().toBuffer();
    const positions = [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]];
    const expected = positions.map(([u, v]) => {
        const index = (Math.floor(rows * v) * columns + Math.floor(columns * u)) * 3;
        return [...independentlyDecoded.subarray(index, index + 3)];
    });
    const matrix = imagePlacement(label === "baseline-444-ycbcr" ? marginPt : 0);
    const pdf = assemble(data, components, transform, matrix);
    const painted = await samplePaint(pdf, matrix);
    assert.ok(matches(painted, expected), JSON.stringify({label, painted, expected}));
    if (label === "baseline-420-ycbcr") {
        const wrongTransform = await samplePaint(assemble(data, components, 0, matrix), matrix);
        assert.ok(!matches(wrongTransform, expected));
    }
    await writeSource(label, data);
    await writeFile(join(output, label + ".pdf"), pdf);
    if (mode !== "--reference" && label !== "baseline-444-ycbcr") {
        const candidate = await readFile(join(output, `${mode.slice(2)}-${label}.pdf`));
        verifyDctPayload(candidate, data, components);
        assert.ok(matches(await samplePaint(candidate, matrix), expected), label);
    }
    verified.push({label, jpegBytes: data.length, pdfBytes: pdf.length, painted, expected});
}

const negatives = [];
const makeSmall = () => raster(64, 48, quadrants);
for (const [label, source, check] of [
    ["exif-orientation", makeSmall().withMetadata({orientation: 6}).jpeg(), meta => meta.orientation === 6 && !!meta.exif],
    ["icc", makeSmall().withIccProfile("srgb").jpeg(), meta => !!meta.icc],
    ["progressive", makeSmall().jpeg({progressive: true}), meta => meta.isProgressive],
    ["cmyk", makeSmall().toColourspace("cmyk").jpeg(), meta => meta.space === "cmyk" && meta.channels === 4],
]) {
    const data = await source.toBuffer();
    const meta = await sharp(data).metadata();
    assert.ok(check(meta), label);
    await writeSource(label, data);
    negatives.push(label);
}
const original = canonical(await makeSmall().jpeg({quality: 91}).toBuffer());
const adobe = Buffer.from([255, 238, 0, 14, 65, 100, 111, 98, 101, 0, 100, 0, 0, 0, 0, 0]);
const ambiguous = Buffer.concat([original.subarray(0, 2), adobe, original.subarray(2)]);
assert.equal(fixtureMarkers(ambiguous)[0][0], 0xee);
await writeFile(join(output, "adobe-ambiguous.jpg"), ambiguous);
negatives.push("adobe-ambiguous");

const scanStart = fixtureMarkers(original).at(-1)[2];
const corrupt = Buffer.concat([original.subarray(0, scanStart), original.subarray(-2)]);
assert.equal(corrupt.readUInt16BE(corrupt.length - 2), 0xffd9);
assert.equal((await sharp(corrupt).metadata()).width, 64);
await assert.rejects(() => sharp(corrupt, {failOn: "warning"}).raw().toBuffer());
await writeSource("truncated-scan-valid-header", corrupt);
negatives.push("truncated-scan-valid-header");
if (mode === "--mounted") {
    const fallback = await readFile(join(output, "mounted-progressive.pdf"));
    assert.ok(!fallback.includes(Buffer.from("/DCTDecode")));
    assert.ok(fallback.includes(Buffer.from("/SMask")));
    assert.ok(matches(await samplePaint(fallback, imagePlacement(0), [64,48]), quadrants));
}
console.log(JSON.stringify({mode, verified, negatives}));

function verifyDctPayload(pdf, jpeg, components) {
    const ascii = pdf.toString("latin1");
    const pattern = /(?<number>\d+) 0 obj\n(?<dictionary><< [^\r\n]+\/DCTDecode[^\r\n]*>>)\nstream\n/u;
    const record = pattern.exec(ascii);
    assert.ok(record, "one opaque DCT XObject");
    const {number, dictionary} = record.groups;
    const start = record.index + record[0].length;
    assert.ok(dictionary.includes(`/Length ${jpeg.length} >>`));
    assert.ok(dictionary.includes(components === 1 ? "/DeviceGray" : "/DeviceRGB"));
    assert.equal(dictionary.includes("/ColorTransform 1"), components === 3);
    assert.ok(!dictionary.includes("/SMask"));
    assert.deepEqual(pdf.subarray(start, start + jpeg.length), jpeg);
    assert.ok(ascii.slice(start + jpeg.length).startsWith("\nendstream\nendobj\n"));
    assert.ok(ascii.includes(`${Number(number) + 1} 0 obj\nnull\nendobj\n`));
}
