/** 🧪️ Checks the TIFF decode fixtures, read by the Rust decoder, against sharp. */
import { describe, expect, it } from "bun:test";
import sharp from "sharp";
import law from "./🧫️fixtures/🔣️.json";

describe("the TIFF decode fixtures", () => {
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
