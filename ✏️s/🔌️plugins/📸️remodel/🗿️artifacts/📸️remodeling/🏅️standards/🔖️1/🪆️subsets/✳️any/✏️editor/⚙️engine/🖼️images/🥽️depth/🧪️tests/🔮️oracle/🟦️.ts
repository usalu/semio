/** 🔮️ The depth and mask fixtures against libvips (through sharp) and three's EXRLoader. PFM has no reader in
 * node_modules, so its blocks are only re-read here with DataView, which is not a third-party check. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { FloatType } from "three";
import { EXRLoader } from "three/addons/loaders/EXRLoader.js";
import expected from "../🧫️fixtures/🔣️expected.json";

const load = (file: string) => readFileSync(new URL(`../🧫️fixtures/${file}`, import.meta.url));

/** 🔢️ Raw 16-bit gray samples as libvips decodes them. */
async function gray16(file: string): Promise<number[]> {
  const { data, info } = await sharp(load(file)).toColourspace("grey16").raw({ depth: "ushort" }).toBuffer({ resolveWithObject: true });
  expect(info.channels).toBe(1);
  return Array.from(new Uint16Array(data.buffer, data.byteOffset, data.length / 2));
}

test("libvips reads the 16-bit depth PNGs", async () => {
  for (const { file, width, height, units } of expected.png) {
    const metadata = await sharp(load(file)).metadata();
    expect([metadata.width, metadata.height, metadata.depth, metadata.channels], file).toEqual([width, height, "ushort", 1]);
    expect(await gray16(file), file).toEqual(units);
  }
});

test("libvips reads the confidence PNGs", async () => {
  for (const { file, values } of expected.confidence) {
    const metadata = await sharp(load(file)).metadata();
    expect(metadata.channels, file).toBe(1);
    if (metadata.depth === "ushort") expect((await gray16(file)).map((v) => Math.round((v * 255) / 65535)), file).toEqual(values);
    else expect(Array.from(await sharp(load(file)).toColourspace("b-w").raw().toBuffer()), file).toEqual(values);
  }
});

/** 🎭️ The mask rule computed from the RGBA samples libvips decodes. */
async function rule(file: string): Promise<{ mask: number[]; alpha: number[] | null }> {
  const { data, info } = await sharp(load(file)).toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect(info.channels).toBe(4);
  const pixels = Array.from({ length: info.width * info.height }, (_, i) => data.subarray(i * 4, i * 4 + 4));
  const alpha = pixels.some((p) => p[3]! < 255) ? pixels.map((p) => (p[3]! >= 128 ? 255 : 0)) : null;
  const mask = alpha ?? pixels.map((p) => (Math.floor((299 * p[0]! + 587 * p[1]! + 114 * p[2]!) / 1000) >= 128 ? 255 : 0));
  return { mask, alpha };
}

test("libvips samples give the fixture masks", async () => {
  for (const { file, values } of expected.masks) expect((await rule(file)).mask, file).toEqual(values);
  for (const { file, values } of expected.alpha) expect((await rule(file)).alpha, file).toEqual(values);
});

/** 🏷️ Renames the single EXR channel to `Y`, which three reads, keeping the offset table true. */
function asLuminance(bytes: Buffer): Buffer {
  const at = bytes.indexOf("channels\0chlist\0") + "channels\0chlist\0".length;
  const size = bytes.readInt32LE(at);
  const nameEnd = bytes.indexOf(0, at + 4);
  const name = bytes.toString("latin1", at + 4, nameEnd);
  if (name === "Y" || name === "A") return bytes;
  const shift = 1 - name.length;
  const length = Buffer.alloc(4);
  length.writeInt32LE(size + shift);
  const renamed = Buffer.concat([bytes.subarray(0, at), length, Buffer.from("Y"), bytes.subarray(nameEnd)]);
  let header = 8;
  while (renamed[header] !== 0) {
    header = renamed.indexOf(0, renamed.indexOf(0, header) + 1) + 1;
    header += 4 + renamed.readInt32LE(header);
  }
  const first = Number(renamed.readBigUInt64LE(header + 1)) + shift;
  let lowest = first;
  for (let entry = header + 1; entry < lowest; entry += 8) {
    const moved = Number(renamed.readBigUInt64LE(entry)) + shift;
    renamed.writeBigUInt64LE(BigInt(moved), entry);
    lowest = Math.min(lowest, moved);
  }
  return renamed;
}

/** 📤️ Top-to-bottom depth values three decodes from the first colour channel. */
function exrValues(bytes: Buffer): { width: number; height: number; values: number[] } {
  const copy = new Uint8Array(bytes);
  const { data, width, height } = new EXRLoader().setDataType(FloatType).parse(copy.buffer);
  const channels = data.length / (width * height);
  const values = Array.from({ length: width * height }, (_, i) => data[((height - 1 - Math.floor(i / width)) * width + (i % width)) * channels]!);
  return { width, height, values };
}

/** 🧱️ Scanline blocks of a ZIP file in the order of its offset table. */
function blocks(bytes: Buffer, count: number): Buffer[] {
  let header = 8;
  while (bytes[header] !== 0) {
    header = bytes.indexOf(0, bytes.indexOf(0, header) + 1) + 1;
    header += 4 + bytes.readInt32LE(header);
  }
  return Array.from({ length: count }, (_, i) => {
    const at = Number(bytes.readBigUInt64LE(header + 1 + i * 8));
    return bytes.subarray(at, at + 8 + bytes.readInt32LE(at + 4));
  });
}

/** 🔃️ three mirrors a decreasing line order although every block names its own y, so that file is checked block for
 * block against its increasing twin instead. */
test("the decreasing EXR holds the blocks of the increasing one", () => {
  expect(blocks(load("z-float-decreasing.exr"), 3)).toEqual(blocks(load("z-float-zip.exr"), 3));
  expect(load("z-float-decreasing.exr").equals(load("z-float-zip.exr"))).toBeFalse();
});

function pfmValues(bytes: Buffer): { width: number; height: number; values: number[] } {
  const [magic, size, scale] = bytes.toString("latin1").split("\n", 3) as [string, string, string];
  expect(magic).toBe("Pf");
  const [width, height] = size.split(" ").map(Number) as [number, number];
  const offset = magic.length + size.length + scale.length + 3;
  const view = new DataView(bytes.buffer, bytes.byteOffset + offset);
  const values = Array.from({ length: width * height }, (_, i) =>
    view.getFloat32(((height - 1 - Math.floor(i / width)) * width + (i % width)) * 4, Number(scale) < 0) * Math.abs(Number(scale)));
  return { width, height, values };
}

test("the float fixtures quantise to the fixture units", () => {
  for (const { file, width, height, step, units } of expected.float.filter((entry) => entry.file !== "z-float-decreasing.exr")) {
    const read = file.endsWith(".exr") ? exrValues(asLuminance(load(file))) : pfmValues(load(file));
    expect([read.width, read.height], file).toEqual([width, height]);
    const max = read.values.reduce((m, v) => (Number.isFinite(v) && v > m ? v : m), 0);
    expect(Math.max(0.001, max / 65535), file).toBeCloseTo(step, 12);
    const actual = read.values.map((v) => (Number.isFinite(v) && v > 0 ? Math.min(65535, Math.max(1, Math.round(v / step))) : 0));
    expect(actual, file).toEqual(units);
  }
});
