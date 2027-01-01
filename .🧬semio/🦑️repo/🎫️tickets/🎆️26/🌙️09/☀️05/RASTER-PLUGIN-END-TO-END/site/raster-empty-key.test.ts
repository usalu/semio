import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { createShellI18nInstance } from "@semio-tech/ui/i18n";
import { UiI18nProvider } from "@semio-tech/ui/elements/I18n/context";
import { createElement, act } from "react";
import fixture from "./raster-empty-key.fixture.json";

test("the empty canvas Enter key activates its real button once", async () => {
  const dom = new JSDOM("<!doctype html><body><main></main></body>", {pretendToBeVisual: true});
  const instance = createShellI18nInstance("en");
  const values = {window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true};
  const previous = Object.entries(values).map(([key]) => [key, Object.getOwnPropertyDescriptor(globalThis, key)] as const);
  for (const [key, value] of Object.entries(values)) Object.defineProperty(globalThis, key, {configurable: true, writable: true, value});
  try {
    const {createRoot} = await import("react-dom/client");
    const {Paint2dNoPixelLayer} = await import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🪧️no-layer/🟦️.tsx");
    const surface = dom.window.document.querySelector("main")!;
    const root = createRoot(surface);
    let actions = 0;
    try {
      await act(() => root.render(createElement(UiI18nProvider, {instance}, createElement(Paint2dNoPixelLayer, {notice: "empty", onAdd: () => { actions++; }}))));
      const button = surface.querySelector("button");
      expect(button?.textContent).toBe("Add pixel layer");
      let nativeClicks = 0;
      button!.addEventListener("click", () => { nativeClicks++; });
      for (const row of fixture) {
        const before = actions, clickBefore = nativeClicks;
        const key = new dom.window.KeyboardEvent("keydown", {key: row.key, ...row.options, bubbles: true, cancelable: true});
        await act(() => { button!.dispatchEvent(key); });
        expect({actions: actions - before, clicks: nativeClicks - clickBefore, cancelled: key.defaultPrevented}).toEqual({actions: row.clicks, clicks: row.clicks, cancelled: row.cancelled});
      }
      button!.click();
      expect(actions).toBe(2);
      expect(nativeClicks).toBe(2);
    } finally { await act(() => root.unmount()); }
  } finally {
    for (const [key, descriptor] of previous) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
    dom.window.close();
  }
});
