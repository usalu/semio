/** 🖼️ Encodes the browser gate's deterministic RGBA pattern outside the browser. */
import { setImmediate } from "node:timers/promises";
import sharp from "sharp";
import type { Page, Route } from "playwright";

export async function patternImage(width: number, height: number, format: "png" | "jpeg", signal?: AbortSignal): Promise<Buffer> {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || width * height > 12_000_000) throw new Error("Invalid fixture extent");
  signal?.throwIfAborted();
  const pixels = Buffer.allocUnsafe(width * height * 4);
  for (let y = 0, at = 0; y < height; y++) {
    if (y % 128 === 0) { signal?.throwIfAborted(); await setImmediate(); }
    for (let x = 0; x < width; x++, at += 4) {
      pixels[at] = (x * 7 + y * 3) & 255;
      pixels[at + 1] = (x ^ y) & 255;
      pixels[at + 2] = ((x * y) >> 4) & 255;
      pixels[at + 3] = 255;
    }
  }
  signal?.throwIfAborted();
  const image = sharp(pixels, { raw: { width, height, channels: 4 } });
  const output = await (format === "png" ? image.removeAlpha().png({ compressionLevel: 9, adaptiveFiltering: true }) : image.jpeg({ quality: 92 })).toBuffer();
  signal?.throwIfAborted();
  return output;
}

/** 📥️ Sends a locally encoded fixture to the same picker used by the browser workflows. */
export async function offerPictureFixtureV1(page: Page, name: string, mediaType: string, bytes: Buffer): Promise<string> {
  const path = "/__raster_fixture__/picture", pattern = `**${path}`;
  const serve = (route: Route) => route.fulfill({ status: 200, contentType: mediaType, body: bytes });
  await page.route(pattern, serve);
  try {
    return await page.evaluate(async ({ path, name }) => {
      const fixture = (window as any).__h;
      const picker = await fixture.pick("Import Image");
      if (picker !== "ok") return picker;
      const file = await (await fetch(path, { cache: "no-store" })).blob();
      (window as any).__given = performance.now();
      return String(await fixture.give(file, name));
    }, { path, name });
  } finally {
    await page.unroute(pattern, serve);
  }
}

/** 🧹️ Drops the injected picker's file references after the import settles. */
export async function releasePictureFixturesV1(page: Page): Promise<void> {
  await page.evaluate(() => {
    const picks = (window as any).__h.picks as HTMLInputElement[];
    for (const input of picks) input.value = "";
    picks.length = 0;
  });
}
