import assert from "node:assert/strict";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import type { Locator } from "playwright";
import { watchWorldContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌤️view-environment/🟦️.ts";
import { losePreviewContext } from "./pages-context-loss.ts";

import cases from "./pages-context-loss-law.json" with { type: "json" };

for (const example of cases) {
  test(example.name, async () => {
    const { window } = new JSDOM("<canvas></canvas>");
    const canvas = window.document.querySelector("canvas")!;
    const original = globalThis.HTMLCanvasElement;
    globalThis.HTMLCanvasElement = window.HTMLCanvasElement;
    let lost = false;
    const observed: boolean[] = [];
    const release = watchWorldContext(canvas, value => observed.push(value));
    const extension = {
      loseContext() {
        lost = true;
        assert.equal(canvas.dispatchEvent(new window.Event("webglcontextlost", { cancelable: true })), false);
      },
      restoreContext() {
        lost = false;
        canvas.dispatchEvent(new window.Event("webglcontextrestored"));
      },
    };
    Object.defineProperty(canvas, "getContext", {
      value: () => ({ getExtension: () => extension, isContextLost: () => lost }),
    });
    try {
      const locator = {
        evaluateHandle: (read: (element: HTMLCanvasElement) => unknown) => {
          const state = read(canvas);
          return { evaluate: (use: (value: unknown) => unknown) => use(state) };
        },
      } as unknown as Locator;
      const loss = await losePreviewContext(locator);
      assert.equal(await loss.evaluate(state => state.isLost()), true);
      if (!example.connected) canvas.remove();
      assert.equal(await loss.evaluate(state => state.restore()), example.restored);
      assert.deepEqual(observed, example.restored ? [true, false] : [true]);
    } finally {
      globalThis.HTMLCanvasElement = original;
      release();
      window.close();
    }
  });
}
