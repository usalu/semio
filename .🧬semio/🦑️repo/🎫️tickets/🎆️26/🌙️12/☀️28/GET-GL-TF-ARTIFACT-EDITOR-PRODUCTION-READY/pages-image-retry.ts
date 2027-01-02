import type { Page } from "playwright";

/** 🩹️ Rejects one preview decode for a known fixture while keeping every other browser decode intact. */
export async function rejectPreviewPngOnce(page: Page, png: Uint8Array) {
  return page.evaluateHandle(async expected => {
    const original = globalThis.createImageBitmap;
    let rejected = false;
    const wrapped = async (...args: unknown[]): Promise<ImageBitmap> => {
      const [source, options] = args as [unknown, ImageBitmapOptions | undefined];
      if (!rejected && source instanceof Blob && source.type === "image/png"
        && options?.premultiplyAlpha === "none" && options.colorSpaceConversion === "none"
        && source.size === expected.length) {
        const bytes = new Uint8Array(await source.arrayBuffer());
        if (!rejected && bytes.every((value, index) => value === expected[index])) {
          rejected = true;
          throw new DOMException("Intentional fixture texture decode failure", "InvalidStateError");
        }
      }
      return Reflect.apply(original, globalThis, args);
    };
    globalThis.createImageBitmap = wrapped as typeof createImageBitmap;
    return {
      rejected: () => rejected,
      restore: () => {
        if (globalThis.createImageBitmap === wrapped) globalThis.createImageBitmap = original;
      },
    };
  }, Array.from(png));
}
