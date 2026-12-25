/** 🌈️ A computed colour in its own space, as `color-mix` reads back, resolves to the pixel it paints, not to the fallback gray. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { cssPaintToHex } from "../../🌓️theme/🌈️color/🟦️.ts";

describe("computed colour spaces", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("paints oklab(…) and reads the pixel", () => {
    let fill = "#000000";
    const context = {
      get fillStyle() { return fill; },
      set fillStyle(next: string) { fill = next; },
      clearRect: () => {},
      fillRect: () => {},
      getImageData: () => ({ data: fill.startsWith("oklab(") ? [220, 218, 200, 255] : [0, 0, 0, 0] }),
    };
    vi.stubGlobal("document", { createElement: () => ({ getContext: () => context }) });
    expect(cssPaintToHex("oklab(0.86 -0.004 0.016)", "#000001")).toBe("#dcdac8");
  });
});
