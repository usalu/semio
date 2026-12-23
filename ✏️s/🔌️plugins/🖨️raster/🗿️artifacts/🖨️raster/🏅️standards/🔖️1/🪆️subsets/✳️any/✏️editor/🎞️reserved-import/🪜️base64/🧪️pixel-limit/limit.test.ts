import { describe, expect, it } from "bun:test";
import sharp from "sharp";
import law from "./fixture.json";

describe("the retained import's pixel limit", () => {
  it("refuses exactly the fixture's images, measured by sharp on real files", async () => {
    for (const row of law.cases) {
      const encoded = await sharp({ create: { width: row.width, height: row.height, channels: 3, background: "#336699" } }).png().toBuffer();
      const { width = 0, height = 0 } = await sharp(encoded, { limitInputPixels: false }).metadata();
      expect([width, height]).toEqual([row.width, row.height]);
      expect(width * height > law.maximumPixels).toBe(row.refused);
    }
  }, 60_000);

  it("names the limit in both languages", () => {
    expect(law.en).toContain(law.maximumPixels.toLocaleString("en-US"));
    expect(law.de).toContain(law.maximumPixels.toLocaleString("de-DE"));
  });
});
