/** 🧪️ Checks the WebP decode fixtures, read by the Rust decoder, against sharp. */
import { describe, expect, it } from "bun:test";
import sharp from "sharp";
import law from "./🧫️fixtures/🔣️.json";
import exif from "./🧫️fixtures/exif.json";
import stillChunks from "./🧫️fixtures/still-chunks.json";
import validation from "./🧫️fixtures/validation.json";

describe("the WebP decode fixtures", () => {
  for (const row of law.cases) {
    it(row.name, async () => {
      const { data, info } = await sharp(Buffer.from(row.base64, "base64"), { ignoreIcc: true }).toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual([row.width, row.height]);
      expect(data.equals(Buffer.from(row.rgba, "base64"))).toBe(true);
    });
  }

  it("refuses in both languages", () => {
    for (const row of law.refused) expect(row.message.split(" | ")).toHaveLength(2);
  });
});

describe("the still WebP container and orientation fixtures", () => {
  for (const row of validation.cases) {
    it(row.name, async () => {
      const encoded = Buffer.from(row.data, "base64");
      if (!row.readable) {
        await expect(sharp(encoded).raw().toBuffer()).rejects.toThrow();
        return;
      }
      const result = await sharp(encoded).raw().toBuffer({ resolveWithObject: true });
      expect([result.info.width, result.info.height]).toEqual([row.width, row.height]);
    });
  }

  for (const row of exif.rows) {
    it(`orients EXIF value ${row.orientation}`, async () => {
      const result = await sharp(Buffer.from(row.data)).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([result.info.width, result.info.height]).toEqual([row.width, row.height]);
      expect(result.data.equals(Buffer.from(row.rgba))).toBe(true);
    });
  }

  for (const row of stillChunks.cases.filter((entry) => entry.outcome === "valid")) {
    it(row.name, async () => {
      const base = law.cases.find((entry) => entry.name === stillChunks.base)!;
      const encoded = Buffer.from(base.base64, "base64");
      const extra = Buffer.from(row.hex, "hex");
      const input = row.placement === "prepend"
        ? Buffer.concat([encoded.subarray(0, 12), extra, encoded.subarray(12)])
        : Buffer.concat([encoded, extra]);
      if (row.placement !== "outside") input.writeUInt32LE(input.length - 8, 4);
      const result = await sharp(input).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([result.info.width, result.info.height]).toEqual([base.width, base.height]);
      expect(result.data.equals(Buffer.from(base.rgba, "base64"))).toBe(true);
    });
  }
});
