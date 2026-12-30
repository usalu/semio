import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chromium } from "playwright";
import sharp from "sharp";
import { savedThumbnailWitnessV1 } from "./🧪️remodel-live-journey/📜️shell-steps.mjs";
import { sameSavedThumbnailV1 } from "./📜️verify-remodel-local-site.mjs";

test("the browser evidence decodes the saved PNG and ignores per-mount blob URLs", async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const row = page.locator("li");
    const place = async color => {
      const png = await sharp({ create: { width: 64, height: 64, channels: 3, background: color } }).png().toBuffer();
      await page.setContent('<li><span data-semio-document-thumbnail="image"><img></span></li>');
      const url = await row.locator("img").evaluate((image, bytes) => {
        image.src = URL.createObjectURL(new Blob([new Uint8Array(bytes)], { type: "image/png" }));
        return image.src;
      }, [...png]);
      return { proof: await savedThumbnailWitnessV1(row), png, url };
    };
    const first = await place("red"), same = await place("red"), changed = await place("blue");
    expect(first.proof).toEqual({ width: 64, height: 64, bytes: first.png.length, sha256: createHash("sha256").update(first.png).digest("hex") });
    expect(same.url).not.toBe(first.url);
    expect(sameSavedThumbnailV1(first.proof,same.proof)).toBe(true);
    expect(sameSavedThumbnailV1(first.proof,changed.proof)).toBe(false);
  } finally { await browser.close(); }
}, 20000);
