/** 🧪️ Checks the BMP, TIFF and WebP ingress fixtures against sharp, turned upright; the BMP row carries the pixels ImageIO produced. */
import { describe, expect, it } from "bun:test";
import sharp from "sharp";
import law from "./extended-formats.json";

describe("the extended import formats", () => {
  for (const row of law.cases) {
    const file = Buffer.from(row.base64, "base64");
    it(row.name, async () => {
      if (row.mime === "image/bmp") {
        expect([file.toString("ascii", 0, 2), file.readInt32LE(18), Math.abs(file.readInt32LE(22))]).toEqual(["BM", row.width, row.height]);
        expect(row.rgba).toHaveLength(row.width * row.height * 4);
        return;
      }
      const { data, info } = await sharp(file, { ignoreIcc: true }).rotate().toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual([row.width, row.height]);
      expect([...data]).toEqual(row.rgba);
    });
  }
});
