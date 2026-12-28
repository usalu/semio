import type { Page } from "playwright";

type Clip = Readonly<{ x: number; y: number; width: number; height: number }>;

/** 🖼️ Reads the composited center of the Workpiece after React and WebGL have had a paint turn. */
export async function captureWorkpiecePaint(page: Page, clip: Clip): Promise<string> {
  await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
  return (await page.screenshot({ clip, animations: "disabled", scale: "css" })).toString("base64");
}

/** 📐️ Counts visible pixels that change with the placement preview and return on cancellation. */
export async function transientPreviewPixels(page: Page, frames: readonly [string, string, string]): Promise<number> {
  return page.evaluate(async images => {
    const decode = async (data: string) => {
      const png = Uint8Array.from(atob(data), character => character.charCodeAt(0));
      const image = await createImageBitmap(new Blob([png], { type: "image/png" }));
      try {
        const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
        if (!context) throw Error("Workpiece paint comparison needs a 2D context");
        context.drawImage(image, 0, 0);
        return context.getImageData(0, 0, image.width, image.height).data;
      } finally {
        image.close();
      }
    };
    const [before, preview, after] = await Promise.all(images.map(decode)) as [Uint8ClampedArray, Uint8ClampedArray, Uint8ClampedArray];
    if (before.length !== preview.length || preview.length !== after.length) throw Error("Workpiece paint dimensions changed");
    const distance = (left: Uint8ClampedArray, right: Uint8ClampedArray, offset: number) => Math.max(
      Math.abs(left[offset]! - right[offset]!),
      Math.abs(left[offset + 1]! - right[offset + 1]!),
      Math.abs(left[offset + 2]! - right[offset + 2]!),
    );
    let transient = 0;
    for (let offset = 0; offset < preview.length; offset += 4) {
      if (distance(before, preview, offset) > 24 && distance(preview, after, offset) > 24 &&
        distance(before, after, offset) <= 8) transient++;
    }
    return transient;
  }, frames);
}
