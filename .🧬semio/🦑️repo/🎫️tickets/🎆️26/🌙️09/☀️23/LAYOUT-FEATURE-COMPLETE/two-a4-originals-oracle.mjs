/** 🖼️ Independently checks the two distinct A4 Originals and current PDF/PNG target matrix. */
import assert from "node:assert/strict";
import { mkdir, open, readFile, writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { join } from "node:path";
import { crc32 } from "node:zlib";
import { createRequire } from "node:module";
import sharp from "sharp";
import { blake3 } from "@noble/hashes/blake3.js";
import { PDFDocument, loadImage } from "@napi-rs/canvas";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import { zipSync, unzipSync } from "fflate";

const [fixture, output, mode = "--reference"] = process.argv.slice(2);
const spec = JSON.parse(await readFile(fixture, "utf8"));
const [width, height] = spec.samples;
const page = [spec.widthPt, spec.heightPt];
const plan = ({slots}) => {
    const factor = Math.sqrt((spec.residentPixels / slots) / (width * height));
    return spec.samples.map(side => Math.floor(side * factor));
};
const pdfReduced = plan({slots: 1});
const archiveReduced = plan({slots: 2});
assert.deepEqual(page.map(side => Math.ceil(side * spec.dpi / 72)), spec.samples);
assert.deepEqual(pdfReduced, [1722, 2435]);
assert.deepEqual(archiveReduced, [1217, 1721]);
const probes = [[20, 20], [200, 600], [width - 100, height - 220]];
const paper = rgba => [...rgba.slice(0, 3).map(color => Math.round(255 + (color - 255) * rgba[3] / 255)), 255];
const measured = [];
const makeCanvas = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas").createCanvas;
if (mode === "--prepare" || mode === "--reference") {
    await mkdir(output, { recursive: true });
    await writeFile(join(output, "law.json"), JSON.stringify(spec));

    for (const [ordinal, law] of spec.pageFixtures.entries()) {
        const folder = join(output, `sheet-${ordinal + 1}`);
        await mkdir(folder, { recursive: true });
        const data = Buffer.alloc(width * height * 4);
        for (let y = 0; y < height; y++) {
            const color = y >= 300 && y < 900 ? law.band : y >= height - 450 ? law.transitional : law.rgba;
            data.fill(Buffer.from(color), y * width * 4, (y + 1) * width * 4);
        }
        const original = await sharp(data, {raw: {width, height, channels: 4}}).png().toBuffer();
        assert.deepEqual(await sharp(original).ensureAlpha().raw().toBuffer(), data);
        await writeFile(join(folder, "owner-input.png"), original);
        await writeFile(join(folder, "owner-expected.rgba"), data);
        await writeFile(join(folder, "address.txt"), "blake3:" + Buffer.from(blake3(original)).toString("hex"));
    }
}

if (mode === "--mounted") {
    for (const shape of ["direct", "card"]) {
        await verifyPdf(await readFile(join(output, `current-${shape}.pdf`)), [spec.samples, shape === "direct" ? spec.samples : pdfReduced]);
        await verifyArchive(await readFile(join(output, `current-${shape}.zip`)), ["Druckbögen-page-01.png", "Druckbögen-page-02.png"]);
    }
    await verifyPdf(await readFile(join(output, "current-mixed.pdf")), [spec.samples, pdfReduced], false);
    await verifyArchive(await readFile(join(output, "current-mixed.zip")), ["Druckbögen-page-01.png", "Druckbögen-page-02.png"], false);
} else if (mode === "--archive-replay") {
    await verifyArchive(await readFile(join(output, "isolated-png-replay.zip")), ["Druckbogen-1.png", "Druckbögen-2.png"]);
} else if (mode === "--sequential" || mode === "--sequential-pdf" || mode === "--sequential-png") {
    const members = {};
    for (const [ordinal, row] of spec.pageFixtures.entries()) {
        const folder = join(output, `sheet-${ordinal + 1}`);
        if (mode !== "--sequential-pdf") members[`page-${ordinal + 1}.png`] = await readFile(join(folder, "placed-gated-output.png"));
        if (mode === "--sequential-png") continue;
        const alpha = await readFile(join(folder, "owner-alpha.raw"));
        const rgb = await readFile(join(folder, "owner-rgb.raw"));
        assert.deepEqual([rgb.length, alpha.length], [width * height * 3, width * height]);
        for (const [[x, y], color] of probes.map((coordinates, index) => [coordinates, [row.rgba, row.band, row.transitional][index]])) {
            const index = y * width + x;
            assert.deepEqual([...rgb.subarray(index * 3, index * 3 + 3), alpha[index]], color);
        }
    }
    if (mode !== "--sequential-png") {
        const written = join(output, "sequence-planes.pdf");
        await assembleSequencePdf(written);
        await verifyPdf(await readFile(written), [spec.samples, spec.samples]);
    }
    if (mode !== "--sequential-pdf") await verifyArchive(zipSync(members));
} else if (mode === "--reference") {
    const pdf = new PDFDocument();
    const members = {};
    for (const ordinal of [0, 1]) {
        const source = await readFile(join(output, `sheet-${ordinal + 1}`, "owner-input.png"));
        const image = ordinal === 0 ? source : await sharp(source).resize(...pdfReduced, { fit: "fill", kernel: "linear" }).png().toBuffer();
        pdf.beginPage(...page).drawImage(await loadImage(image), 0, 0, ...page);
        pdf.endPage();
        members[`page-${ordinal + 1}.png`] = await sharp(source).flatten({ background: "white" }).resize(...archiveReduced, {fit: "fill", kernel: "linear"}).toBuffer()
            .then(reduced => sharp(reduced).resize(width, height, {fit: "fill", kernel: "linear"}).withMetadata({ density: spec.dpi }).png().toBuffer());
    }
    await verifyPdf(Buffer.from(pdf.close()), [spec.samples, pdfReduced]);
    await verifyArchive(zipSync(members));
}
console.log(JSON.stringify({mode, residentBaseline: {pdfSourceSamples: [spec.samples, pdfReduced], archiveResidentSamples: [archiveReduced, archiveReduced],
    archiveOutputSamples: [spec.samples, spec.samples]}, measured}));

async function verifyArchive(bytes, names, checkPaint = true) {
    const members = Object.entries(unzipSync(bytes));
    assert.equal(members.length, 2);
    if (names) {
        assert.deepEqual(members.map(([name]) => name), names);
        verifyStoredZip(bytes, members);
    }
    for (const [index, [name, png]] of members.entries()) {
        assert.match(name, /\.png$/u);
        let density;
        let end = false;
        const buffer = Buffer.from(png);
        for (let offset = 8; offset < buffer.length;) {
            const length = buffer.readUInt32BE(offset);
            const next = offset + length + 12;
            assert.ok(next <= buffer.length);
            assert.equal(crc32(buffer.subarray(offset + 4, next - 4)), buffer.readUInt32BE(next - 4));
            const type = buffer.toString("ascii", offset + 4, offset + 8);
            if (type === "pHYs") {
                assert.equal(length, 9);
                density = [buffer.readUInt32BE(offset + 8), buffer.readUInt32BE(offset + 12), buffer[offset + 16]];
            }
            if (type === "IEND") { assert.equal(next, buffer.length); end = true; }
            offset = next;
        }
        assert.ok(end);
        assert.deepEqual(density, [11811, 11811, 1]);
        const {data, info} = await sharp(buffer).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        assert.deepEqual([info.width, info.height], spec.samples);
        const row = spec.pageFixtures[index];
        if (checkPaint) for (const [[x, y], color] of probes.map((coordinates, ordinal) => [coordinates, [row.rgba, row.band, row.transitional][ordinal]])) {
            const at = (y * width + x) * 4;
            assert.ok(data.subarray(at, at + 4).every((channel, i) => Math.abs(channel - paper(color)[i]) <= 2), name);
        }
        measured.push([name, info.width, info.height, density[0]]);
    }
}

function verifyStoredZip(bytes, members) {
    const end = bytes.length - 22;
    assert.equal(bytes.readUInt32LE(end), 0x06054b50);
    assert.deepEqual([bytes.readUInt16LE(end + 8), bytes.readUInt16LE(end + 10)], [members.length, members.length]);
    const start = bytes.readUInt32LE(end + 16);
    assert.equal(start + bytes.readUInt32LE(end + 12), end);
    let central = start;
    let nextLocal = 0;
    for (const [name, png] of members) {
        const filename = Buffer.from(name);
        const flag = filename.length === name.length ? 0x0008 : 0x0808;
        const checksum = crc32(png);
        const length = png.length;
        assert.equal(bytes.readUInt32LE(central), 0x02014b50);
        assert.equal(bytes.readUInt16LE(central + 8), flag);
        assert.equal(bytes.readUInt16LE(central + 10), 0);
        assert.deepEqual([16, 20, 24].map(offset => bytes.readUInt32LE(central + offset)), [checksum, length, length]);
        assert.equal(bytes.readUInt16LE(central + 28), filename.length);
        assert.deepEqual(bytes.subarray(central + 46, central + 46 + filename.length), filename);
        const local = bytes.readUInt32LE(central + 42);
        assert.equal(local, nextLocal);
        assert.equal(bytes.readUInt32LE(local), 0x04034b50);
        assert.equal(bytes.readUInt16LE(local + 6), flag);
        assert.equal(bytes.readUInt16LE(local + 8), 0);
        assert.deepEqual([14, 18, 22].map(offset => bytes.readUInt32LE(local + offset)), [0, 0, 0]);
        assert.equal(bytes.readUInt16LE(local + 26), filename.length);
        assert.deepEqual(bytes.subarray(local + 30, local + 30 + filename.length), filename);
        const data = local + 30 + filename.length + bytes.readUInt16LE(local + 28);
        const descriptor = data + length;
        assert.equal(bytes.readUInt32LE(descriptor), 0x08074b50);
        assert.deepEqual([4, 8, 12].map(offset => bytes.readUInt32LE(descriptor + offset)), [checksum, length, length]);
        nextLocal = descriptor + 16;
        central += 46 + filename.length + bytes.readUInt16LE(central + 30) + bytes.readUInt16LE(central + 32);
    }
    assert.equal(nextLocal, start);
    assert.equal(central, end);
}

async function verifyPdf(bytes, expected, checkPaint = true) {
    const loading = getDocument({data: new Uint8Array(bytes), stopAtErrors: true});
    try {
        const pdf = await loading.promise;
        assert.equal(pdf.numPages, 2);
        for (const [index, count] of expected.entries()) {
            const pagePdf = await pdf.getPage(index + 1);
            const viewport = pagePdf.getViewport({scale: 1});
            assert.ok([viewport.width, viewport.height].every((extent, i) => Math.abs(extent - page[i]) < 1));
            const {fnArray, argsArray} = await pagePdf.getOperatorList();
            const image = argsArray[fnArray.indexOf(OPS.paintImageXObject)];
            assert.deepEqual(image.slice(1, 3), count);
            const canvas = makeCanvas(Math.ceil(viewport.width), Math.ceil(viewport.height));
            const context = canvas.getContext("2d");
            await pagePdf.render({canvasContext: context, viewport, background: "rgb(255,255,255)"}).promise;
            const imageLaw = spec.pageFixtures[index];
            if (checkPaint) for (const [[x, y], color] of probes.map((coordinates, i) => [coordinates, [imageLaw.rgba, imageLaw.band, imageLaw.transitional][i]])) {
                const actual = context.getImageData(Math.floor(x * viewport.width / width), Math.floor(y * viewport.height / height), 1, 1).data;
                assert.ok(actual.every((channel, i) => Math.abs(channel - paper(color)[i]) <= 2), `PDF page ${index + 1}: ${actual}`);
            }
            measured.push([`PDF page ${index + 1}`, ...count]);
        }
    } finally { await loading.destroy(); }
}

async function assembleSequencePdf(path) {
    const file = await open(path, "w");
    const offsets = [0];
    let position = 0;
    const write = async part => {
        let bytes = Buffer.isBuffer(part) ? part : Buffer.from(part, "ascii");
        while (bytes.length > 0) {
            const {bytesWritten} = await file.write(bytes, 0, bytes.length, position);
            assert.ok(bytesWritten > 0);
            position += bytesWritten;
            bytes = bytes.subarray(bytesWritten);
        }
    };
    const object = async (id, description, body) => {
        offsets[id] = position;
        await write(`${id} 0 obj\n${description}`);
        if (body) {
            await write("\nstream\n");
            for await (const chunk of body) await write(chunk);
            await write("\nendstream");
        }
        await write("\nendobj\n");
    };
    try {
        await write("%PDF-1.4\n");
        await object(1, "<< /Type /Catalog /Pages 2 0 R >>");
        await object(2, "<< /Type /Pages /Kids [5 0 R 9 0 R] /Count 2 >>");
        const scale = Math.min(page[0] / width, page[1] / height);
        const drawn = [width * scale, height * scale];
        const at = page.map((extent, axis) => (extent - drawn[axis]) / 2);
        for (let ordinal = 0; ordinal < 2; ordinal++) {
            const folder = join(output, `sheet-${ordinal + 1}`);
            const first = 3 + ordinal * 4;
            const base = `/Type /XObject /Subtype /Image /Width ${width} /Height ${height} /BitsPerComponent 8`;
            await object(first, `<< ${base} /ColorSpace /DeviceRGB /SMask ${first + 1} 0 R /Length ${width * height * 3} >>`,
                createReadStream(join(folder, "owner-rgb.raw")));
            await object(first + 1, `<< ${base} /ColorSpace /DeviceGray /Length ${width * height} >>`,
                createReadStream(join(folder, "owner-alpha.raw")));
            await object(first + 2, `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${page.join(" ")}] /Resources << /XObject << /Main ${first} 0 R >> >> /Contents ${first + 3} 0 R >>`);
            const draw = Buffer.from(`q ${at.join(" ")} ${drawn.join(" ")} re W n ${drawn[0]} 0 0 ${drawn[1]} ${at.join(" ")} cm /Main Do Q\n`);
            await object(first + 3, `<< /Length ${draw.length} >>`, [draw]);
        }
        const start = position;
        await write(`xref\n0 ${offsets.length}\n0000000000 65535 f \n`);
        for (const offset of offsets.slice(1)) await write(`${String(offset).padStart(10, "0")} 00000 n \n`);
        await write(`trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`);
    } finally { await file.close(); }
}
