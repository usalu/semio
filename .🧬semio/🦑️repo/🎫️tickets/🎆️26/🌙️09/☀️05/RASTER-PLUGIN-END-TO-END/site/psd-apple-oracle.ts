/** 🍎 Cross-checks fixture composites with the installed macOS ImageIO reader. */
import assert from "node:assert/strict";
import { readFile, mkdir, mkdtemp, rm } from "node:fs/promises";
import { endianness } from "node:os";
import { join } from "node:path";
import sharp from "sharp";

const [fixtures, scratch] = process.argv.slice(2);
assert.ok(fixtures && scratch, "Provide the PSD fixtures and the ticket scratch directory");
assert.equal(process.platform, "darwin", "This optional oracle uses macOS ImageIO");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "psd-apple-"));
const cases = [
  ["rgb8-raw-layers", "psd", false],
  ["rgb8-rle-groups", "psd", true],
  ["psb-rgb8-rle", "psb", false],
  ["psb-rgb16-zip", "psb", false],
] as const;
try {
  for (const [name, extension, premultiply] of cases) {
    const { width, height, depth, composite } = JSON.parse(await readFile(join(fixtures, name + ".json"), "utf8")) as {
      width: number; height: number; depth: 8 | 16; composite: string[];
    };
    const png = join(folder, name + ".png");
    const result = Bun.spawnSync(["/usr/bin/sips", "-s", "format", "png", join(fixtures, name + "." + extension), "--out", png]);
    assert.equal(result.exitCode, 0, result.stderr.toString());
    const image = sharp(png);
    if (depth === 16) image.toColourspace("rgb16");
    const { data, info } = await image.raw({ depth: depth === 16 ? "ushort" : "uchar" }).toBuffer({ resolveWithObject: true });
    const read16 = endianness() === "LE" ? data.readUInt16LE.bind(data) : data.readUInt16BE.bind(data);
    const planes = composite.map(value => Buffer.from(value, "hex"));
    assert.deepEqual([info.width, info.height, info.channels], [width, height, planes.length], name);
    for (let pixel = 0; pixel < width * height; ++pixel) {
      for (let channel = 0; channel < planes.length; ++channel) {
        const index = pixel * planes.length + channel;
        const plane = planes[channel]!;
        const stored = depth === 16 ? plane.readUInt16BE(pixel * 2) : plane[pixel]!;
        const expected = premultiply && channel < 3 ? Math.round(stored * planes[3]![pixel]! / 255) : stored;
        const actual = depth === 16 ? read16(index * 2) : data[index];
        assert.equal(actual, expected, `${name} pixel ${pixel} channel ${channel}`);
      }
    }
    console.log(`${name}: ${width * height * planes.length} exact composite samples`);
  }
} finally {
  await rm(folder, { recursive: true, force: true });
}
