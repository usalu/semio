import type { Locator } from "playwright";

/** 🖼️ Read the geometry raster after browser frames commit the scheduled viewport draw. */
export function captureIfcViewport(viewport: Locator): Promise<string> {
  return viewport.evaluate(async (canvas: HTMLCanvasElement) => {
    await new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
    return canvas.toDataURL();
  });
}
