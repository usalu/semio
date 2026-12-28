/** 🧪️ The TypeScript writer reproduces the shared files, which sharp decodes within the cases' bounds; with `JPEG_ROWS_ORACLE_OUTPUT` set after the Rust test, both languages' bytes are compared directly. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import cases from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import { encodeJpeg, JpegRowEncoder } from "../../🟦️";

const directory = process.env.JPEG_ROWS_ORACLE_OUTPUT;
type Case = (typeof cases.cases)[number];
const background = (row: Case) => row.background as [number, number, number];
const file = (row: Case) => encodeJpeg(source(row), row.width, row.height, row.quality, background(row));
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");

function source({ width, height }: Case): Uint8Array {
  const pixels = new Uint8Array(width * height * 4);
  const third = Math.ceil(width / 3);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) pixels.set([Math.floor((x * 255) / Math.max(1, width - 1)), Math.floor((y * 255) / Math.max(1, height - 1)), ((x + y) * 2) % 256, x < third ? 255 : x < 2 * third ? 128 : 0], (y * width + x) * 4);
  }
  return pixels;
}

describe("jpeg twin", () => {
  test("shared files within the error bounds", async () => {
    for (const row of cases.cases) {
      const bytes = file(row);
      expect(hex(bytes)).toBe(fixture.files[row.name as keyof typeof fixture.files]);
      const decoded = await sharp(bytes, { failOn: "warning" }).raw().toBuffer();
      const [r, g, b] = background(row);
      const expected = await sharp(source(row), { raw: { width: row.width, height: row.height, channels: 4 } }).flatten({ background: { r, g, b } }).raw().toBuffer();
      expect(decoded.length).toBe(expected.length);
      expect(decoded.reduce((sum, value, at) => sum + Math.abs(value - expected[at]!), 0) / decoded.length).toBeLessThanOrEqual(row.maximumMeanError);
    }
  });

  test("band size does not change the file and bad settings are refused", () => {
    for (const row of cases.cases) {
      const pixels = source(row);
      const encoder = new JpegRowEncoder(row.width, row.height, row.quality, background(row));
      const output: number[] = [];
      let first = 0;
      while (!encoder.done()) {
        const end = Math.min(first + 8, row.height);
        if (encoder.encode(pixels.subarray(first * row.width * 4, end * row.width * 4), first, output) === 0) first = end;
      }
      expect(hex(Uint8Array.from(output))).toBe(fixture.files[row.name as keyof typeof fixture.files]);
    }
    expect(() => new JpegRowEncoder(0, 1, 90, [0, 0, 0])).toThrow("jpeg-extent");
    expect(() => new JpegRowEncoder(1, 1, 101, [0, 0, 0])).toThrow("jpeg-quality");
    expect(() => new JpegRowEncoder(8, 16, 90, [0, 0, 0]).encode(new Uint8Array(8 * 4 * 9), 0, [])).toThrow("jpeg-band-alignment");
  });

  test.skipIf(!directory)("the Rust files are identical", async () => {
    for (const row of cases.cases) expect(hex(new Uint8Array(await Bun.file(`${directory}/${row.name}.jpg`).arrayBuffer()))).toBe(hex(file(row)));
  });
});
