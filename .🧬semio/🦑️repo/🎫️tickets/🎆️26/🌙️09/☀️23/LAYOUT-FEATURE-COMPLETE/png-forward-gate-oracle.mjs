/** 🖼️ Independently checks the forward PNG encoder's density, source taps, and clipped paper coverage. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { crc32 } from "node:zlib";
import sharp from "sharp";

const [sourcePath, outputPath, ...options] = process.argv.slice(2);
const placed = options.includes("--placed");
const law = options.find(option => !option.startsWith("--"));
const source = await sharp(sourcePath).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
const encoded = await readFile(outputPath);
const result = await sharp(encoded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
const {width, height} = source.info;
assert.deepEqual([result.info.width, result.info.height], [width, height]);
assert.ok(encoded.subarray(0, 8).equals(Buffer.from("89504e470d0a1a0a", "hex")));

let density;
let end = false;
for (let offset = 8; offset < encoded.length;) {
    const length = encoded.readUInt32BE(offset);
    const next = offset + length + 12;
    assert.ok(next <= encoded.length);
    assert.equal(crc32(encoded.subarray(offset + 4, next - 4)), encoded.readUInt32BE(next - 4));
    const type = encoded.toString("ascii", offset + 4, offset + 8);
    if (type === "pHYs") {
        assert.equal(length, 9);
        density = [encoded.readUInt32BE(offset + 8), encoded.readUInt32BE(offset + 12), encoded[offset + 16]];
    }
    if (type === "IEND") {
        assert.equal(length, 0);
        assert.equal(next, encoded.length);
        end = true;
    }
    offset = next;
}
assert.ok(end);
assert.deepEqual(density, [11811, 11811, 1]);

const sheet = law ? JSON.parse(await readFile(law, "utf8")) : undefined;
const trim = sheet ? sheet.page.map(points => points * 300 / 72) : placed ? [5.98, 4.69] : [5.65, 4.7];
const fit = Math.min(trim[0] / width, trim[1] / height);
const draw = placed ? [width * fit, height * fit] : trim;
const minimum = trim.map((edge, axis) => (edge - draw[axis]) / 2);
const maximum = minimum.map((edge, axis) => edge + draw[axis]);
const samples = sheet ? [
    ...sheet.samples.map(({pixel}) => pixel),
    [0, 0], [1, height - 1], [width - 1, 1], [width - 1, height - 1],
    ...Array.from({ length: 41 }, (_, row) => [width >> 1, (row * 83) % height]),
] : Array.from({ length: width * height }, (_, n) => [n % width, Math.floor(n / width)]);
let seenFraction = false;
let seenLetterbox = false;
let seenTransparency = false;
for (const [x, y] of samples) {
    const spatial = [Math.min(1, trim[0] - x), Math.min(1, trim[1] - y)];
    const total = [0, 0, 0];
    for (let sy = 0; sy < 4; sy++) for (let sx = 0; sx < 4; sx++) {
        const at = [x + (sx + 0.5) * spatial[0] / 4, y + (sy + 0.5) * spatial[1] / 4];
        if (at.some((edge, i) => edge < minimum[i] || edge >= maximum[i])) {
            seenLetterbox = true;
            continue;
        }
        const pos = at.map((edge, i) => (edge - minimum[i]) / draw[i] * [width, height][i] - 0.5);
        const base = pos.map(Math.floor);
        const frac = pos.map((value, i) => value - base[i]);
        for (let oy = 0; oy < 2; oy++) for (let ox = 0; ox < 2; ox++) {
            const cx = Math.max(0, Math.min(width - 1, base[0] + ox));
            const cy = Math.max(0, Math.min(height - 1, base[1] + oy));
            const index = (cy * width + cx) * 4;
            const coverage = source.data[index + 3] / 255;
            const weight = (ox ? frac[0] : 1 - frac[0]) * (oy ? frac[1] : 1 - frac[1]);
            if (coverage < 1 && weight > 0) seenTransparency = true;
            for (let c = 0; c < 3; c++) total[c] += (255 - source.data[index + c]) * coverage * weight;
        }
    }
    const coverage = spatial[0] * spatial[1];
    if (coverage < 0.999) seenFraction = true;
    const expected = [...total.map(t => 255 - Math.round(Math.round(t / 16) * coverage)), 255];
    const actual = result.data.subarray((y * width + x) * 4, (y * width + x + 1) * 4);
    assert.ok(actual.every((value, i) => Math.abs(value - expected[i]) <= 1), `pixel ${x},${y}: ${actual} ≠ ${expected}`);
}
assert.ok(seenFraction && seenTransparency);
if (placed) assert.ok(seenLetterbox, "The fixture samples the contain clip");
console.log(`Sharp decoded ${width}×${height}. Verified ${samples.length} sampled pixels, fractional edges, opacity, density and CRC through IEND.`);
