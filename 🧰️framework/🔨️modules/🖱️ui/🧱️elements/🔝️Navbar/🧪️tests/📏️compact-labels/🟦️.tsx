/** 📏️ The top bar's compact stages: which labels give way below which width, read from the CSS Tailwind itself generates, and the trailing chrome forgetting a width it parked at a wider window. */
// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import * as React from "react";
import { compile } from "tailwindcss";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NavbarTrailingChromeSlot } from "@semio-tech/ui-react";
import * as classNames from "../../../../🔨️modules/🎨️chrome-class-names/🟦️.ts";
import cases from "./🔣️.json";

const tailwind = dirname(createRequire(import.meta.url).resolve("tailwindcss/package.json"));

async function css(candidates: readonly string[]): Promise<string> {
  const compiler = await compile('@import "tailwindcss";', { loadStylesheet: async () => ({ base: tailwind, path: join(tailwind, "index.css"), content: readFileSync(join(tailwind, "index.css"), "utf8") }) });
  return compiler.build([...candidates]).split("@layer utilities")[1] ?? "";
}

afterEach(() => cleanup());

describe("compact top bar", () => {
  for (const stage of cases.stages) {
    it(`${stage.className} applies below ${stage.compactBelowPx} px only`, async () => {
      const candidates = (classNames as unknown as Record<string, string>)[stage.className]!.split(" ");
      for (const candidate of candidates) {
        const rules = await css([candidate]);
        expect([...rules.matchAll(/@media \(width < ([\d.]+)rem\)/g)].map((match) => Number(match[1]) * 16)).toEqual([stage.compactBelowPx]);
      }
    });
  }

  it("lets the trailing chrome shrink again after the window narrows", () => {
    let width = 98;
    const measured = HTMLElement.prototype.getBoundingClientRect;
    HTMLElement.prototype.getBoundingClientRect = function () {
      return { width: Math.max(width, Number.parseFloat(this.style.minWidth) || 0), height: 0, x: 0, y: 0, top: 0, left: 0, right: 0, bottom: 0, toJSON: () => ({}) } as DOMRect;
    };
    vi.stubGlobal("ResizeObserver", class {
      constructor(private readonly callback: ResizeObserverCallback) {}
      observe(element: Element) {
        const measuredWidth = element.getBoundingClientRect().width;
        this.callback([{ target: element, contentRect: element.getBoundingClientRect(), borderBoxSize: [{ inlineSize: measuredWidth, blockSize: 0 }] } as unknown as ResizeObserverEntry], this as unknown as ResizeObserver);
      }
      disconnect() {}
      unobserve() {}
    });
    try {
      const view = render(<NavbarTrailingChromeSlot />);
      const slot = view.container.querySelector<HTMLElement>('[data-slot="navbar-trailing-chrome"]')!;
      expect(slot.style.minWidth).toBe("98px");
      width = 40;
      act(() => void window.dispatchEvent(new Event("resize")));
      expect(slot.style.minWidth).toBe("40px");
    } finally {
      HTMLElement.prototype.getBoundingClientRect = measured;
      vi.unstubAllGlobals();
    }
  });
});
