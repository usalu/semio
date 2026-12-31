import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { currentRasterDocumentIdV1 } from "./raster-opening-gate.ts";

test("the visible active Raster canvas reads its scroll surface's document identity", () => {
  const view = new JSDOM(`
    <section data-slot="window" data-active="false">
      <div data-slot="window-dead-line-scroll" data-surface-document-id="previous"><canvas class="raster"></canvas></div>
    </section>
    <section data-slot="window" data-active="true">
      <div data-slot="window-dead-line-scroll" data-surface-document-id="current">
        <canvas class="raster" style="visibility:hidden"></canvas>
      </div>
    </section>
  `);
  try {
    const { document } = view.window;
    const [old, current] = document.querySelectorAll<HTMLCanvasElement>("canvas");
    for (const canvas of [old!, current!]) {
      Object.defineProperty(canvas, "getClientRects", { value: () => [{ width: 10, height: 10 }] });
    }
    const selector = "canvas.raster";
    expect(currentRasterDocumentIdV1({ selector, previous: "previous" }, document)).toBeNull();
    current!.style.visibility = "visible";
    expect(currentRasterDocumentIdV1({ selector }, document)).toBe("current");
    expect(currentRasterDocumentIdV1({ selector, previous: "current" }, document)).toBeNull();
    expect(currentRasterDocumentIdV1({ selector, previous: "previous" }, document)).toBe("current");
    current!.parentElement!.removeAttribute("data-surface-document-id");
    expect(currentRasterDocumentIdV1({ selector }, document)).toBeNull();
  } finally { view.window.close(); }
});
