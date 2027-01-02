import { expect, test } from "bun:test";
import type { Page } from "playwright";
import { rejectPreviewPngOnce } from "./pages-image-retry.ts";
import { makeTexturedStrokes } from "./pages-stroke-textures.ts";

test("the release fault probe intercepts only one matching viewport decode", async () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "createImageBitmap");
  const input = await makeTexturedStrokes();
  const bitmap = { width: 1, height: 1 } as ImageBitmap;
  const normal = (async () => bitmap) as typeof createImageBitmap;
  const page = {
    async evaluateHandle<T, P>(run: (payload: P) => Promise<T>, payload: P) {
      const probe = await run(payload);
      return { evaluate: <R>(inspect: (value: T) => R) => inspect(probe) };
    },
  };
  Object.defineProperty(globalThis, "createImageBitmap", { value: normal, configurable: true, writable: true });
  try {
    const probe = await rejectPreviewPngOnce(page as unknown as Page, input.baseBytes);
    const png = new Blob([Uint8Array.from(input.baseBytes)], { type: "image/png" });
    const decode = { premultiplyAlpha: "none", colorSpaceConversion: "none" } as const;
    expect(await createImageBitmap(png)).toBe(bitmap);
    expect(await createImageBitmap(new Blob([new Uint8Array(input.baseBytes.length)], { type: "image/png" }), decode)).toBe(bitmap);
    const twin = await Promise.allSettled([createImageBitmap(png, decode), createImageBitmap(png, decode)]);
    expect(twin.filter(result => result.status === "rejected")).toHaveLength(1);
    expect(await probe.evaluate(state => state.rejected())).toBe(true);
    expect(await createImageBitmap(png, decode)).toBe(bitmap);
    await probe.evaluate(state => state.restore());
    expect(globalThis.createImageBitmap).toBe(normal);
  } finally {
    if (descriptor) Object.defineProperty(globalThis, "createImageBitmap", descriptor);
    else Reflect.deleteProperty(globalThis, "createImageBitmap");
  }
});
