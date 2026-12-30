/** 🧪️ Checks the shared header vectors against sharp, so the own header reader answers to a third-party decoder. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./header-extent.json";

describe("🔍️ header extent", () => {
  test("every decodable vector states the extent sharp reads", async () => {
    for (const row of fixture.headers.filter((row) => row.decodable && row.name !== "bmp")) {
      const read = await sharp(Buffer.from(row.base64, "base64")).metadata();
      expect([row.name, read.width, read.height]).toEqual([row.name, row.width, row.height]);
    }
  });
});
