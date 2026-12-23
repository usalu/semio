/** 🧪️ Checks the BMP decode fixtures, whose pixels ImageIO produced, against a reader written directly from the format specification. */
import { describe, expect, it } from "bun:test";
import law from "./🧫️fixtures/🔣️.json";

const read = (file: Buffer) => {
  const offset = file.readUInt32LE(10);
  const size = file.readUInt32LE(14);
  const core = size === 12;
  const width = core ? file.readUInt16LE(18) : file.readInt32LE(18);
  const signed = core ? file.readUInt16LE(20) : file.readInt32LE(22);
  const height = Math.abs(signed);
  const bits = file.readUInt16LE(core ? 24 : 28);
  const compression = core ? 0 : file.readUInt32LE(30);
  const fields = compression === 3;
  const masks = fields ? [0, 1, 2, 3].map((i) => (i < 3 || size >= 56 ? file.readUInt32LE(54 + i * 4) : 0)) : bits === 16 ? [0x7c00, 0x3e0, 0x1f, 0] : [0xff0000, 0xff00, 0xff, 0];
  const entry = core ? 3 : 4;
  const palette = 14 + size + (fields && size === 40 ? 12 : 0);
  const color = (index: number) => [file[palette + index * entry + 2]!, file[palette + index * entry + 1]!, file[palette + index * entry]!, 255];
  const out = Buffer.alloc(width * height * 4);
  const put = (x: number, stored: number, rgba: number[]) => out.set(rgba, ((signed < 0 ? stored : height - 1 - stored) * width + x) * 4);
  if (compression === 1 || compression === 2) {
    let x = 0;
    let y = 0;
    for (let at = offset; at + 1 < file.length; ) {
      const count = file[at]!;
      const value = file[at + 1]!;
      at += 2;
      const nibble = (byte: number, i: number) => (i % 2 ? byte & 15 : byte >> 4);
      if (count > 0) for (let i = 0; i < count; i++) put(x++, y, color(compression === 1 ? value : nibble(value, i)));
      else if (value === 0) [x, y] = [0, y + 1];
      else if (value === 1) break;
      else if (value === 2) {
        x += file[at]!;
        y += file[at + 1]!;
        at += 2;
      } else {
        for (let i = 0; i < value; i++) put(x++, y, color(compression === 1 ? file[at + i]! : nibble(file[at + (i >> 1)]!, i)));
        const used = compression === 1 ? value : (value + 1) >> 1;
        at += used + (used % 2);
      }
    }
    return { width, height, rgba: out };
  }
  const stride = Math.floor((width * bits + 31) / 32) * 4;
  const channel = (pixel: number, mask: number, absent: number) => {
    if (!mask) return absent;
    let shift = 0;
    while (!((mask >>> shift) & 1)) shift++;
    return Math.round((((pixel & mask) >>> shift) * 255) / (mask >>> shift));
  };
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const row = offset + y * stride;
      if (bits <= 8) put(x, y, color((file[row + Math.floor((x * bits) / 8)]! >> (8 - bits - ((x * bits) % 8))) & ((1 << bits) - 1)));
      else if (bits === 24) put(x, y, [file[row + x * 3 + 2]!, file[row + x * 3 + 1]!, file[row + x * 3]!, 255]);
      else {
        const pixel = bits === 16 ? file.readUInt16LE(row + x * 2) : file.readUInt32LE(row + x * 4);
        put(x, y, [channel(pixel, masks[0]!, 0), channel(pixel, masks[1]!, 0), channel(pixel, masks[2]!, 0), channel(pixel, masks[3]!, 255)]);
      }
    }
  }
  return { width, height, rgba: out };
};

describe("the BMP decode fixtures", () => {
  for (const row of law.cases) {
    it(row.name, () => {
      const { width, height, rgba } = read(Buffer.from(row.base64, "base64"));
      expect([width, height]).toEqual([row.width, row.height]);
      expect([...rgba]).toEqual([...Buffer.from(row.rgba, "base64")]);
    });
  }

  it("refuses in both languages", () => {
    for (const row of law.refused) expect(row.message.split(" | ")).toHaveLength(2);
  });
});
